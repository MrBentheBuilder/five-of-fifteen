//! Independent rerun of the global search. Width 8 is handled by duality.
//! Work item numbers are one-based and inclusive.
use std::{
    fs,
    io::Write,
    sync::{
        atomic::{AtomicUsize, Ordering::Relaxed},
        Mutex,
    },
};
#[cfg(not(pilot))]
#[path = "../key.rs"]
mod graph;
#[cfg(pilot)]
mod graph {
    pub fn key(_: &[(u8, u8)]) -> [u64; 4] {
        panic!()
    }
}
type Gate = (u8, u8);
type Key = [u64; 4];
type Count = [[u64; 3]; 16]; // feasible, canonical, expanded
const SIZE: usize = 78; // 14 + 2*32 segments
const NONE: usize = 100;

struct Cache(Vec<Mutex<Vec<Key>>>);
impl Cache {
    fn new(b: usize) -> Self {
        if b == 0 {
            return Self(vec![]);
        }
        assert!((12..=27).contains(&b));
        Self(
            (0..4096)
                .map(|_| Mutex::new(vec![[0; 4]; 1 << (b - 12)]))
                .collect(),
        )
    }
    fn probe(&self, k: Key, put: bool) -> bool {
        assert_ne!(k, [0; 4]);
        let h = k.iter().fold(13u64, |h, x| {
            (h ^ x).wrapping_mul(0x9e3779b97f4a7c15).rotate_left(23)
        }) as usize;
        let mut row = self.0[h & 4095].lock().unwrap();
        let ix = (h >> 12) & (row.len() - 1);
        if put {
            row[ix] = k;
            false
        } else {
            row[ix] == k
        }
    }
}
type Bits<const B: usize> = [u64; B];
struct Slice<const B: usize> {
    values: [Bits<B>; 14],
    selected: u16,
    universe: Bits<B>,
}
fn slice<const B: usize>(w: usize) -> Slice<B> {
    let mut values = [[0; B]; 14];
    let mut universe = [0; B];
    let mut i = 0;
    for mask in 0..(1u16 << w) {
        if mask.count_ones() != if w == 8 { 3 } else { 4 } {
            continue;
        }
        let x = 1u64 << (i % 64);
        universe[i / 64] |= x;
        for l in 0..w {
            if mask >> l & 1 != 0 {
                values[l][i / 64] |= x;
            }
        }
        i += 1;
    }
    assert_eq!(B, (i + 63) / 64);
    Slice {
        values,
        universe,
        selected: if w == 8 { 15 } else { 496 },
    }
}
struct Search {
    cache: Cache,
    init: (
        Slice<1>,
        Slice<2>,
        Slice<4>,
        Slice<6>,
        Slice<8>,
        Slice<12>,
        Slice<16>,
    ),
}
impl Search {
    fn new(bits: usize) -> Self {
        Self {
            cache: Cache::new(bits),
            init: (
                slice(8),
                slice(9),
                slice(10),
                slice(11),
                slice(12),
                slice(13),
                slice(14),
            ),
        }
    }
}

// Process downstream attributes per gate. In widths 9 and 10, mark both
// members of each fresh pair by their identical first consumer index.
fn chosen(g: &[Gate], n: usize) -> bool {
    let mut cost = [0u64; 15];
    let mut down = [0u64; 15];
    let mut up = [0u64; 15];
    let mut first = [0u8; 15];
    for j in (0..g.len()).rev() {
        let (a, b) = g[j];
        let (a, b) = (a as usize, b as usize);
        let z = (cost[a].rotate_left(19) ^ cost[b])
            .wrapping_mul(0x72f8a513a5e569ef)
            .wrapping_add(0x36ffa93586a90df7);
        cost[a] = z;
        cost[b] = z;
        // For larger widths we only need lengths.
        if n > 10 {
            let d = down[a] + 1;
            down[a] = d;
            down[b] = d;
        } else {
            let (x, y) = (down[a] + (1u64 << j), up[b] + (1u64 << j));
            down[b] = x;
            down[a] = x;
            up[a] = y;
            up[b] = y;
            first[a] = j as u8;
            first[b] = j as u8;
        }
    }
    if n > 10 {
        assert_eq!(down[n - 1], 3);
        return (0..n - 1).all(|t| down[t] != 3 || cost[t] >= cost[n - 1]);
    }
    let mut fresh = [0u64; 5];
    let mut k = 0;
    let mut best = u64::MAX;
    for x in 0..n {
        if up[x].count_ones() == 3 && first[..x].contains(&first[x]) {
            fresh[k] = up[x];
            k += 1;
            if n == 9 {
                best = best.min(cost[x]);
            }
        }
    }
    if n == 10 {
        for x in 0..n {
            let ok = down[x].count_ones() == 3 && fresh[..k].iter().any(|&p| p & down[x] == 0);
            if ok {
                best = best.min(cost[x]);
            } else if x == n - 1 {
                return false;
            }
        }
    } else {
        assert!(first[..8].contains(&first[8]) && up[8].count_ones() == 3);
    }
    cost[n - 1] == best
}

// Segment numbers 0..n are raw inputs, n+2*j and n+2*j+1 the two
// departures from gate j (in dual order at n=8). Grow a scheduled circuit
// by putting prerequisites of each tap immediately before that tap.
struct Ports {
    line: [u8; SIZE],
    before: [u32; SIZE],
    consumer: [u32; SIZE],
    high: [u8; SIZE],
    ins: [(usize, usize); 32],
}
impl Ports {
    fn child(&self, parent: &[Gate], w: usize, taps: [usize; 3], buf: &mut [Gate; 35]) {
        let mut done = 0u32;
        let mut pos = 0;
        for pt in taps {
            let mut need = self.before[pt] & !done;
            done |= need;
            while need != 0 {
                buf[pos] = parent[need.trailing_zeros() as usize];
                pos += 1;
                need &= need - 1;
            }
            let x = self.line[pt];
            buf[pos] = if w == 8 { (x, w as u8) } else { (w as u8, x) };
            pos += 1;
        }
        let mut rest = (!done) & (u32::MAX >> (32 - parent.len()));
        while rest != 0 {
            buf[pos] = parent[rest.trailing_zeros() as usize];
            pos += 1;
            rest &= rest - 1;
        }
        assert_eq!(pos, parent.len() + 3);
    }
}
fn extend<const B: usize>(s: &Search, parent: &[Gate], n: usize, sl: &Slice<B>, cnt: &mut Count) {
    let mut p = Ports {
        line: [0; SIZE],
        before: [0; SIZE],
        consumer: [0; SIZE],
        high: [0; SIZE],
        ins: [(0, 0); 32],
    };
    let mut bits = [[0u64; B]; SIZE];
    let mut now = [0; 14];
    for i in 0..n {
        p.line[i] = i as u8;
        p.high[i] = 1;
        bits[i] = sl.values[i];
        now[i] = i;
    }
    let mut count = n;
    for (j, &(x, y)) in parent.iter().enumerate() {
        let (lo, hi) = if n == 8 { (y, x) } else { (x, y) };
        let (a, b) = (now[lo as usize], now[hi as usize]);
        p.ins[j] = (a, b);
        let e = 1u32 << j;
        p.consumer[a] = e;
        p.consumer[b] = e;
        let deps = p.before[a] | p.before[b] | e;
        let (c, d) = (count, count + 1);
        count += 2;
        p.line[c] = lo;
        p.line[d] = hi;
        now[lo as usize] = c;
        now[hi as usize] = d;
        p.before[c] = deps;
        p.before[d] = deps;
        let h = p.high[a].max(p.high[b]);
        p.high[d] = h + u8::from(h != 0);
        for t in 0..B {
            let (m, v) = (bits[a][t], bits[b][t]);
            bits[c][t] = m & v;
            bits[d][t] = m | v;
        }
    }
    // A row reaches a desired terminal after a zero changes to one
    // precisely when its differential path reaches a selected port.
    // Unused padding rows have no bit set anywhere.
    let mut win = [[0u64; B]; SIZE];
    for t in 0..n {
        if sl.selected & (1 << t) != 0 {
            win[now[t]] = sl.universe;
        }
    }
    let mut tail = [0u8; SIZE];
    for j in (0..parent.len()).rev() {
        let (a, b) = p.ins[j];
        let c = n + j * 2;
        let r = tail[c + 1] + 1;
        tail[a] = r;
        tail[b] = r;
        for t in 0..B {
            let u = win[c][t];
            let v = win[c + 1][t];
            let dif = u ^ v;
            win[a][t] = v ^ (dif & bits[b][t]);
            win[b][t] = v ^ (dif & bits[a][t]);
        }
    }
    let mut start = [NONE; SIZE];
    let mut ns = 0;
    let mut mid = [NONE; SIZE];
    let mut nm = 0;
    let mut end = [NONE; SIZE];
    let mut ne = 0;
    for i in 0..count {
        if n > 8 && (p.high[i] != 0 && p.high[i] + tail[i] >= 4) {
            continue;
        }
        let mut some = 0;
        let mut fail = 0;
        for t in 0..B {
            win[i][t] &= !bits[i][t];
            some |= win[i][t];
            fail |= sl.universe[t] ^ (win[i][t] | bits[i][t]);
        }
        if some == 0 {
            continue;
        }
        if fail == 0 && (n > 8 || i < 8) {
            start[ns] = i;
            ns += 1;
        }
        {
            mid[nm] = i;
            nm += 1;
        }
        end[ne] = i;
        ne += 1;
    }
    let mut child = [(0, 0); 35];
    for &a in &start[..ns] {
        'second: for &b in &mid[..nm] {
            if a == b || p.before[a] & p.consumer[b] != 0 {
                continue;
            }
            let mut left = [0u64; B];
            let mut pivot = NONE;
            for t in 0..B {
                let pass = bits[a][t];
                if (bits[b][t] | win[b][t]) & pass != pass {
                    continue 'second;
                }
                left[t] = bits[b][t] & pass;
                if left[t] != 0 {
                    pivot = t;
                }
            }
            assert_ne!(pivot, NONE);
            let need = p.before[a] | p.before[b];
            'third: for &c in &end[..ne] {
                if left[pivot] & !win[c][pivot] != 0 || need & p.consumer[c] != 0 {
                    continue;
                }
                for t in 0..pivot {
                    if left[t] & !win[c][t] != 0 {
                        continue 'third;
                    }
                }
                p.child(parent, n, [a, b, c], &mut child);
                descend(s, &child[..parent.len() + 3], n + 1, cnt);
            }
        }
    }
}
fn descend(s: &Search, g: &[Gate], w: usize, cnt: &mut Count) {
    cnt[w][0] += 1;
    if w == 15 {
        panic!("Potential solution before canonical test: {:?}", g);
    }
    if !chosen(g, w) {
        return;
    }
    cnt[w][1] += 1;
    let caching = !s.cache.0.is_empty();
    let k = if caching { graph::key(g) } else { [0; 4] };
    if caching && s.cache.probe(k, false) {
        return;
    }
    cnt[w][2] += 1;
    match w {
        9 => extend(s, g, 9, &s.init.1, cnt),
        10 => extend(s, g, 10, &s.init.2, cnt),
        11 => extend(s, g, 11, &s.init.3, cnt),
        12 => extend(s, g, 12, &s.init.4, cnt),
        13 => extend(s, g, 13, &s.init.5, cnt),
        14 => extend(s, g, 14, &s.init.6, cnt),
        _ => unreachable!(),
    }
    if caching {
        s.cache.probe(k, true);
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 6);
    let arg = |i: usize| args[i].parse::<usize>().unwrap();
    let (lo, hi, nt, bits) = (arg(1), arg(2), arg(3), arg(4));
    let input = fs::read("../../shared/lead/index.bin").unwrap();
    assert_eq!(input.len(), 44 * 1333686);
    assert!(1 <= lo && lo <= hi && hi <= 1333686 && nt >= 1);
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(format!("{}.tsv", args[5]))
        .unwrap();
    let record = Mutex::new((file, vec![false; hi + 1], [[0u64; 3]; 16], 0usize));
    let from = AtomicUsize::new(lo);
    let s = Search::new(bits);
    let t0 = std::time::Instant::now();
    println!("started {} {} workers {} cachebits {}", lo, hi, nt, bits);
    std::thread::scope(|scope| {
        for _ in 0..nt {
            scope.spawn(|| loop {
                let a = from.fetch_add(64, Relaxed);
                if a > hi {
                    break;
                }
                let b = hi.min(a + 63);
                let mut cnt = [[0u64; 3]; 16];
                for id in a..=b {
                    let j = (id - 1) * 44;
                    let mut g = [(0, 0); 14];
                    for (q, &v) in g.iter_mut().zip(&input[j + 2..j + 16]) {
                        *q = (v / 8, v % 8);
                    }
                    extend(&s, &g, 8, &s.init.0, &mut cnt);
                }
                let mut rec = record.lock().unwrap();
                let (file, seen, sum, done) = &mut *rec;
                for id in a..=b {
                    assert!(!seen[id]);
                    seen[id] = true;
                    *done += 1;
                }
                let mut row = format!("{}\t{}\t{:.3}", a, b, t0.elapsed().as_secs_f64());
                for w in 9..16 {
                    for c in 0..3 {
                        sum[w][c] += cnt[w][c];
                        row.push_str(&format!("\t{}", cnt[w][c]));
                    }
                }
                writeln!(file, "{}", row).unwrap();
                if *done % 8192 == 0 {
                    println!("{} completed in {:.1}s", done, t0.elapsed().as_secs_f64());
                }
            });
        }
    });
    let (mut f, seen, sum, done) = record.into_inner().unwrap();
    assert!(seen[lo..=hi].iter().all(|&b| b) && done == hi - lo + 1);
    f.flush().unwrap();
    f.sync_all().unwrap();
    for w in 9..16 {
        println!("{} {} {} {}", w, sum[w][0], sum[w][1], sum[w][2]);
    }
    println!(
        "COMPLETE {} {} {} {:.3}",
        lo,
        hi,
        done,
        t0.elapsed().as_secs_f64()
    );
}

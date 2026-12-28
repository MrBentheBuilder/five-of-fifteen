// New independent coverage checker. Compile rustc -O --edition=2021 -Ctarget-cpu=native families.rs
use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
};
const B: usize = 26;
const W: usize = 12;
type Code = [u16; B];
#[derive(Clone, Copy, Default)]
struct Entry {
    tag: u32,
    at: u32,
    count: u64,
}
struct Dp {
    before: [u32; B],
    after: [u32; B],
    mem: Vec<Entry>,
    tag: u32,
}
fn pop(m: &mut u32) -> usize {
    let r = m.trailing_zeros() as usize;
    *m &= *m - 1;
    r
}
impl Dp {
    fn new() -> Self {
        Self {
            before: [0; B],
            after: [0; B],
            mem: vec![Entry::default(); 16384],
            tag: 0,
        }
    }
    fn orders(&mut self, done: u32, next: u32) -> u64 {
        if next == 0 {
            return 1;
        }
        let pos = (done.wrapping_mul(2654435761) >> 18) as usize;
        let e = self.mem[pos];
        if e.tag == self.tag && e.at == done {
            return e.count;
        }
        let mut opts = next;
        let mut total = 0u64;
        while opts != 0 {
            let i = pop(&mut opts);
            let d = done | (1 << i);
            let mut avail = next ^ (1 << i);
            let mut c = self.after[i];
            while c != 0 {
                let j = pop(&mut c);
                if self.before[j] & !d == 0 {
                    avail |= 1 << j;
                }
            }
            total = total.checked_add(self.orders(d, avail)).unwrap();
        }
        self.mem[pos] = Entry {
            tag: self.tag,
            at: done,
            count: total,
        };
        total
    }
    fn schedules(&mut self, m: usize, k: usize) -> u64 {
        self.tag += 1;
        let done = (1u32 << m) - 1;
        let mut ready = 0;
        for i in m..k {
            if self.before[i] & !done == 0 {
                ready |= 1 << i;
            }
        }
        assert!(ready != 0);
        self.orders(done, ready)
    }
}
struct Label {
    n: usize,
    k: usize,
    m: usize,
    raw: [(usize, usize); B],
    // gate levels in a parallel ASAP schedule
    level: [u8; B],
    maxlev: u8,
    source: [(u64, usize); W / 2],
    ans: Code,
    aut: u64,
}
impl Label {
    fn trial(&mut self, d: usize) {
        if d < self.m {
            for i in d..self.m {
                if self.source[d].0 == self.source[i].0 {
                    self.source.swap(i, d);
                    self.trial(d + 1);
                    self.source.swap(i, d);
                }
            }
            return;
        }
        let mut ports = [0u16; 2 * B + 1];
        for j in 0..self.m {
            let i = self.source[j].1;
            ports[2 * i + 1] = (2 * j + 1) as u16;
            ports[2 * i + 2] = (2 * j + 2) as u16;
        }
        let mut code = [0u16; B];
        let mut t = self.m;
        for h in 1..=self.maxlev {
            let mut queue = [(0u16, 0usize); W / 2];
            let mut used = 0;
            for i in self.m..self.k {
                if self.level[i] == h {
                    let (a, b) = self.raw[i];
                    let x = ports[a];
                    let y = ports[b];
                    assert!(x + y != 0 && (a == 0 || x > 0) && (b == 0 || y > 0));
                    queue[used] = (x.max(y) * 64 + x.min(y), i);
                    used += 1;
                }
            }
            queue[..used].sort_unstable();
            for &(v, i) in &queue[..used] {
                ports[2 * i + 1] = (2 * t + 1) as u16;
                ports[2 * i + 2] = (2 * t + 2) as u16;
                code[t] = v;
                t += 1;
            }
        }
        assert_eq!(t, self.k);
        if code < self.ans {
            self.ans = code;
            self.aut = 1;
        } else if code == self.ans {
            self.aut += 1;
        }
    }
    fn run(&mut self, g: &[(usize, usize)], dp: &mut Dp, short: bool) -> (Code, u64) {
        let mut wr = [0usize; W];
        let mut hi = [1; W];
        let mut lo = [1; W];
        let mut fresh = [false; W];
        dp.after.fill(0);
        self.maxlev = 0;
        for (i, &(a, b)) in g.iter().enumerate() {
            assert!(a != b && a < self.n && b < self.n);
            let x = wr[a];
            let y = wr[b];
            self.raw[i] = (x, y);
            wr[a] = 2 * i + 1;
            wr[b] = 2 * i + 2;
            assert_eq!(x + y == 0, i < self.m);
            dp.before[i] = 0;
            let mut h = 0;
            for p in [x, y] {
                if p != 0 {
                    let j = (p - 1) / 2;
                    h = h.max(self.level[j] + 1);
                    dp.after[j] |= 1 << i;
                    dp.before[i] |= 1 << j;
                }
            }
            self.level[i] = h;
            self.maxlev = self.maxlev.max(h);
            let mut d = hi[a].max(hi[b]);
            if d > 0 {
                d += 1
            }
            hi[a] = 0;
            hi[b] = d;
            let mut d = lo[a].max(lo[b]);
            if d > 0 {
                d += 1
            }
            lo[a] = d;
            lo[b] = 0;
            fresh[b] = i < self.m || fresh[a] || fresh[b];
            fresh[a] = false;
        }
        assert!(wr[..self.n].iter().all(|&p| p != 0));
        if self.n > 8 {
            assert!(hi.iter().all(|&d| d <= 4));
            assert!(lo.iter().all(|&d| d
                <= if short {
                    3
                } else if self.n == 9 {
                    5
                } else {
                    4
                }));
            if !short {
                // Separate path check for fresh highs, independent of all highs after merging.
                for &(_, mut w) in &g[..self.m] {
                    let mut z = 1;
                    for &(a, b) in &g[self.m..] {
                        if w == a || w == b {
                            w = b;
                            z += 1
                        }
                    }
                    assert!(z <= 2);
                }
            }
        }
        // Invariant reverse paths only for ordering sources. A collision simply ties them.
        let mut c = [17u64; W];
        for (i, &(a, b)) in g.iter().enumerate().rev() {
            let hash = c[a].wrapping_mul(6700417).wrapping_add(c[b].rotate_left(9));
            c[a] = hash;
            c[b] = hash;
            if i < self.m {
                self.source[i] = (hash, i);
            }
        }
        self.source[..self.m].sort_unstable();
        self.ans = [u16::MAX; B];
        self.aut = 0;
        self.trial(0);
        (self.ans, self.aut)
    }
}
fn truth(n: usize, t: usize) -> Vec<([u64; W], u64)> {
    let rows: Vec<_> = (0usize..1 << n)
        .filter(|z| z.count_ones() == t as u32)
        .collect();
    rows.chunks(64)
        .map(|s| {
            let mut q = [0u64; W];
            let mut mask = 0;
            for (i, &v) in s.iter().enumerate() {
                mask |= 1 << i;
                for j in 0..n {
                    q[j] |= (((v >> j) & 1) as u64) << i;
                }
            }
            (q, mask)
        })
        .collect()
}
fn factorial(n: usize) -> u64 {
    (1..=n as u64).product()
}
fn run(n: usize, m: usize, file: &str, short: bool) {
    let k = 3 * n - 10;
    let t = if n == 8 { 4 } else { 5 };
    let rows = truth(n, t);
    let mut dp = Dp::new();
    let mut l = Label {
        n,
        k,
        m,
        raw: [(0, 0); B],
        level: [0; B],
        maxlev: 0,
        source: [(0, 0); W / 2],
        ans: [0; B],
        aut: 0,
    };
    let mut v: Vec<(Code, u64)> = Vec::new();
    let mut check = |g: &[(usize, usize)]| {
        assert_eq!(g.len(), k);
        let mut refmask = None;
        for &(mut a, mask) in &rows {
            for &(x, y) in g {
                let b = a[x] | a[y];
                a[x] &= a[y];
                a[y] = b;
            }
            let mut ones = 0u16;
            for j in 0..n {
                if a[j] != 0 {
                    assert_eq!(a[j], mask);
                    ones |= 1 << j;
                }
            }
            assert_eq!(ones.count_ones(), t as u32);
            assert_eq!(ones, *refmask.get_or_insert(ones));
        }
        if n == 8 {
            assert_eq!(refmask, Some(240))
        }
        let (code, aut) = l.run(g, &mut dp, short);
        let r = dp.schedules(m, k) as u128 * factorial(m) as u128 * factorial(n - 2 * m) as u128;
        assert_eq!(r % aut as u128, 0);
        let ways = u64::try_from(r / aut as u128).unwrap();
        v.push((code, ways));
    };
    if n == 8 {
        let x = std::fs::read(file).unwrap();
        assert_eq!(x.len() % 44, 0);
        for rec in x.chunks_exact(44) {
            assert!((1..=4).contains(&rec[0]));
            if rec[0] as usize != m {
                continue;
            }
            let mut g = [(0, 0); 14];
            for (i, &a) in rec[2..16].iter().enumerate() {
                g[i] = ((a >> 3) as usize, (a & 7) as usize);
            }
            check(&g);
        }
    } else {
        let reader = BufReader::new(File::open(file).unwrap());
        let mut g = Vec::new();
        for line in reader.lines() {
            let s = line.unwrap();
            let mut it = s.split_ascii_whitespace();
            let p = it.next().unwrap();
            assert_eq!(p[1..].parse::<usize>().unwrap(), m);
            g.clear();
            for xy in it {
                let (x, y) = xy.split_once(':').unwrap();
                g.push((x.parse().unwrap(), y.parse().unwrap()));
            }
            check(&g);
        }
    }
    let raw = v.len();
    v.sort_unstable();
    v.dedup_by(|(x, a), (y, b)| {
        if *x == *y {
            assert_eq!(*a, *b);
            true
        } else {
            false
        }
    });
    if n == 8 {
        assert_eq!(raw, v.len());
    }
    println!(
        "{} m={} records={} orbits={} paths={}",
        file,
        m,
        raw,
        v.len(),
        v.iter().map(|x| x.1 as u128).sum::<u128>()
    );
}
fn main() {
    let arg: Vec<_> = env::args().collect();
    let data = if arg.len() > 1 {
        &arg[1]
    } else {
        "../../cores/lead"
    };
    let ix = if arg.len() > 2 {
        &arg[2]
    } else {
        "../../shared/lead/index.bin"
    };
    for m in 1..=4 {
        run(8, m, ix, false)
    }
    for (n, kind, r, short) in [
        (10, "n10m", 4..=5, true),
        (11, "n11m", 4..=4, true),
        (12, "raw", 5..=6, true),
        (10, "a10m", 1..=5, false),
        (9, "a9m", 1..=4, false),
    ] {
        for m in r {
            run(n, m, &format!("{}/{}{}.txt", data, kind, m), short)
        }
    }
}

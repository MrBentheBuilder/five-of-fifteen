use std::collections::HashSet;
use std::io::Write;
type G = (usize, usize);
type Plane<const L: usize> = [[u64; L]; 14];
fn binary<const L: usize>(n: usize, t: usize) -> (Plane<L>, [u64; L]) {
    let mut v = [[0; L]; 14];
    let mut all = [0; L];
    let mut ix = 0;
    for mask in 0usize..1 << n {
        if mask.count_ones() as usize == t {
            for i in 0..n {
                v[i][ix / 64] |= (((mask >> i) & 1) as u64) << (ix % 64);
            }
            all[ix / 64] |= 1u64 << (ix % 64);
            ix += 1;
        }
    }
    (v, all)
}
#[inline(always)]
fn step<const L: usize>(v: &mut Plane<L>, g: G) {
    let (a, b) = g;
    for z in 0..L {
        let x = v[a][z];
        let y = v[b][z];
        v[a][z] = x & y;
        v[b][z] = x | y;
    }
}
fn valid<const L: usize>(v: &Plane<L>, all: &[u64; L], n: usize, g: &[G]) -> u16 {
    let mut w = *v;
    for &e in g {
        step(&mut w, e);
    }
    let mut out = 0u16;
    for i in 0..n {
        if w[i] == *all {
            out |= 1 << i;
        } else if w[i] != [0; L] {
            return 0;
        }
    }
    out
}
#[derive(Copy, Clone)]
struct Seg<const L: usize> {
    wire: usize,
    req: u64,
    end: u64,
    pass: [u64; L],
    bad: [u64; L],
}
fn make<const L: usize>(g: &[G], n: usize, p: &[Seg<L>], high: bool) -> Vec<G> {
    let mut seen = 0u64;
    let mut net = Vec::with_capacity(g.len() + p.len());
    for s in p {
        assert_eq!(s.end & seen, 0);
        for i in 0..g.len() {
            let b = 1u64 << i;
            if s.req & b != 0 && seen & b == 0 {
                seen |= b;
                net.push(g[i]);
            }
        }
        net.push(if high { (s.wire, n) } else { (n, s.wire) });
    }
    for i in 0..g.len() {
        if seen >> i & 1 == 0 {
            net.push(g[i]);
        }
    }
    net
}
fn replay<const L: usize>(
    g: &[G],
    n: usize,
    out: u16,
    high: bool,
    (init, all): &(Plane<L>, [u64; L]),
    mut emit: impl FnMut(Vec<G>) -> bool,
) -> bool {
    let mut v = *init;
    let mut seg = Vec::with_capacity(78);
    let mut last = [0u64; 14];
    for i in 0..=g.len() {
        let mut stamp = |a: usize| {
            if !high && a == n - 1 {
                return;
            } // the two inserted paths do not meet
            let mut prop = v;
            prop[a] = if high { [0; L] } else { *all };
            for &p in &g[i..] {
                step(&mut prop, p);
            }
            let mut bad = [0; L];
            let mut pass = v[a];
            for w in 0..n {
                if out >> w & 1 == 0 {
                    for z in 0..L {
                        bad[z] |= prop[w][z];
                    }
                }
            }
            for z in 0..L {
                if high {
                    pass[z] ^= all[z];
                }
                bad[z] &= !pass[z];
            }
            seg.push(Seg {
                wire: a,
                req: last[a],
                end: 1u64 << i,
                pass,
                bad,
            });
        };
        if i == g.len() {
            for a in 0..n {
                stamp(a);
            }
            break;
        }
        let (a, b) = g[i];
        stamp(a);
        stamp(b);
        let m = last[a] | last[b] | (1u64 << i);
        last[a] = m;
        last[b] = m;
        step(&mut v, g[i]);
    }
    for (i, a) in seg.iter().enumerate() {
        if (n == 13 && high && a.req != 0) || a.bad != [0; L] {
            continue;
        }
        'outer: for (j, b) in seg.iter().enumerate() {
            if i == j || b.end & a.req != 0 {
                continue;
            }
            let mut rem = [0; L];
            for l in 0..L {
                if b.bad[l] & a.pass[l] != 0 {
                    continue 'outer;
                }
                rem[l] = a.pass[l] & b.pass[l];
            }
            let dep = a.req | b.req;
            'inner: for (k, f) in seg.iter().enumerate() {
                if k == i || k == j || f.end & dep != 0 {
                    continue;
                }
                for l in 0..L {
                    if (f.bad[l] | f.pass[l]) & rem[l] != 0 {
                        continue 'inner;
                    }
                }
                if emit(make(g, n, &[*a, *b, *f], high)) {
                    return true;
                }
            }
        }
    }
    false
}
fn lifts<const L: usize>(
    g: &[G],
    n: usize,
    out: u16,
    high: bool,
    (init, all): &(Plane<L>, [u64; L]),
    mut emit: impl FnMut(Vec<G>) -> bool,
) -> bool {
    if cfg!(direct) {
        return replay(g, n, out, high, &(init.clone(), all.clone()), emit);
    }
    let mut v = *init;
    let mut seg = Vec::with_capacity(78);
    let mut last = [0u64; 14];
    for i in 0..=g.len() {
        let mut stamp = |a: usize| {
            let mut pass = v[a];
            if high {
                for z in 0..L {
                    pass[z] ^= all[z];
                }
            }
            seg.push(Seg {
                wire: a,
                req: last[a],
                end: 1u64 << i,
                pass,
                bad: [0; L],
            });
        };
        if i == g.len() {
            for a in 0..n {
                stamp(a);
            }
            break;
        }
        let (a, b) = g[i];
        stamp(a);
        stamp(b);
        let m = last[a] | last[b] | (1u64 << i);
        last[a] = m;
        last[b] = m;
        step(&mut v, g[i]);
    }
    // bad means changing this bit has its unique effect on the wrong final side
    let mut wrong = [[0u64; L]; 14];
    for a in 0..n {
        if (out >> a & 1 != 0) == high {
            wrong[a] = *all;
        }
        let e = &mut seg[2 * g.len() + a];
        for z in 0..L {
            e.bad[z] = wrong[a][z] & !e.pass[z];
        }
    }
    for (i, &(a, b)) in g.iter().enumerate().rev() {
        for z in 0..L {
            let x = seg[2 * i].pass[z];
            let y = seg[2 * i + 1].pass[z];
            let (u, w) = if high {
                (wrong[a][z], wrong[b][z])
            } else {
                (wrong[b][z], wrong[a][z])
            };
            wrong[a][z] = (!y & u) | (y & w);
            wrong[b][z] = (!x & u) | (x & w);
            seg[2 * i].bad[z] = !x & wrong[a][z];
            seg[2 * i + 1].bad[z] = !y & wrong[b][z];
        }
    }

    if !cfg!(all_paths) && !high {
        seg.retain(|e| e.wire != n - 1);
    }
    for (i, a) in seg.iter().enumerate() {
        if !cfg!(all_paths) && n == 13 && high && a.req != 0 {
            continue;
        }
        if a.bad != [0; L] {
            continue;
        }
        'outer: for (j, b) in seg.iter().enumerate() {
            if i == j || b.end & a.req != 0 {
                continue;
            }
            let mut rem = [0; L];
            for l in 0..L {
                if b.bad[l] & a.pass[l] != 0 {
                    continue 'outer;
                }
                rem[l] = a.pass[l] & b.pass[l];
            }
            let dep = a.req | b.req;
            'inner: for (k, f) in seg.iter().enumerate() {
                if k == i || k == j || f.end & dep != 0 {
                    continue;
                }
                for l in 0..L {
                    if (f.bad[l] | f.pass[l]) & rem[l] != 0 {
                        continue 'inner;
                    }
                }
                if emit(make(g, n, &[*a, *b, *f], high)) {
                    return true;
                }
            }
        }
    }
    false
}
fn paths(g: &[G], n: usize, high: bool) -> u32 {
    let mut d = [0; 15];
    for &(i, j) in g.iter().rev() {
        let p = 1 + d[if high { j } else { i }];
        d[i] = p;
        d[j] = p;
    }
    d[..n].iter().filter(|&&v| v > 3).count() as u32
}
fn show(g: &[G]) -> String {
    g.iter()
        .map(|&(a, b)| format!("{a}:{b}"))
        .collect::<Vec<_>>()
        .join(" ")
}
fn check(g: &[G], n: usize, t: usize, out: u16) {
    assert_eq!(out.count_ones() as usize, t);
    for m in 0u16..(1u16 << n) {
        let mut a = m;
        for &(i, j) in g {
            if a >> i & 1 == 1 && a >> j & 1 == 0 {
                a ^= (1 << i) | (1 << j);
            }
        }
        assert_eq!((a & out).count_ones(), (t as u32).min(m.count_ones()));
    }
}
#[derive(Default, Debug)]
struct Stats {
    attempts: u64,
    valid: u64,
    distinct: u64,
    short: u64,
    hbase: u64,
    hits: u64,
    no_long: u64,
    tested: u64,
    solutions: u64,
}
struct Search {
    n: usize,
    base: (Plane<12>, [u64; 12]),
    h: (Plane<21>, [u64; 21]),
    l: (Plane<16>, [u64; 16]),
    s: Stats,
    seen: HashSet<Vec<u8>>,
}
fn key(g: &[G]) -> Vec<u8> {
    let mut layers = [0u8; 14];
    let mut v = vec![0u16; g.len()];
    for (k, &(i, j)) in g.iter().enumerate() {
        let depth = layers[i].max(layers[j]) + 1;
        layers[i] = depth;
        layers[j] = depth;
        v[k] = (depth as u16) * 256 + (16 * i + j) as u16;
    }
    v.sort_unstable();
    v.iter().map(|&z| z as u8).collect()
}
impl Search {
    fn new(n: usize) -> Self {
        Self {
            n,
            base: binary(n, 4),
            h: binary(n, 5),
            l: binary(n + 1, 4),
            s: Stats::default(),
            seen: HashSet::new(),
        }
    }
    fn probe(&mut self, g: &[G]) -> bool {
        let n = self.n;
        let s = &mut self.s;
        s.attempts += 1;
        let out = valid(&self.base.0, &self.base.1, n, g);
        if out == 0 {
            return false;
        }
        s.valid += 1;
        if !self.seen.insert(key(g)) {
            return true;
        }
        s.distinct += 1;
        if n == 13 && (paths(g, n, true) > 6 || (!cfg!(direct) && paths(g, n, false) > 0)) {
            return true;
        }
        s.short += 1;
        let mut hit = false;
        lifts(g, n, out, true, &self.h, |d| {
            if !hit {
                s.hbase += 1;
                hit = true;
            }
            s.hits += 1;
            if n == 13 && paths(&d, n + 1, true) > 0 {
                return false;
            }
            s.no_long += 1;
            if n == 13 && paths(&d, n + 1, false) > 7 {
                return false;
            }
            s.tested += 1;
            let target = out | 1 << n;
            lifts(&d, n + 1, target, false, &self.l, |e| {
                check(&e, n + 2, 5, target);
                s.solutions += 1;
                if s.solutions == 1 || n == 13 {
                    println!("all inputs verified n={} mask={target} {}", n + 2, show(&e));
                }
                if n == 13 {
                    std::io::stdout().flush().unwrap();
                    std::process::exit(0);
                }
                true
            })
        });
        true
    }
}
fn parse(s: &str) -> Vec<G> {
    s.split_whitespace()
        .map(|p| {
            let (a, b) = p.split_once(':').unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        })
        .collect()
}
include!("bfs.rs");
fn main() {
    let controls = include_str!("controls.txt")
        .lines()
        .map(parse)
        .collect::<Vec<_>>();
    let roots = include_str!("core.txt")
        .lines()
        .map(parse)
        .collect::<Vec<_>>();
    let mut c = Search::new(12);
    for g in &controls {
        assert!(c.probe(g));
    }
    println!("controls {:?}", c.s);
    assert!(c.s.solutions > 0);
    let mut s = Search::new(13);
    for g in &roots {
        assert!(s.probe(g));
    }
    println!("seeds {:?}", s.s);
    if std::env::args().nth(1).as_deref() == Some("bfs") {
        assert!(cfg!(all_paths) && !cfg!(direct));
        bfs(&roots, std::env::args().nth(2).unwrap().parse().unwrap());
    }
    if std::env::args().nth(1).as_deref() == Some("suffix") {
        solve(
            &mut s,
            &roots,
            std::env::args().nth(2).unwrap().parse().unwrap(),
        );
    }
    if std::env::args().nth(1).as_deref() == Some("subs") {
        for (k, g) in roots.iter().enumerate() {
            substitutions(&mut s, g);
            if k % 25 == 0 {
                println!("changed {} {:?}", k + 1, s.s);
            }
        }
        println!("all subs {:?}", s.s);
    }
    if std::env::args().nth(1).as_deref() == Some("edit") {
        for (k, g) in roots.iter().enumerate() {
            edit(&mut s, g);
            if k % 50 == 0 {
                println!("edited {} {:?}", k + 1, s.s);
            }
        }
        println!("all edits {:?}", s.s);
    }
}
fn contacts(g: &[G], mut put: impl FnMut(&[G])) {
    let mut last = [0u64; 13];
    let mut seg = vec![];
    for (k, &(i, j)) in g.iter().enumerate() {
        let end = 1u64 << k;
        for w in [i, j] {
            seg.push((w, last[w], end));
        }
        let dep = last[i] | last[j] | end;
        last[i] = dep;
        last[j] = dep;
    }
    for w in 0..13 {
        seg.push((w, last[w], 0));
    }
    let mut h = Vec::with_capacity(29);
    for (k, &(i, a, x)) in seg.iter().enumerate() {
        for &(j, b, y) in &seg[..k] {
            if i == j || x & b != 0 || y & a != 0 {
                continue;
            }
            let cut = a | b;
            h.clear();
            for (l, &e) in g.iter().enumerate() {
                if cut >> l & 1 != 0 {
                    h.push(e);
                }
            }
            let p = h.len();
            h.push((i, j));
            for (l, &e) in g.iter().enumerate() {
                if cut >> l & 1 == 0 {
                    h.push(e);
                }
            }
            put(&h);
            h[p] = (j, i);
            put(&h);
        }
    }
}
fn edit(s: &mut Search, g: &[G]) {
    for k in 0..g.len() {
        let mut t = g.to_vec();
        t.remove(k);
        contacts(&t, |h| {
            s.probe(h);
        });
    }
}

fn directed(x: u16, (i, j): G) -> u16 {
    if x >> i & 1 != 0 && x >> j & 1 == 0 {
        x ^ (1 << i) ^ (1 << j)
    } else {
        x
    }
}
fn substitutions(s: &mut Search, g: &[G]) {
    let mut h = g.to_vec();
    let mut swap = vec![];
    for i in 0..13 {
        for j in 0..13 {
            if i != j {
                swap.push((i, j));
            }
        }
    }
    let mut suffix = vec![vec![0u16; 8192]; 30];
    let mut src = (0..8192u16)
        .filter(|x| x.count_ones() == 4)
        .collect::<Vec<_>>();
    for &x in &src {
        suffix[29][x as usize] = x;
    }
    for q in (0..29).rev() {
        for &x in &src {
            suffix[q][x as usize] = suffix[q + 1][directed(x, g[q]) as usize];
        }
    }
    let mut rows = vec![];
    for p in 0..28 {
        for &a in &swap {
            h[p] = a;
            rows.clear();
            rows.extend(src.iter().map(|&x| directed(x, a)));
            for q in p + 1..29 {
                let dest = &suffix[q + 1];
                'pair: for &b in &swap {
                    let target = dest[directed(rows[0], b) as usize];
                    for i in 1..rows.len() {
                        if dest[directed(rows[i], b) as usize] != target {
                            rows.swap(1, i);
                            continue 'pair;
                        }
                    }
                    h[q] = b;
                    assert!(s.probe(&h));
                    h[q] = g[q];
                }
                for x in &mut rows {
                    *x = directed(*x, g[q]);
                }
            }
        }
        h[p] = g[p];
        for x in &mut src {
            *x = directed(*x, g[p]);
        }
        src.sort_unstable();
        src.dedup();
    }
}

use std::collections::HashMap;
type Table = HashMap<(u8, Vec<u16>), Vec<G>>;
fn state(src: &[u16]) -> (Vec<u16>, Vec<usize>) {
    let valid = src.iter().fold(0u16, |a, b| a | b) ^ src.iter().fold(!0u16, |a, b| a & b);
    let mut ids = (0..13).filter(|&i| valid >> i & 1 != 0).collect::<Vec<_>>();
    let mut degree = [0usize; 13];
    let mut sum = [0usize; 13];
    for &x in src {
        for &i in &ids {
            degree[i] += (x >> i & 1) as usize;
        }
    }
    for &x in src {
        let mut t = 0;
        for &i in &ids {
            if x >> i & 1 != 0 {
                t += degree[i] * degree[i];
            }
        }
        for &i in &ids {
            if x >> i & 1 != 0 {
                sum[i] += t;
            }
        }
    }
    ids.sort_by_key(|&i| (degree[i], sum[i]));
    let mut res = Vec::with_capacity(src.len());
    for &x in src {
        let mut y = 0;
        for (k, &i) in ids.iter().enumerate() {
            y |= (x >> i & 1) << k;
        }
        res.push(y);
    }
    res.sort_unstable();
    (res, ids)
}
fn follow(src: &[u16], a: G) -> Vec<u16> {
    let mut res = src.iter().map(|&x| directed(x, a)).collect::<Vec<_>>();
    res.sort_unstable();
    res.dedup();
    res
}
fn moves(dp: &mut Table, src: &[u16], k: u8) -> Vec<G> {
    if k == 0 || src.len() > (1usize << k) {
        return vec![];
    }
    let (row, ids) = state(src);
    let n = ids.len();
    let t = row[0].count_ones() as usize;
    if n - t > k as usize || t > k as usize {
        return vec![];
    }
    let key = (k, row);
    if !dp.contains_key(&key) {
        let mut g = vec![];
        for i in 0..n {
            for j in i + 1..n {
                if !key.1.iter().any(|&x| x >> i & 1 != 0 && x >> j & 1 == 0) {
                    continue;
                }
                // increasing degree implies the opposite mixed orientation exists too
                let h = follow(&key.1, (i, j));
                if k == 1 {
                    if h.len() == 1 {
                        g.push((i, j));
                    }
                } else if !moves(dp, &h, k - 1).is_empty() {
                    g.push((i, j));
                }
            }
        }
        assert!(dp.len() < 1400000);
        dp.insert(key.clone(), g);
    }
    dp[&key]
        .iter()
        .map(|&(i, j)| (ids[i].min(ids[j]), ids[i].max(ids[j])))
        .collect()
}
fn rebuild(dp: &mut Table, s: &mut Search, g: &mut Vec<G>, src: &[u16], p: usize) {
    if g.len() == 29 {
        assert_eq!(src.len(), 1);
        assert!(s.probe(g));
        return;
    }
    if paths(g, 13, true) > 6 || paths(g, 13, false) > 0 {
        return;
    }
    'next: for a in moves(dp, src, (29 - g.len()) as u8) {
        for &b in g[p..].iter().rev() {
            if a.0 == b.0 || a.0 == b.1 || a.1 == b.0 || a.1 == b.1 {
                break;
            }
            if b > a {
                continue 'next;
            }
        }
        g.push(a);
        rebuild(dp, s, g, &follow(src, a), p);
        g.pop();
    }
}
fn solve(s: &mut Search, roots: &[Vec<G>], p: usize) {
    let mut dp = Table::new();
    let mut deck = HashSet::new();
    for (k, g) in roots.iter().enumerate() {
        let mut h = g[..p].to_vec();
        if !deck.insert(key(&h)) {
            continue;
        }
        let mut src = (0..8192u16)
            .filter(|x| x.count_ones() == 4)
            .collect::<Vec<_>>();
        for &a in &h {
            src = follow(&src, a);
        }
        rebuild(&mut dp, s, &mut h, &src, p);
        s.seen.clear();
        if k % 25 == 0 {
            println!("suffix p={p} seeds={} states={} {:?}", k + 1, dp.len(), s.s);
        }
    }
    println!(
        "final p={p} prefixes={} states={} {:?}",
        deck.len(),
        dp.len(),
        s.s
    );
}

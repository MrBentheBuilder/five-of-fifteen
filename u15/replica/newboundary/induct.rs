// U4 lower bound via width induction, support-only closure and optional subsumption
use std::{collections::HashMap, env};
type W = u16;
const N: usize = 15;
fn take(s: &mut W) -> usize {
    let i = s.trailing_zeros() as usize;
    *s &= *s - 1;
    i
}
#[derive(Clone, Copy, Debug)]
struct State {
    raw: W,
    low: W,
    v: [u8; N],
}
#[derive(Clone)]
struct Data {
    s: State,
    rows: Box<[W]>,
}
impl State {
    fn possible(&self, n: usize, d: usize) -> bool {
        let mut c = [0usize; 6];
        for &a in &self.v[..n] {
            c[a as usize] += 1
        }
        let spent = d + 3 * c[1] + 2 * c[2] + c[3] + c[4] - 3 * n;
        if spent > 1 {
            return false;
        }
        if spent == 1 {
            return c[1] == 4 && c[2] + c[3] == 0;
        }
        c[1] >= 3
    }
    fn gate(&self, i: usize, j: usize, terminal: bool) -> Self {
        let (a, b) = (1 << i, 1 << j);
        let mut z = *self;
        z.raw &= !(a | b);
        z.low &= !(a | b);
        if self.raw & (a | b) != 0 {
            z.low |= a;
        }
        z.v[i] = (self.v[i] + self.v[j]).min(if terminal { 5 } else { 4 });
        z.v[j] = self.v[i].min(self.v[j]);
        z
    }
}
fn normalize(n: usize, rows: &mut [W], s: State) -> State {
    let mut f = [0u16; N];
    for &mut r in rows.iter_mut() {
        let mut x = r;
        while x != 0 {
            f[take(&mut x)] += 1;
        }
    }
    let mut sum = [0u64; N];
    let mut p = [0usize; N];
    for i in 0..n {
        p[i] = i;
    }
    for &mut r in rows.iter_mut() {
        let mut x = r;
        let mut t = 0u64;
        while x != 0 {
            t = t.wrapping_add(11400714819323198485u64.rotate_left(f[take(&mut x)] as u32));
        }
        x = r;
        let h = t.wrapping_mul(t);
        while x != 0 {
            let i = take(&mut x);
            sum[i] = sum[i].wrapping_add(h);
        }
    }
    p[..n].sort_unstable_by_key(|&i| (f[i], sum[i], i));
    let mut m = [0u16; N];
    let mut y = State {
        raw: 0,
        low: 0,
        v: [0; N],
    };
    for (a, &i) in p[..n].iter().enumerate() {
        m[i] = 1 << a;
        y.v[a] = s.v[i];
        y.raw |= ((s.raw >> i) & 1) << a;
        y.low |= ((s.low >> i) & 1) << a;
    }
    for v in rows.iter_mut() {
        let mut x = *v;
        let mut t = 0;
        while x != 0 {
            t |= m[take(&mut x)];
        }
        *v = t;
    }
    rows.sort_unstable();
    y
}
fn expand(n: usize, d: usize, data: &Data, mut emit: impl FnMut(&[W], State)) {
    let left = 3 * n - 11 - d;
    let rows = &data.rows;
    let s = data.s;
    let mut both = [0u16; N];
    let mut implies = [!0u16; N];
    let mut live = 0;
    let mut fixed = !0;
    for &r in rows.iter() {
        let mut x = r;
        live |= r;
        fixed &= r;
        while x != 0 {
            let i = take(&mut x);
            both[i] |= r;
            implies[i] &= r;
        }
    }
    let h = 4 - fixed.count_ones() as usize;
    let w = (live ^ fixed).count_ones() as usize;
    if rows.len() > 1usize << left || left < h.max(w - h) {
        return;
    }
    let mut img = Vec::with_capacity(rows.len());
    let mut av = live ^ fixed;
    while av != 0 {
        let i = take(&mut av);
        let mut choices = av & !implies[i];
        while choices != 0 {
            let j = take(&mut choices);
            if implies[j] & (1 << i) != 0 {
                continue;
            }
            let terminal = both[i] & (1 << j) == 0;
            let pair = (1 << i) | (1 << j);
            if !terminal && (s.low & pair != 0 || left == w - h) {
                continue;
            }
            let z = s.gate(i, j, terminal);
            if !z.possible(n, d + 1) {
                continue;
            }
            img.clear();
            for &r in rows.iter() {
                img.push(if r & pair == 1 << i { r ^ pair } else { r })
            }
            img.sort_unstable();
            img.dedup();
            assert!(img.len() > 1, "U4({}) witness of length {}", n, d + 1);
            if img.len() > 1usize << (left - 1) {
                continue;
            }
            let x = normalize(n, &mut img, z);
            emit(&img, x);
        }
    }
}
#[derive(Default)]
struct Bucket {
    next: Vec<(W, usize)>,
    end: Vec<usize>,
}
impl Bucket {
    fn add(tree: &mut Vec<Self>, v: &[W], id: usize) {
        let mut pos = 0;
        for &a in v.iter().take(4) {
            if let Some(&(_, nxt)) = tree[pos].next.iter().find(|(w, _)| *w == a) {
                pos = nxt;
            } else {
                let k = tree.len();
                tree.push(Self::default());
                tree[pos].next.push((a, k));
                pos = k;
            }
        }
        tree[pos].end.push(id);
    }
    fn included(&self, tree: &[Self], layer: &[Data], seen: &[bool], budget: &mut i32) -> bool {
        for &i in &self.end {
            *budget -= 1;
            if *budget < 0 {
                return false;
            }
            if layer[i].rows.iter().all(|&x| seen[x as usize]) {
                return true;
            }
        }
        for &(a, idx) in &self.next {
            if seen[a as usize] {
                if tree[idx].included(tree, layer, seen, budget) {
                    return true;
                }
                if *budget < 0 {
                    return false;
                }
            }
        }
        false
    }
}
fn prune(layer: &mut Vec<Data>) {
    let mut freq = vec![0u32; 1 << N];
    let mut seen = vec![false; 1 << N];
    for e in layer.iter() {
        for &x in e.rows.iter() {
            freq[x as usize] += 1;
        }
    }
    for e in layer.iter_mut() {
        e.rows.sort_unstable_by_key(|&x| freq[x as usize]);
    }
    layer.sort_unstable_by_key(|s| s.rows.len());
    let mut tree = vec![Bucket::default()];
    let mut used = 0;
    for i in 0..layer.len() {
        let v = &layer[i].rows;
        for &x in v.iter() {
            seen[x as usize] = true;
        }
        let mut budget = 1024;
        let dominated = tree[0].included(&tree, layer, &seen, &mut budget);
        for &x in v.iter() {
            seen[x as usize] = false;
        }
        if dominated {
            continue;
        }
        Bucket::add(&mut tree, v, used);
        layer.swap(i, used);
        used += 1;
    }
    layer.truncate(used);
}
include!("dominate.rs");
fn run(n: usize) {
    let start = std::time::Instant::now();
    let mut layer = vec![Data {
        s: State {
            raw: (1 << n) - 1,
            low: 0,
            v: [1; N],
        },
        rows: (0..1u16 << n).filter(|x| x.count_ones() == 4).collect(),
    }];
    for d in 0..3 * n - 11 {
        let mut next = HashMap::new();
        let mut hits = 0usize;
        let mut cells = 0usize;
        for v in &layer {
            expand(n, d, v, |r, s| {
                hits += 1;
                if !next.contains_key(r) {
                    next.insert(Box::<[u16]>::from(r), s);
                    cells += r.len();
                    assert!(cells + next.len() * 40 < 260_000_000, "manual memory limit");
                }
            });
        }
        let distinct = next.len();
        layer.clear();
        layer.extend(next.into_iter().map(|(rows, s)| Data { rows, s }));
        prune(&mut layer);
        reduce(n, &mut layer);
        println!(
            "n={} d={} trials={} unique={} cells={} kept={} sec={:.3}",
            n,
            d + 1,
            hits,
            distinct,
            cells,
            layer.len(),
            start.elapsed().as_secs_f64()
        );
        if layer.is_empty() {
            return;
        }
    }
    assert!(layer.is_empty())
}
fn main() {
    for s in env::args().skip(1) {
        run(s.parse().unwrap())
    }
}

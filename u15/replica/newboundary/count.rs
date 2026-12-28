// Independent grid of normalized serial counts. No graph files or previous totals used.
use std::{collections::HashMap, env};
type Row = u16;
const N: usize = 15;
type Tags = [u8; N];
// 0 absent, 1 raw, 2+ = depth+1 (extra credit against the initial matched highs if required)
fn step(x: u8) -> u8 {
    if x == 0 {
        0
    } else {
        x + 1
    }
}
fn take(m: &mut Row) -> usize {
    let i = m.trailing_zeros() as usize;
    *m &= *m - 1;
    i
}
#[derive(Clone, Copy)]
struct Shadow {
    // overestimates of conditioned weights, including 0 at the fixed-one carrier
    w: [[u8; N]; N],
    high: [u8; N],
    width: usize,
    elementary: bool,
}
impl Shadow {
    fn new(n: usize, enabled: bool, elementary: bool) -> Self {
        let mut res = Self {
            w: [[1; N]; N],
            high: [0; N],
            width: if enabled { n } else { 0 },
            elementary,
        };
        for x in 0..n {
            res.w[x][x] = 0;
        }
        res
    }
    fn gate(&mut self, a: usize, b: usize) {
        for x in 0..self.width {
            let v = &mut self.w[x];
            let p = v[a];
            let q = v[b];
            v[b] = p.min(q);
            v[a] = (p + q).min(5);
            if v[b] == 0 {
                self.high[x] += 1;
            }
        }
    }
    fn ok(&self, used: usize, active: u16) -> bool {
        for x in 0..self.width {
            let d = self.high[x];
            if d < 2 {
                continue;
            }
            assert!(d <= 3);
            let v = &self.w[x][..self.width];
            if d == 2 && active & (1 << v.iter().position(|z| *z == 0).unwrap()) == 0 {
                continue;
            }
            // forced to end after the third high encounter.
            let mut c = [0i32; 6];
            for &z in v {
                c[z as usize] += 1
            }
            assert_eq!(c[0], 1);
            let p = 3 * c[1] + 2 * c[2] + c[3] + c[4];
            let cost = used as i32 - d as i32 - 3 * (self.width as i32 - 1) + p;
            if cost > 2 || (!self.elementary && cost == 2 && (c[1] + c[2] >= 6)) {
                return false;
            }
        }
        true
    }
}
struct Solver {
    stoplo: u8,
    stophi: u8,
    total: usize,
    mem: HashMap<Vec<Row>, u64>,
    rejects: u64,
    visits: u64,
}
impl Solver {
    fn count(
        &mut self,
        left: usize,
        rows: &[Row],
        active: Row,
        lo: Tags,
        hi: Tags,
        proj: &Shadow,
    ) -> u64 {
        self.visits += 1;
        if active == 0 {
            assert_eq!(left, 0, "premature optimum");
            return 1;
        }
        let w = active.count_ones() as usize;
        let h = rows[0].count_ones() as usize;
        if h.max(w - h) > left || rows.len() > (1usize << left) {
            return 0;
        }
        if !proj.ok(self.total - left, active) {
            self.rejects += 1;
            return 0;
        }
        // The argument of this call consists of distinct rows in original wire positions.
        let mut freq = [0u16; N];
        let mut together = [0u16; N];
        let mut forced = [u16::MAX; N];
        let mut neither = [0u16; N];
        for &r in rows {
            let mut ones = r;
            while ones != 0 {
                let a = take(&mut ones);
                freq[a] += 1;
                together[a] |= r;
                forced[a] &= r;
            }
            let mut zeros = active ^ r;
            while zeros != 0 {
                let a = take(&mut zeros);
                neither[a] |= !r;
            }
        }
        // Cheap lower bounds via any cliques of jointly active ones, respectively zeros.
        for (c, needed) in [(&together, h), (&neither, w - h)] {
            if left >= 2 * (w - needed) {
                continue;
            }
            let mut rest = active;
            let mut score = w - needed;
            while rest != 0 {
                let i = take(&mut rest);
                rest &= c[i];
                score += 1;
            }
            if score > left + needed {
                return 0;
            }
        }
        // Relabeling by column data, followed by the original wire as a last tie-break.
        let mut list = [0usize; N];
        let mut t = active;
        for i in 0..w {
            list[i] = take(&mut t)
        }
        list[..w].sort_unstable_by_key(|&a| (lo[a], hi[a], freq[a], a));
        let mut key = Vec::with_capacity(2 + w + rows.len());
        key.push(left as u16);
        key.push(w as u16);
        let mut dest = [0u16; N];
        for (j, &a) in list[..w].iter().enumerate() {
            dest[a] = 1 << j;
            key.push(hi[a] as u16 * 256 + lo[a] as u16);
        }
        for &r in rows {
            let mut x = r;
            let mut y = 0;
            while x != 0 {
                y |= dest[take(&mut x)]
            }
            key.push(y);
        }
        key[w + 2..].sort_unstable();
        if let Some(&val) = self.mem.get(&key) {
            return val;
        }
        let mut total = 0u64;
        let mut result = Vec::with_capacity(rows.len());
        let mut low = active;
        while low != 0 {
            let a = take(&mut low);
            let mut mates = low & !forced[a];
            while mates != 0 {
                let b = take(&mut mates);
                if forced[b] & (1 << a) != 0 || lo[a] == 1 && hi[a] == 1 && lo[b] == 1 && hi[b] == 1
                {
                    continue;
                }
                let z = together[a] & (1 << b) == 0;
                let o = neither[a] & (1 << b) == 0;
                let x = step(lo[a].max(lo[b]));
                let y = step(hi[a].max(hi[b]));
                if x >= self.stoplo && !z || y >= self.stophi && !o {
                    continue;
                }
                let mut mask = active;
                if z {
                    mask ^= 1 << a;
                }
                if o {
                    mask ^= 1 << b;
                }
                if (mask.count_ones() as usize) < w - 2 {
                    panic!()
                }
                let mut l = lo;
                let mut u = hi;
                l[a] = x;
                l[b] = 0;
                u[a] = 0;
                u[b] = y;
                let mut child = *proj;
                child.gate(a, b);
                let pair = (1 << a) | (1 << b);
                result.clear();
                for &r in rows {
                    let e = if r & pair == 1 << a { r ^ pair } else { r };
                    result.push(e & mask);
                }
                result.sort_unstable();
                result.dedup();
                let suffix = self.count(left - 1, &result, mask, l, u, &child);
                total = total.checked_add(suffix).expect("serial count overflow");
            }
        }
        self.mem.insert(key, total);
        total
    }
}
fn test(n: usize, t: usize, m: usize, kind: &str) {
    let total = if t == 5 && n == 8 {
        12
    } else if kind == "r" {
        3 * n - 11
    } else {
        3 * n - 10
    };
    let short = kind == "s" || kind == "p" || kind == "w" || kind == "r";
    let mut solver = Solver {
        stoplo: if short {
            3
        } else if n == 8 {
            30
        } else if n == 9 {
            5
        } else {
            4
        },
        stophi: if n == 8 {
            45
        } else if kind == "r" {
            3
        } else {
            4
        },
        total,
        mem: HashMap::new(),
        rejects: 0,
        visits: 0,
    };
    let mut lo = [1u8; N];
    let mut hi = [1u8; N];
    let mut proj = Shadow::new(n, kind == "p" || kind == "w", kind == "w");
    let end = 1u16 << n;
    let mut rows = (0..end)
        .filter(|r| r.count_ones() == t as u32)
        .collect::<Vec<_>>();
    for j in 0..m {
        let a = 2 * j;
        let b = a + 1;
        lo[a] = 2;
        lo[b] = 0;
        hi[a] = 0;
        hi[b] = if kind == "f" { 3 } else { 2 };
        proj.gate(a, b);
        rows.retain(|r| r & (3 << a) != 1 << a);
    }
    let count = solver.count(total - m, &rows, end - 1, lo, hi, &proj);
    println!(
        "n={} t={} kind={} m={} paths={} memo={} visits={} projection={}",
        n,
        t,
        kind,
        m,
        count,
        solver.mem.len(),
        solver.visits,
        solver.rejects
    );
}
fn main() {
    for spec in env::args().skip(1) {
        let kind = &spec[0..1];
        let mut bits = spec[1..].split('_');
        let n: usize = bits.next().unwrap().parse().unwrap();
        let t = if kind == "e" { 4 } else { 5 };
        if let Some(m) = bits.next() {
            test(n, t, m.parse().unwrap(), kind)
        } else {
            for m in 1..=n / 2 {
                test(n, t, m, kind)
            }
        }
    }
}

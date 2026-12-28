#[derive(Clone)]
struct Shape {
    matches: [[u16; N]; N],
    freq: [u16; N],
    // f(k) sorted, g(k) sorted
    key: [u16; 2 * N],
    size: u16,
}
impl Shape {
    fn new(d: &Data, n: usize) -> Self {
        let mut matches = [[0u16; N]; N];
        let mut f = [0u16; N];
        let mut key = [0u16; 2 * N];
        let k = d.rows.len() as u16;
        for &r in d.rows.iter() {
            let mut y = r;
            while y != 0 {
                let i = take(&mut y);
                f[i] += 1;
                let mut z = r;
                while z != 0 {
                    matches[i][take(&mut z)] += 1;
                }
            }
        }
        for i in 0..n {
            key[i] = f[i];
            key[N + i] = k - f[i];
        }
        Self {
            matches,
            freq: f,
            key,
            size: k,
        }
    }
}
struct Test<'a> {
    k: &'a Shape,
    j: &'a Shape,
    rows: &'a [W],
    seen: &'a [bool],
    perm: [W; N],
    nodes: i32,
}
impl Test<'_> {
    fn try_all(&mut self, un: W, allow: [W; N]) -> bool {
        if un == 0 {
            for &r in self.rows {
                let mut b = r;
                let mut img = 0;
                while b != 0 {
                    img |= self.perm[take(&mut b)];
                }
                if !self.seen[img as usize] {
                    return false;
                }
            }
            return true;
        }
        self.nodes -= 1;
        if self.nodes < 0 {
            return false;
        }
        let mut tmp = un;
        let mut a = N;
        let mut best = 99;
        while tmp != 0 {
            let i = take(&mut tmp);
            let n = allow[i].count_ones();
            if n < best {
                a = i;
                best = n;
            }
        }
        let rest = un ^ (1 << a);
        let mut choices = allow[a];
        'next: while choices != 0 {
            let b = take(&mut choices);
            let mut old = rest;
            let mut new = allow;
            let mut all = 0;
            let x = self.k.freq[a];
            let y = self.j.freq[b];
            while old != 0 {
                let i = take(&mut old);
                let u = self.k.freq[i];
                let joint = self.k.matches[a][i];
                let mut opts = allow[i] & !(1 << b);
                let mut filtered = 0;
                while opts != 0 {
                    let j = take(&mut opts);
                    let v = self.j.freq[j];
                    let both = self.j.matches[b][j];
                    if joint <= both
                        && u - joint <= v - both
                        && x - joint <= y - both
                        && self.k.size + joint - u - x <= self.j.size + both - v - y
                    {
                        filtered |= 1 << j;
                    }
                }
                if filtered == 0 {
                    continue 'next;
                }
                all |= filtered;
                new[i] = filtered;
            }
            if all.count_ones() < rest.count_ones() {
                continue;
            }
            self.perm[a] = 1 << b;
            if self.try_all(rest, new) {
                return true;
            }
            if self.nodes < 0 {
                break;
            }
        }
        false
    }
}
fn fits(k: &Shape, j: &Shape, rows: &[W], seen: &[bool], n: usize) -> bool {
    let mut valid = true;
    for i in 0..N * 2 {
        valid &= k.key[i] <= j.key[i];
    }
    if !valid {
        return false;
    }
    let mut allow = [0u16; N];
    let slack = j.size - k.size;
    for i in 0..n {
        let a = k.freq[i];
        let mut opts = 0;
        for b in 0..n {
            let t = j.freq[b];
            if t >= a && t <= a + slack {
                opts |= 1 << b
            }
        }
        if opts == 0 {
            return false;
        }
        allow[i] = opts;
    }
    let mut t = Test {
        k,
        j,
        rows,
        seen,
        perm: [0; N],
        nodes: 80,
    };
    t.try_all((1 << n) - 1, allow)
}
include!("forest.rs");
fn reduce(n: usize, layer: &mut Vec<Data>) {
    let mut seen = vec![false; 1 << n];
    let mut kept: Vec<Shape> = Vec::new();
    let mut cnt = 0;
    let mut f = Forest {
        tree: vec![],
        order: vec![],
        level: vec![],
    };
    let mut keys = vec![];
    let mut total = 0u64;
    for ix in 0..layer.len() {
        let j = Shape::new(&layer[ix], n);
        let rows = &layer[ix].rows;
        for &v in rows.iter() {
            seen[v as usize] = true;
        }
        let sig = sign(&j, n);
        let pass = !f.find(&sig, &keys, &mut |i| {
            total += 1;
            fits(&kept[i], &j, &layer[i].rows, &seen, n)
        });
        for &v in rows.iter() {
            seen[v as usize] = false;
        }
        if pass {
            layer.swap(cnt, ix);
            cnt += 1;
            kept.push(j);
            keys.push(sig);
            f.append(&keys)
        }
    }
    print!("checks={} ", total);
    layer.truncate(cnt);
}

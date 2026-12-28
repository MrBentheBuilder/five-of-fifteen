const DIM: usize = 96;
type Sig = [u8; DIM];
fn accept(min: &Sig, goal: &Sig) -> bool {
    let mut x = 0u8;
    for i in 0..DIM {
        x |= min[i].saturating_sub(goal[i]);
    }
    x == 0
}
fn sign(s: &Shape, n: usize) -> Sig {
    let mut sig = [0u8; DIM];
    for i in 0..N * 2 {
        sig[i] = s.key[i].min(255) as u8;
    }
    for i in 0..n {
        for j in 0..n {
            if i != j {
                let a = s.freq[i];
                let b = s.freq[j];
                let ab = s.matches[i][j];
                sig[32 + i] += (ab != 0) as u8;
                sig[48 + i] += (a > ab) as u8;
                sig[64 + i] += (b > ab) as u8;
                sig[80 + i] += (s.size + ab > a + b) as u8;
            }
        }
    }
    for j in 2..6 {
        sig[16 * j..16 * j + n].sort_unstable()
    }
    sig
}
struct Group {
    lo: Sig,
    left: u32,
    stop: u32,
}
struct Forest {
    tree: Vec<Group>,
    order: Vec<usize>,
    level: Vec<usize>,
}
impl Forest {
    fn build(&mut self, base: usize, end: usize, keys: &[Sig]) -> usize {
        let cur = self.tree.len();
        let mut lo = [u8::MAX; DIM];
        let mut hi = [0u8; DIM];
        for &ix in self.order[base..end].iter() {
            let t = &keys[ix];
            for j in 0..DIM {
                lo[j] = lo[j].min(t[j]);
                hi[j] = hi[j].max(t[j]);
            }
        }
        self.tree.push(Group {
            lo,
            left: base as u32,
            stop: end as u32,
        });
        if end - base > 16 {
            let mut best = 0;
            let mut choice = 0;
            for j in 0..DIM {
                if hi[j] == lo[j] {
                    continue;
                }
                let step = if j < 32 {
                    if j < N {
                        10
                    } else {
                        3
                    }
                } else {
                    28
                };
                let rank = (hi[j] - lo[j]) as usize * step;
                if rank > best {
                    best = rank;
                    choice = j;
                }
            }
            if best > 0 {
                let mid = (base + end) / 2;
                self.order[base..end]
                    .select_nth_unstable_by_key(mid - base, |&ix| keys[ix][choice]);
                self.build(base, mid, keys);
                let right = self.build(mid, end, keys);
                self.tree[cur].left = right as u32;
                self.tree[cur].stop = 0;
            }
        }
        cur
    }
    fn append(&mut self, keys: &[Sig]) {
        let i = self.order.len();
        self.order.push(i);
        let end = i + 1;
        if end % 64 != 0 {
            return;
        }
        let start = end - (end & end.wrapping_neg());
        let take = (end / 64).trailing_zeros() as usize;
        for _ in 0..take {
            let at = self.level.pop().unwrap();
            self.tree.truncate(at);
        }
        let at = self.build(start, end, keys);
        self.level.push(at);
    }
    fn find(&self, tar: &Sig, src: &[Sig], test: &mut impl FnMut(usize) -> bool) -> bool {
        fn walk(
            t: &Forest,
            id: usize,
            tar: &Sig,
            src: &[Sig],
            test: &mut impl FnMut(usize) -> bool,
        ) -> bool {
            let g = &t.tree[id];
            if !accept(&g.lo, tar) {
                return false;
            }
            if g.stop == 0 {
                return walk(t, id + 1, tar, src, test) || walk(t, g.left as usize, tar, src, test);
            }
            for &ix in t.order[g.left as usize..g.stop as usize].iter() {
                if accept(&src[ix], tar) && test(ix) {
                    return true;
                }
            }
            false
        }
        for &i in &self.level {
            if walk(self, i, tar, src, test) {
                return true;
            }
        }
        let k = self.order.len();
        for i in k / 64 * 64..k {
            if accept(&src[i], tar) && test(i) {
                return true;
            }
        }
        false
    }
}

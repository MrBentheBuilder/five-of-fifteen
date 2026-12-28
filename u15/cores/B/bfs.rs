fn signature(g: &[G]) -> Vec<u8> {
    let n = g.len();
    let mut src = vec![[0; 2]; n + 1];
    let mut dst = src.clone();
    let mut port = [0; 14];
    for (i, &(a, b)) in g.iter().enumerate() {
        let j = i + 1;
        for (t, w) in [a, b].into_iter().enumerate() {
            let prev = port[w];
            src[j][t] = prev;
            if prev > 0 {
                dst[prev / 2][prev % 2] = j;
            }
            port[w] = 2 * j + t;
        }
    }
    let mut v = (1..=n).collect::<Vec<_>>();
    let mut color = vec![0; n + 1];
    let mut count = 0;
    for _ in 0..n {
        let mut key = vec![[0; 5]; n + 1];
        for i in 1..=n {
            let mut pred = src[i].map(|z| 2 * color[z / 2] + z % 2);
            pred.sort_unstable();
            key[i] = [
                color[i],
                pred[0],
                pred[1],
                color[dst[i][0]],
                color[dst[i][1]],
            ];
        }
        v.sort_by_key(|&i| key[i]);
        let mut k = 1;
        for (l, &i) in v.iter().enumerate() {
            if l > 0 && key[v[l - 1]] != key[i] {
                k += 1;
            }
            color[i] = k;
        }
        if k == n || k == count {
            break;
        }
        count = k;
    }
    for (l, &i) in v.iter().enumerate() {
        color[i] = l + 1;
    }
    let mut result = Vec::with_capacity(2 * n);
    for i in v {
        let mut pred = src[i].map(|z| (2 * color[z / 2] + z % 2) as u8);
        pred.sort_unstable();
        result.extend(pred);
    }
    result
}
fn delete(g: &[G], x: usize, high: bool) -> Vec<G> {
    let mut ids = (0..14)
        .map(|i| {
            if i < x {
                i
            } else if i > x {
                i - 1
            } else {
                99
            }
        })
        .collect::<Vec<_>>();
    let mut h = vec![];
    for &(i, j) in g {
        let a = ids[i];
        let b = ids[j];
        if a.max(b) == 99 {
            ids[i] = if high { a.min(b) } else { 99 };
            ids[j] = if high { 99 } else { a.min(b) };
        } else {
            h.push((a, b));
        }
    }
    h
}
fn encode(g: &[G]) -> Vec<u8> {
    g.iter().map(|&(a, b)| (a * 16 + b) as u8).collect()
}
fn decode(g: &[u8]) -> Vec<G> {
    g.iter()
        .map(|&b| ((b / 16) as usize, (b % 16) as usize))
        .collect()
}
fn bfs(roots: &[Vec<G>], steps: usize) {
    let s = Search::new(13);
    let mut ds = HashSet::new();
    let mut cs = HashSet::new();
    let mut queue = std::collections::VecDeque::new();
    for g in roots {
        if cs.insert(signature(g)) {
            queue.push_back(encode(g));
        }
    }
    println!("Initial classes {}", cs.len());
    let initial = cs.len();
    let mut tested = 0;
    let mut full = 0;
    let hightest = binary::<32>(14, 5);
    let lowtest = binary::<16>(14, 4);
    let low = binary::<5>(13, 3);
    while let Some(raw) = queue.pop_front() {
        let g = decode(&raw);
        let out = valid(&s.base.0, &s.base.1, 13, &g);
        assert_ne!(out, 0);
        tested += 1;
        if (paths(&g, 13, true) > 6 || paths(&g, 13, false) > 0)
            && !(steps >= 1000 && tested <= initial)
        {
            continue;
        }
        let mut high_hit = false;
        lifts(&g, 13, out, true, &s.h, |d| {
            high_hit = true;
            assert_eq!(valid(&hightest.0, &hightest.1, 14, &d), out | 1 << 13);
            if !ds.insert(signature(&d)) {
                return false;
            }
            assert_eq!(paths(&d, 14, true) + paths(&d, 14, false), 0);
            let target = out | 1 << 13;
            lifts(&d, 14, target, false, &s.l, |e| {
                check(&e, 15, 5, target);
                println!("verified mask={target} {}", show(&e));
                std::process::exit(0);
            });
            for x in 0..14 {
                let h = delete(&d, x, true);
                if h.len() == 29 && cs.insert(signature(&h)) {
                    queue.push_back(encode(&h));
                }
            }
            false
        });
        if tested <= steps.min(initial) && (steps > initial || high_hit) {
            full += 1;
            lifts(&g, 13, out, false, &low, |b| {
                assert_eq!(valid(&lowtest.0, &lowtest.1, 14, &b), out);
                if steps <= initial && paths(&b, 14, true) > 6 {
                    return false;
                }
                for x in 0..14 {
                    let h = delete(&b, x, false);
                    if h.len() == 29 && cs.insert(signature(&h)) {
                        queue.push_back(encode(&h));
                    }
                }
                false
            });
        }
        if tested % 20000 == 0 {
            println!(
                "visited {tested} classes={} expansions={} low={full}",
                cs.len(),
                ds.len()
            );
        }
        if cs.len() > 1800000 {
            println!("SIZE LIMIT");
            break;
        }
    }
    println!(
        "visited {tested} classes={} expansions={} low={full} queue={}",
        cs.len(),
        ds.len(),
        queue.len()
    );
}

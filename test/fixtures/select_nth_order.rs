// select_nth_unstable(_by/_by_key) leaves the other elements in the order rustc does: std's
// partition_at_index (insertion sort, pivot choice, cyclic Lomuto partition, median of medians).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct P {
    k: u32,
    tag: u32,
}

fn lcg(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(1103515245).wrapping_add(12345);
    *s >> 8
}

fn checksum(v: &[u32]) -> u32 {
    v.iter().enumerate().fold(0u32, |h, (i, &x)| h.wrapping_mul(31).wrapping_add(x ^ i as u32))
}

fn main() {
    let mut s = 7u32;
    for &n in &[1usize, 2, 5, 16, 17, 20, 33, 64, 65, 100, 257, 1000, 3000] {
        for &modulo in &[1000u32, 7] {
            for &at in &[0usize, n / 3, n / 2, n - 1] {
                let base: Vec<u32> = (0..n).map(|_| lcg(&mut s) % modulo).collect();
                let mut v = base.clone();
                let (_, m, _) = v.select_nth_unstable(at);
                let m = *m;
                let mut w = base.clone();
                w.select_nth_unstable_by(at, |a, b| b.cmp(a));
                let mut x = base.clone();
                x.select_nth_unstable_by_key(at, |a| *a % 10);
                println!("{n} {modulo} {at}: {m} {} {} {}", checksum(&v), checksum(&w), checksum(&x));
                if n <= 20 {
                    println!("  {:?}", v);
                }
            }
        }
    }
    // Sorted, reversed and all-equal inputs.
    for n in [50usize, 500] {
        let mut a: Vec<u32> = (0..n as u32).collect();
        a.select_nth_unstable(n / 4);
        let mut b: Vec<u32> = (0..n as u32).rev().collect();
        b.select_nth_unstable(n / 4);
        let mut c = vec![3u32; n];
        c.select_nth_unstable(n / 4);
        println!("{} {} {}", checksum(&a), checksum(&b), checksum(&c));
    }
    // Many repeats of the pivot after a first partition (the ancestor-pivot branch), and a
    // struct ordered by key with a distinguishing tag.
    let mut ps: Vec<P> = (0..200).map(|i| P { k: lcg(&mut s) % 4, tag: i }).collect();
    ps.select_nth_unstable_by_key(150, |p| p.k);
    let tags: Vec<u32> = ps.iter().map(|p| p.tag).collect();
    println!("{}", checksum(&tags));
    println!("{:?}", &tags[..20]);
    // Worst cases that drive the loop into median of medians.
    let mut adv: Vec<u32> = (0..5000).map(|i| (i * 7919 % 5000) as u32 ^ (i as u32 & 3)).collect();
    adv.select_nth_unstable(2500);
    println!("{}", checksum(&adv));
    // McIlroy's adversary: a comparator that freezes values as it's asked, so every pivot is
    // bad and the loop falls back to median of medians; then the input it built, replayed.
    let n = 2000usize;
    let gas = n as u32;
    let mut val = vec![gas; n];
    let mut solid = 0u32;
    let mut candidate = 0u32;
    let mut idx: Vec<u32> = (0..n as u32).collect();
    let mut calls = 0u32;
    idx.select_nth_unstable_by(n / 2, |&x, &y| {
        calls += 1;
        let (xu, yu) = (x as usize, y as usize);
        if val[xu] == gas && val[yu] == gas {
            if x == candidate {
                val[xu] = solid;
            } else {
                val[yu] = solid;
            }
            solid += 1;
        }
        if val[xu] == gas {
            candidate = x;
        } else if val[yu] == gas {
            candidate = y;
        }
        val[xu].cmp(&val[yu])
    });
    println!("{} {} {}", calls, solid, checksum(&idx));
    let mut replay = val.clone();
    let m = *replay.select_nth_unstable(n / 2).1;
    println!("{} {}", m, checksum(&replay));
}

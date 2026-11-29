// Tuples holding `&mut` to numbers built away from a plain `let` of a literal: `Some((1, &mut x))`,
// an `if` / `else` of tuples, a generic `-> (u8, T)`, an `Option<(usize, &mut i32)>` filled in a
// loop, `.map(|x| (-*x, x))` collected, and a tuple's `&mut` field passed to a closure.
use std::collections::HashMap;

fn pairs<'a>(a: &'a mut i32, b: &'a mut i32) -> Vec<(u8, &'a mut i32)> {
    vec![(1, a), (2, b)]
}

fn bump_all(v: Vec<(u8, &mut i32)>) {
    for (k, r) in v {
        *r += k as i32 * 100;
    }
}

fn main() {
    let (mut x, mut y) = (1, 2);
    let mut v = pairs(&mut x, &mut y);
    for (k, r) in v.iter_mut() {
        **r += *k as i32;
    }
    drop(v);
    println!("a {x} {y}");

    bump_all(pairs(&mut x, &mut y));
    println!("b {x} {y}");

    let o = Some((1, &mut x));
    if let Some((_, r)) = o {
        *r += 5;
    }
    println!("c {x}");

    let mut nums = vec![3, 1, 2];
    if let Some((i, r)) = nums.iter_mut().enumerate().max_by_key(|(_, x)| **x) {
        *r = 0;
        println!("d {i}");
    }
    println!("d {:?}", nums);

    let ks = [10, 20, 30];
    for (r, k) in nums.iter_mut().zip(ks) {
        *r += k;
    }
    println!("e {:?}", nums);

    let mut tagged: Vec<(i32, &mut i32)> = nums.iter_mut().map(|x| (-*x, x)).collect();
    tagged.sort_by_key(|t| t.0);
    for (rank, (_, r)) in tagged.into_iter().enumerate() {
        *r = rank as i32;
    }
    println!("f {:?}", nums);

    let mut m: HashMap<&str, i32> = HashMap::new();
    m.insert("a", 1);
    m.insert("b", 2);
    let mut es: Vec<(&&str, &mut i32)> = m.iter_mut().collect();
    es.sort();
    for (_, v) in es {
        *v *= 10;
    }
    let mut out: Vec<_> = m.into_iter().collect();
    out.sort();
    println!("g {:?}", out);

    let mut a = 1;
    let mut b = 2;
    let t = if a < b { (0, &mut a) } else { (1, &mut b) };
    *t.1 += 40;
    println!("h {a} {b}");

    let mut c = 5;
    let mk = |r: &mut i32| *r += 1;
    let pair = (7u8, &mut c);
    mk(pair.1);
    println!("i {c}");

    let mut d = 1;
    let w = wrap(&mut d);
    *w.1 += 1;
    println!("j {d}");

    let mut cs = [1, 2, 3];
    let mut found: Option<(usize, &mut i32)> = None;
    for (i, r) in cs.iter_mut().enumerate() {
        if *r == 2 {
            found = Some((i, r));
        }
    }
    if let Some((_, r)) = found {
        *r = 99;
    }
    println!("k {:?}", cs);
    loops();
}

fn wrap<T>(x: T) -> (u8, T) {
    (0, x)
}

#[allow(dead_code)]
fn loops() {
    let mut v = vec![1, 2, 3];
    let mut f: Option<&mut i32> = None;
    for r in v.iter_mut() {
        if *r == 2 {
            f = Some(r);
        }
    }
    if let Some(r) = f {
        *r = 9;
    }
    let mut picked: Vec<&mut i32> = Vec::new();
    for (i, r) in v.iter_mut().enumerate() {
        if i != 1 {
            picked.push(r);
        }
    }
    for r in picked {
        *r += 100;
    }
    println!("l {:?}", v);
    let mut n = 1;
    let t = match n {
        1 => (1u8, &mut n),
        _ => unreachable!(),
    };
    *t.1 += 1;
    println!("m {n}");
}

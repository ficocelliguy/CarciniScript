// Maps whose values are `&mut` numbers or strings: the values are slots over the borrowed
// places, so writes through the map reach them.
use std::collections::{BTreeMap, HashMap};

#[derive(Debug)]
struct Reg<'a> {
    m: HashMap<u8, &'a mut i32>,
}

fn bump_all(m: &mut BTreeMap<&str, &mut i32>) {
    for (_, v) in m.iter_mut() {
        **v += 1;
    }
}

fn total(m: &BTreeMap<&str, &mut i32>) -> i32 {
    m.values().map(|v| **v).sum()
}

fn main() {
    // Filled from `iter_mut()`.
    let mut a = [1, 2, 3];
    let mut m: HashMap<u8, &mut i32> = HashMap::new();
    for (i, s) in a.iter_mut().enumerate() {
        m.insert(i as u8, s);
    }
    for (_, s) in m.iter_mut() {
        **s *= 10;
    }
    println!("{:?}", a);

    // `get_mut`, `if let`, `values_mut`, indexing and `get`.
    let mut x = 1;
    let mut y = 2;
    {
        let mut m: HashMap<u8, &mut i32> = HashMap::new();
        m.insert(0, &mut x);
        m.insert(1, &mut y);
        **m.get_mut(&0).unwrap() += 5;
        if let Some(r) = m.get_mut(&1) {
            **r *= 3;
        }
        for v in m.values_mut() {
            **v += 100;
        }
        println!("{}", m[&0]);
        println!("{}", *m.get(&1).unwrap());
    }
    println!("{} {}", x, y);

    // A `BTreeMap` parameter, `{:?}`, loops, adapters, and what `insert` / `remove` hand back.
    let mut a = 1;
    let mut b = 2;
    let mut c = 3;
    {
        let mut m: BTreeMap<&str, &mut i32> = BTreeMap::new();
        m.insert("a", &mut a);
        m.insert("b", &mut b);
        bump_all(&mut m);
        println!("{:?}", m);
        println!("{}", total(&m));
        for (k, v) in &m {
            println!("{} {}", k, v);
        }
        for v in m.values() {
            println!("v {}", v);
        }
        m.values_mut().for_each(|v| **v *= 2);
        let mx = m.values().map(|v| **v).max().unwrap();
        println!("max {}", mx);
        if let Some(old) = m.insert("a", &mut c) {
            *old += 1000;
        }
        **m.get_mut("a").unwrap() += 7;
        let r = m.remove("b").unwrap();
        *r -= 1;
        println!("{:?} {}", m, m.len());
    }
    println!("{} {} {}", a, b, c);

    // Collected from `iter_mut()`.
    let mut xs = vec![5, 6];
    let mut h: HashMap<usize, &mut i32> = xs.iter_mut().enumerate().collect();
    for v in h.values_mut() {
        **v = -**v;
    }
    let _ = &mut h;
    println!("{:?}", xs);

    // A map whose type isn't written, and `&mut String` values.
    let mut n = 1;
    let mut s = String::from("hi");
    {
        let mut m = HashMap::new();
        m.insert(0u8, &mut n);
        **m.get_mut(&0).unwrap() += 1;
        let mut t: HashMap<u8, &mut String> = HashMap::new();
        t.insert(0, &mut s);
        t.get_mut(&0).unwrap().push('!');
    }
    println!("{} {}", n, s);

    // A struct's field.
    let mut z = 5;
    {
        let mut r = Reg { m: HashMap::new() };
        r.m.insert(1, &mut z);
        **r.m.get_mut(&1).unwrap() += 1;
        for v in r.m.values_mut() {
            **v += 1;
        }
        println!("{:?}", r);
        println!("{}", r.m[&1]);
    }
    println!("{}", z);

    // A plain map after one of slots, under the same name.
    let m: HashMap<u8, &mut i32> = HashMap::new();
    println!("{}", m.len());
    let mut m = HashMap::new();
    m.insert(1u8, 3);
    *m.get_mut(&1).unwrap() += 1;
    for v in m.values_mut() {
        *v += 1;
    }
    println!("{:?}", m);
}

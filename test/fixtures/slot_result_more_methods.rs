// A `get_mut(..).ok_or(e)` Result kept in a local, given to `ok()`, `err()`, `unwrap_or(..)`,
// `unwrap_or_else(..)`, `unwrap_err()`, `map_or(..)`, `map_or_else(..)`, `copied()` and
// `cloned()`, or passed straight to a function; and a kept `Option<&mut i32>` unwrapped with a
// default.
use std::collections::HashMap;
use std::fmt::Debug;

fn show<T: Debug>(t: T) {
    println!("show {:?}", t);
}

fn add(o: Option<&mut i32>) {
    *o.unwrap_or(&mut 0) += 7;
}

fn bump(r: Result<&mut String, u8>) {
    if let Ok(s) = r {
        s.push('!');
    }
}

fn bump_n(r: Result<&mut i32, String>) -> i32 {
    match r {
        Ok(v) => {
            *v += 100;
            *v
        }
        Err(_) => -1,
    }
}

fn main() {
    let mut m: HashMap<&str, i32> = HashMap::new();
    m.insert("a", 1);
    let mut spare = 0;

    let r = m.get_mut("a").ok_or("missing".to_string());
    if let Some(v) = r.ok() {
        *v += 5;
    }
    let r = m.get_mut("a").ok_or(1);
    let o = r.ok();
    *o.unwrap() += 10;
    let r = m.get_mut("a").ok_or(1);
    r.ok().map(|v| *v += 100);
    let r = m.get_mut("a").ok_or(1);
    println!("{:?}", r.ok());
    let r = m.get_mut("q").ok_or(1);
    println!("{:?}", r.err());
    let r = m.get_mut("q").ok_or(2);
    println!("{:?}", r.unwrap_err());

    let r = m.get_mut("b").ok_or("missing");
    *r.unwrap_or(&mut spare) += 3;
    let r = m.get_mut("a").ok_or("missing");
    *r.unwrap_or(&mut spare) += 3;
    let r = m.get_mut("q").ok_or(3);
    *r.unwrap_or_else(|e| {
        spare += e;
        &mut spare
    }) += 1;
    let r = m.get_mut("a").ok_or(0);
    *r.unwrap_or_else(|_| &mut spare) += 1;
    println!("{:?} {}", m, spare);

    let r = m.get_mut("a").ok_or(1);
    let n = r.map_or(0, |v| {
        *v += 1;
        *v
    });
    let r = m.get_mut("a").ok_or(1);
    let k = r.map_or_else(|e| e, |v| {
        *v *= 3;
        *v
    });
    let r = m.get_mut("zz").ok_or(9);
    let k2 = r.map_or_else(|e| e, |v| *v);
    let r = m.get_mut("a").ok_or(1);
    let c = r.copied();
    let r = m.get_mut("a").ok_or(1);
    let d = r.cloned();
    println!("{} {} {} {:?} {:?} {:?}", n, k, k2, c, d, m);

    // Kept `Option<&mut i32>`s unwrapped with a default.
    let o = m.get_mut("q");
    *o.unwrap_or_else(|| &mut spare) += 1;
    let o = m.get_mut("a");
    *o.unwrap_or(&mut spare) *= 2;

    // Passed straight to a function.
    println!("{}", bump_n(m.get_mut("a").ok_or("x".to_string())));
    println!("{}", bump_n(m.get_mut("zz").ok_or_else(|| "x".to_string())));
    show(m.get_mut("a").ok_or("e"));
    show(m.get_mut("zz").ok_or("e"));
    add(m.get_mut("a"));
    add(m.get_mut("zz"));
    println!("{:?} {}", m, spare);

    let mut s: HashMap<u8, String> = HashMap::new();
    s.insert(1, "hi".to_string());
    bump(s.get_mut(&1).ok_or(0));
    bump(s.get_mut(&2).ok_or_else(|| 0));
    let mut fallback = String::from("fb");
    let r = s.get_mut(&2).ok_or(0);
    r.unwrap_or(&mut fallback).push('?');
    let r = s.get_mut(&1).ok_or(0);
    r.unwrap_or(&mut fallback).push_str("??");
    let mut v = vec![1.5, 2.5];
    let r = v.get_mut(1).ok_or(());
    if let Some(x) = r.ok() {
        *x *= 10.0;
    }
    println!("{:?} {} {:?}", s, fallback, v);

    // `map_or_else` of a plain `Result`.
    let p: Result<i32, String> = "12".parse::<i32>().map_err(|e| e.to_string());
    println!("{}", p.map_or_else(|e| e.len() as i32, |x| x * 2));
    let q: Result<i32, String> = Err("four".to_string());
    println!("{}", q.map_or_else(|e| e.len() as i32, |x| x * 2));
}

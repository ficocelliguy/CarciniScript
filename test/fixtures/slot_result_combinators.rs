// A kept `m.get_mut(k).ok_or(e)` (over numbers, strings or bools) given to `map`, `and_then`,
// `map_err`, `is_ok_and`, `is_err_and`, `inspect` / `inspect_err`: the closure's parameter is
// the entry's slot, so writes reach the map or Vec.
use std::collections::HashMap;

fn main() {
    let mut m: HashMap<&str, i32> = HashMap::new();
    m.insert("a", 1);
    let r = m.get_mut("a").ok_or("missing");
    let _ = r.map(|v| *v += 5);
    println!("{:?}", m);
    let r = m.get_mut("a").ok_or("missing");
    let x = r.and_then(|v| { *v *= 2; Ok::<i32, &str>(*v) });
    println!("{:?} {:?}", x, m);
    let r = m.get_mut("a").ok_or("missing");
    let y = r.map_err(|e| e.len()).map(|v| { *v -= 1; *v });
    println!("{:?} {:?}", y, m);
    let r = m.get_mut("a").ok_or("missing");
    println!("{}", r.is_ok_and(|v| { *v += 100; *v > 50 }));
    let r = m.get_mut("zz").ok_or("missing");
    println!("{:?}", r.map(|v| { *v += 1; *v }));
    let mut s: HashMap<u8, String> = HashMap::new();
    s.insert(1, "x".into());
    let r = s.get_mut(&1).ok_or_else(|| "none".to_string());
    r.map(|v| v.push('y')).unwrap();
    let r = s.get_mut(&1).ok_or(());
    let n = r.map(|v| { v.push('z'); v.len() }).unwrap_or(0);
    println!("{:?} {}", s, n);
    let r = m.get_mut("a").ok_or("missing");
    *r.inspect(|v| println!("saw {}", v)).map_err(|e| e.len()).unwrap() += 1;
    let r = m.get_mut("q").ok_or("missing");
    println!("{}", r.is_err_and(|e| e.starts_with("mi")));
    let mut v = vec![1.5, 2.5];
    let r = v.get_mut(1).ok_or(0u8);
    let _ = r.inspect_err(|e| println!("{}", e)).map(|x| *x *= 4.0);
    let mut flags = vec![false; 2];
    let r = flags.get_mut(0).ok_or("oob");
    if r.map(|f| { *f = !*f; *f }).unwrap_or(false) { println!("flipped"); }
    println!("{:?} {:?} {:?}", m, v, flags);
}

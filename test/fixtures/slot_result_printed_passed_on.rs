use std::collections::HashMap;
fn add(r: Result<&mut i32, &str>) {
    match r { Ok(v) => *v += 5, Err(e) => println!("err {}", e) }
}
fn add_s(r: Result<&mut String, String>) {
    if let Ok(s) = r { s.push_str("!"); }
}
fn main() {
    let mut m: HashMap<&str, i32> = HashMap::new();
    m.insert("a", 1);
    let r = m.get_mut("a").ok_or("missing");
    println!("{:?} {r:?}", r);
    add(r);
    let r = m.get_mut("b").ok_or("missing");
    println!("{:?}", r);
    add(r);

    println!("{:?}", m);
    let mut n: HashMap<i32, String> = HashMap::new();
    n.insert(1, "x".to_string());
    let r = n.get_mut(&1).ok_or_else(|| "no".to_string());
    println!("{:?}", r);
    add_s(r);
    println!("{:?}", n);
}

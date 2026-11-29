// `*<call>.unwrap() += 1` through a slot runs the call (and its arguments) once.
use std::collections::HashMap;
fn k(n: &mut i32) -> &'static str { *n += 1; "a" }
fn main() {
    let mut m: HashMap<&str, i32> = HashMap::new();
    m.insert("a", 1);
    let o = m.get_mut("a");
    *o.inspect(|v| println!("saw {}", v)).unwrap() += 1;
    let mut c = 0;
    *m.get_mut(k(&mut c)).unwrap() += 1;
    println!("{:?} {}", m, c);
}

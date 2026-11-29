// A `get_mut`-style slot (or a local holding one) given to a parameter written as a bare type
// parameter is read into the value: `show(m.get_mut(k))` prints `Some(1)`.
use std::collections::HashMap;
use std::fmt::Debug;
fn show<T: Debug>(t: T) { println!("{:?}", t) }
fn two<T: Debug, U: Debug>(n: u8, t: T, u: U) { println!("{} {:?} {:?}", n, t, u) }
fn count<T>(t: Option<T>) -> usize { if t.is_some() { 1 } else { 0 } }
struct P;
impl P {
    fn show<T: Debug>(&self, t: T) { println!("P {:?}", t) }
}
fn main() {
    let mut m: HashMap<&str, i32> = HashMap::new();
    m.insert("a", 1);
    show(m.get_mut("a"));
    show(m.get_mut("zz"));
    let mut v = vec![1, 2];
    show(v.get_mut(0));
    show(v.iter_mut().next());
    show(v.first_mut());
    show(v.get_mut(1).unwrap());
    two(3, m.get_mut("a"), v.last_mut());
    P.show(m.get_mut("a"));
    let o = m.get_mut("a");
    show(o);
    let r = m.get_mut("a").ok_or("none");
    show(r);
    println!("{}", count(m.get_mut("a")));
    let mut s: HashMap<u8, String> = HashMap::new();
    s.insert(1, "x".to_string());
    show(s.get_mut(&1));
    if let Some(x) = m.get_mut("a") { *x += 5; }
    println!("{:?} {:?}", m, v);
}

// `try_into()` to an array checks the length a closure writes: its return type, or the
// parameter of a local closure it's passed to.
use std::convert::TryInto;
struct K { k: [u8; 2] }
impl K { fn set(&mut self, a: [u8; 2]) { self.k = a; } fn new(a: [u8; 2]) -> K { K { k: a } } }
fn main() {
    let v = vec![1u8, 2, 3];
    let f = |a: [u8; 2]| a[0] + a[1];
    let r: Result<[u8; 2], _> = v[..].try_into();
    println!("{}", r.is_err());
    let c = |s: &[u8]| -> Option<[u8; 2]> { s.try_into().ok() };
    println!("{:?}", c(&v));
    let t: ([u8; 2], u8) = (v[1..].try_into().unwrap(), 1);
    println!("{:?}", t);
    let mut k = K::new(v[..2].try_into().unwrap());
    k.set(v[1..].try_into().unwrap());
    println!("{:?}", k.k);
    let arrs: Vec<[u8; 2]> = v.windows(2).map(|w| w.try_into().unwrap()).collect();
    println!("{:?}", arrs);
    let ok = v.windows(3).all(|w| { let a: Result<[u8; 2], _> = w.try_into(); a.is_err() });
    println!("{}", ok);
    let s = f(v[..2].try_into().unwrap());
    println!("{}", s);
    let s = f(v[..].try_into().unwrap_or([9, 9]));
    println!("{}", s);
}

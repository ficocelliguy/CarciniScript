// `try_into()` from a slice to an array checks the length when its result goes into a local or
// parameter written as a collection of arrays: `v.push(..)`, a set's `insert`, a map's value.
use std::collections::{HashMap, HashSet, VecDeque};

fn add(dst: &mut Vec<[u8; 2]>, src: &[u8]) -> bool {
    match src.try_into() {
        Ok(a) => {
            dst.push(a);
            true
        }
        Err(_) => false,
    }
}

fn main() {
    let v = vec![1u8, 2, 3, 4];
    let mut out: Vec<[u8; 2]> = Vec::new();
    out.push(v[..2].try_into().unwrap());
    let mut bad: Vec<[u8; 2]> = Vec::new();
    if let Ok(a) = v[..3].try_into() {
        bad.push(a);
    }
    println!("{:?} {:?}", out, bad);
    let mut q: VecDeque<[u8; 3]> = VecDeque::new();
    q.push_back(v[1..].try_into().unwrap());
    let mut s: HashSet<[u8; 1]> = HashSet::new();
    s.insert(v[..1].try_into().unwrap());
    let mut m: HashMap<u8, [u8; 4]> = HashMap::new();
    m.insert(0, v[..].try_into().unwrap());
    println!("{:?} {:?} {:?}", q, s, m);
    let mut d = Vec::new();
    println!("{} {} {:?}", add(&mut d, &v[..2]), add(&mut d, &v[..3]), d);
}

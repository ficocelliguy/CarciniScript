// `a.clone_from(&b)` on std collections other than `Vec` / `HashMap` / `String`.
use std::collections::{BTreeMap, BTreeSet, VecDeque};

fn main() {
    let mut a: BTreeMap<u32, String> = BTreeMap::new();
    a.insert(9, "old".into());
    let mut b = BTreeMap::new();
    b.insert(1, "one".to_string());
    a.clone_from(&b);
    b.insert(2, "two".into());
    println!("{a:?} {b:?}");

    let mut s: BTreeSet<u8> = [5, 6].into_iter().collect();
    let t: BTreeSet<u8> = [1, 2].into_iter().collect();
    s.clone_from(&t);
    println!("{s:?}");

    let mut d: VecDeque<i32> = VecDeque::new();
    let mut e = VecDeque::from(vec![3, 4]);
    d.clone_from(&e);
    e.push_back(5);
    println!("{d:?} {e:?}");

    let mut o: Option<Vec<u8>> = None;
    o.clone_from(&Some(vec![1]));
    println!("{o:?}");
}

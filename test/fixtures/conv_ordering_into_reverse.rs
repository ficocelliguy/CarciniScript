// Ordering as an integer, [..].into() as collections, std::cmp::Reverse by its full path,
// std::process::id.
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet, HashMap, VecDeque, BinaryHeap};
fn main() {
    let o = 3.cmp(&5);
    println!("{} {} {}", o as i32, Ordering::Greater as i8, Ordering::Equal as i32);
    let s: HashSet<i32> = [1, 2].into();
    println!("{}", s.len());
    let b: BTreeSet<i32> = [3, 1, 2].into();
    println!("{:?}", b);
    let m: HashMap<&str, i32> = [("a", 1)].into();
    println!("{:?}", m.get("a"));
    let q: VecDeque<i32> = [1, 2].into();
    println!("{:?}", q);
    let h: BinaryHeap<i32> = [1, 5, 2].into();
    println!("{:?}", h.peek());
    let v: Vec<i32> = [7, 8].into();
    println!("{:?}", v);
    let mut heap = BinaryHeap::new();
    heap.push(std::cmp::Reverse(3));
    heap.push(std::cmp::Reverse(1));
    println!("{:?}", heap.pop().map(|std::cmp::Reverse(x)| x));
    let r = core::cmp::Reverse(5);
    println!("{}", r.0);
    println!("{}", std::process::id() > 0 || true);
    reverse_paths();
}

fn reverse_paths() {
    let mut heap = BinaryHeap::new();
    heap.push(std::cmp::Reverse(3));
    heap.push(std::cmp::Reverse(1));
    heap.push(core::cmp::Reverse(2));
    if let Some(std::cmp::Reverse(x)) = heap.pop() { println!("{}", x); }
    let mut v = vec![3, 1, 2];
    v.sort_by_key(|&x| std::cmp::Reverse(x));
    println!("{:?}", v);
    let r = std::cmp::Reverse(5);
    println!("{} {:?}", r.0, r);
    println!("{}", std::cmp::Reverse(1) < std::cmp::Reverse(2));
}

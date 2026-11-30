// `VecDeque::insert` at the front, in the middle and at the end (past the end panics: run.mjs
// "panics: `VecDeque::insert` past the end", since std reports its own source line).
use std::collections::VecDeque;
fn main() {
    let mut d: VecDeque<i32> = VecDeque::new();
    d.push_back(1);
    d.insert(1, 2);
    d.insert(0, 0);
    println!("{:?}", d);
    let mut v = vec![1];
    v.insert(1, 5);
    println!("{:?}", v);
}

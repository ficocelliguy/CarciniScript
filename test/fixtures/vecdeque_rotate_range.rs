// VecDeque rotate_left / rotate_right, range and range_mut.
use std::collections::VecDeque;
#[derive(Debug)]
struct C { n: i32 }
fn main() {
    let mut d: VecDeque<i32> = (0..6).collect();
    d.rotate_left(2);
    println!("{:?}", d);
    d.rotate_right(3);
    println!("{:?}", d);
    d.push_front(99);
    d.rotate_left(1);
    println!("{:?}", d);
    let r: Vec<&i32> = d.range(1..4).collect();
    println!("{:?}", r);
    println!("{}", d.range(..=2).sum::<i32>());
    let mut cs: VecDeque<C> = (0..4).map(|n| C { n }).collect();
    for c in cs.range_mut(1..3) { c.n *= 10; }
    println!("{:?}", cs);
}

// `slice::IterMut::into_slice()`: a view of the items not yet taken, so writes reach the Vec
// (numbers, strings and structs; after `next` and `next_back`).
#[derive(Debug)]
struct P(u8);
fn main() {
    let mut v = vec![1, 2, 3, 4, 5];
    let mut it = v.iter_mut();
    *it.next().unwrap() += 10;
    *it.next_back().unwrap() += 1;
    let rest = it.into_slice();
    rest[0] += 100;
    println!("{:?} {}", rest, rest.len());
    println!("{:?}", v);
    let mut w = vec![String::from("a"), String::from("b")];
    let mut it = w.iter_mut();
    it.next();
    let r = it.into_slice();
    r[0].push('!');
    println!("{:?}", w);
    let mut ps = vec![P(1), P(2), P(3)];
    let mut it = ps.iter_mut();
    it.next();
    let r = it.into_slice();
    r[0].0 += 5;
    println!("{:?}", ps);
}

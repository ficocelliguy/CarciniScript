// get_disjoint_mut and VecDeque::range_mut over numbers, strings and bools: the references
// write through to the collection.
use std::collections::VecDeque;

fn bump(x: &mut i32) {
    *x += 1000;
}

fn main() {
    let mut v = vec![1, 2, 3, 4, 5];
    if let Ok([a, b]) = v.get_disjoint_mut([0, 3]) {
        *a += *b;
        std::mem::swap(a, b);
        bump(b);
    }
    println!("{:?}", v);
    let [x, _, z] = v.get_disjoint_mut([4, 0, 2]).unwrap();
    *x = 50;
    *z *= -1;
    println!("{:?}", v);
    match v.get_disjoint_mut([1, 1]) {
        Ok([p, q]) => println!("both {} {}", p, q),
        Err(e) => println!("err {:?}", e),
    }
    match v.get_disjoint_mut([2, 1]) {
        Ok([p, q]) => {
            let t = *p;
            *p = *q;
            *q = t;
        }
        Err(e) => println!("err {:?}", e),
    }
    println!("{:?}", v);
    let mut names = vec![String::from("a"), String::from("b"), String::from("c")];
    if let Ok([s, t]) = names.get_disjoint_mut([2, 0]) {
        s.push_str("!");
        *t = format!("{}{}", t, s);
    }
    println!("{:?}", names);
    let mut flags = [false; 4];
    let [f0, .., f3] = flags.get_disjoint_mut([1, 3]).expect("in bounds");
    *f0 = true;
    *f3 = !*f3;
    println!("{:?}", flags);
    let mut sl = vec![10u8, 20, 30, 40];
    let part = &mut sl[1..];
    if let Ok([a, b]) = part.get_disjoint_mut([0, 2]) {
        *a += 1;
        *b += 2;
    }
    println!("{:?}", sl);

    let mut d: VecDeque<i32> = (0..6).collect();
    d.rotate_left(2);
    d.push_front(-1);
    for x in d.range_mut(1..4) {
        *x *= 10;
    }
    println!("{:?}", d);
    d.range_mut(..2).for_each(|x| *x += 1);
    println!("{:?}", d);
    let mut it = d.range_mut(5..);
    if let Some(x) = it.next() {
        *x = 99;
    }
    println!("{:?}", d);
    let total: i32 = d.range_mut(..=2).map(|x| { *x -= 1; *x }).sum();
    println!("{} {:?}", total, d);
    let mut ws: VecDeque<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
    for w in ws.range_mut(1..) {
        w.push('+');
    }
    println!("{:?}", ws);
}

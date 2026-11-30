use std::ops::{Range, RangeFrom};
#[derive(Debug, Default)]
struct T { r: Range<usize>, name: String }
fn main() {
    let mut t = T { r: 2..5, name: "x".into() };
    let r = std::mem::take(&mut t.r);
    println!("{:?} {:?} {}", r, t.r, r.len());
    let d: Range<u32> = Default::default();
    println!("{:?} {}", d, d.is_empty());
    let t2 = T::default();
    println!("{:?} {}", t2, t.name);
    let f = RangeFrom { start: 3 };
    let to = std::ops::RangeTo { end: 4 };
    let lit = Range { start: 1u8, end: 4 };
    println!("{:?} {:?} {:?} {:?}", f, to, lit, lit.clone().collect::<Vec<_>>());
    let start = 1; let end = 4;
    let s: i32 = Range { start, end }.sum();
    println!("{}", s);
}

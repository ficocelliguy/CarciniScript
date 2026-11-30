#[macro_use]
extern crate static_assertions;
use std::fmt::Debug;
use static_assertions::{assert_impl_all, const_assert_eq};

#[derive(Clone, Debug)]
struct P { x: i32, y: i32 }
enum E { A { n: u8 }, B }
trait Shape { fn area(&self) -> f64; }
const N: usize = 4;

const_assert!(N > 2);
const_assert_eq!(N, 2 + 2);
const_assert_ne!(N, 5);
assert_eq_size!(u32, [u8; 4], i32);
assert_eq_align!(u64, i64);
assert_impl_all!(P: Clone, Debug);
assert_impl_all!(String: Clone, Debug, Send);
assert_not_impl_any!(P: Copy);
assert_type_eq_all!(u32, u32);
assert_fields!(P: x, y);
assert_fields!(E::A: n);
assert_obj_safe!(Shape);
static_assertions::const_assert!(N < 10);

fn main() {
    const_assert!(N == 4);
    let p = P { x: 1, y: 2 };
    let _ = E::B;
    let _ = E::A { n: 1 };
    println!("{:?} {}", p.clone(), p.x + p.y);
}

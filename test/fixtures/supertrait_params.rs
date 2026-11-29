// Methods on a type parameter through its bound's supertraits (and theirs), and the `Item` an
// `Iterator` supertrait names (`trait Ext: Iterator<Item = u32>`, then `I: Ext`).
use std::fmt::{Debug, Display};
trait Shape { fn area(&self) -> f64; fn name(&self) -> String { "shape".into() } }
trait Solid: Shape { fn volume(&self, h: f64) -> f64 { self.area() * h } }
trait Named: Solid + Debug {}
struct Sq(f64);
impl Shape for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
impl Solid for Sq {}
#[derive(Debug)] struct C(f64);
impl Shape for C { fn area(&self) -> f64 { 3.0 * self.0 * self.0 } fn name(&self) -> String { "c".into() } }
impl Solid for C {}
impl Named for C {}
fn a<T: Solid>(t: &T) -> (f64, f64, String) { (t.area(), t.volume(2.0), t.name()) }
fn b<T: Named>(t: &T) -> String { format!("{:?} {} {}", t, t.area(), t.volume(1.0)) }
fn c<T>(t: T) -> f64 where T: Solid { t.area() + T::volume(&t, 1.0) + Shape::area(&t) }
trait Num: Copy + PartialOrd + Display + std::ops::Add<Output = Self> {}
impl Num for i32 {}
fn d<N: Num>(a: N, b: N) -> String { let m = if a > b { a } else { b }; format!("{} {}", m, a + b) }
trait Ext: Iterator<Item = u32> + Sized {
    fn total(self) -> u32 { self.sum() }
    fn first_or_zero(mut self) -> u32 { let x: Self::Item = self.next().unwrap_or(0); x }
}
trait Ext2: Ext {}
impl<I: Ext> Ext2 for I {}
fn g<I: Ext2>(i: I) -> u32 { i.map(|x| x * 2).max().unwrap_or(0) }
impl<I: Iterator<Item = u32>> Ext for I {}
fn e<I: Ext>(i: I) -> u32 { i.total() }
fn f<I: Ext + Clone>(i: I) -> usize { i.clone().count() + i.map(|x| x as usize).sum::<usize>() }
fn main() {
    println!("{:?}", a(&Sq(2.0)));
    println!("{}", b(&C(1.0)));
    println!("{}", c(Sq(1.0)));
    println!("{}", d(3, 4));
    println!("{}", e(vec![1u32, 2].into_iter()));
    println!("{}", f(vec![1u32, 2].into_iter()));
    println!("{} {}", g(vec![4u32, 9, 2].into_iter()), vec![7u32].into_iter().first_or_zero());
}

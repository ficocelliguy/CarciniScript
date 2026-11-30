// `Default::default()` of an array type the code around it writes: a return type (tail or
// `return`), a `let`, a tuple, a struct field, and an impl's `type W = [u8; 3]` as `Self::W`.
#[derive(Debug, Default)]
struct S { a: [u8; 2], b: [i32; 3] }
struct N { a: [u8; 2], s: String }
trait T { type W: std::fmt::Debug; fn mk() -> Self::W; }
struct Z;
impl T for Z { type W = [u8; 3]; fn mk() -> Self::W { Default::default() } }
const K: usize = 2;
fn w() -> [u8; 3] { Default::default() }
fn g() -> [[u16; 2]; K] { if true { return Default::default(); } Default::default() }
fn main() {
    println!("{:?}", w());
    let x: [f64; 2] = Default::default();
    println!("{:?}", x);
    let sd = S::default();
    println!("{:?} {}", sd, sd.a.len() + sd.b.len());
    println!("{:?}", Z::mk());
    let y: [bool; 2] = Default::default();
    println!("{:?}", y);
    let z: ([u8; 2], String) = Default::default();
    println!("{:?}", z);
    let n = N { a: Default::default(), s: String::new() };
    println!("{:?} {}", n.a, n.s);
    println!("{:?}", g());
}

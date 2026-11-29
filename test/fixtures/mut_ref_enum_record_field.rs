#[derive(Debug)]
enum E<'a> { B { n: &'a mut i32 } }
fn main() {
    let mut x = 1;
    let mut e = E::B { n: &mut x };
    if let E::B { n } = &mut e { **n += 5; }
    println!("{:?}", e);
    println!("{}", x);
    more();
}
struct W<'a> { n: &'a mut i32, k: u8 }
fn more() {
    let mut x = 1;
    let w = W { n: &mut x, k: 3 };
    let W { n, k } = w;
    *n += k as i32;
    println!("{}", x);
}

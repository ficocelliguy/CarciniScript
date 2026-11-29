// Std `From` conversions: `char: From<u8>`, `<f32 as From<u8>>::from`, `.into()` to a type
// parameter with a `From<u8>` bound, `u32::from(char)`, `String::from(char)`.
fn a(b: u8) -> char { char::from(b) }
fn b(b: u8) -> char { b.into() }
fn c(x: u8) -> f64 { f64::from(x) }
fn d(x: u8) -> f32 { <f32 as From<u8>>::from(x) }
fn e<O: From<u8>>(x: u8) -> O { O::from(x) }
fn f<O: From<u8>>(x: u8) -> O { x.into() }
fn g(x: char) -> u32 { u32::from(x) }
fn h(x: bool) -> u8 { u8::from(x) }
fn i(x: u16) -> i32 { From::from(x) }
fn j(x: char) -> String { String::from(x) }
fn k(x: u32) -> Result<char, std::char::CharTryFromError> { char::try_from(x) }
fn l(x: char) -> u64 { x.into() }
fn m(x: &str) -> Box<str> { Box::from(x) }
fn n(v: Vec<u8>) -> Box<[u8]> { v.into() }
fn o(x: u8) -> u128 { x.into() }
fn main() {
    println!("{} {} {} {} {}", a(65), b(66), c(3), d(4), e::<u32>(5));
    let z: u64 = f(6);
    println!("{} {} {} {} {} {:?} {} {} {:?} {}", z, g('a'), h(true), i(7), j('x'), k(0x41), l('b'), m("hi"), n(vec![1]), o(9));
    let ch: char = e(97);
    println!("{ch}");
}

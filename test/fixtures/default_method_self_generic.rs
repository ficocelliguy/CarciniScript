// A trait's default method naming `Self` inside another type (`-> W<Self, R>`), inherited by
// `Vec<u8>` and by a generic struct: `Self` keeps the items' / type arguments' types.
struct W<A, B> { a: A, b: B }
trait T {
    fn pair<R>(self, r: R) -> W<Self, R> where Self: Sized { W { a: self, b: r } }
}
#[derive(Debug)]
struct G<X> { x: X }
impl<X> T for G<X> {}
impl T for Vec<u8> {}
fn main() {
    let w = G { x: vec![1u8] }.pair(2u8);
    println!("{:?} {:?}", w.a.x, w.b);
    let w = G { x: 'c' }.pair(vec![2u8]);
    println!("{:?} {:?}", w.a, w.b);
    let w = vec![1u8].pair(vec![2u8]);
    let (a, b) = (w.a, w.b);
    println!("{:?} {:?}", a, b);
}

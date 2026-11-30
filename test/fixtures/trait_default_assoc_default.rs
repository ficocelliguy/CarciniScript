// A trait's default method making its `Self::W` with `Default::default()` / `Self::W::default()`:
// the implementing type's `type W`.
trait T { type W: Default + std::fmt::Debug; fn mk() -> Self::W { Default::default() } fn mk2(&self) -> Self::W { Self::W::default() } }
struct A; struct B; struct C;
impl T for A { type W = u32; }
impl T for B { type W = String; }
impl T for C { type W = [u8; 3]; }
fn main() {
    println!("{:?} {:?} {:?}", A::mk(), B::mk(), C::mk());
    println!("{:?} {:?} {:?}", A.mk2(), B.mk2(), C.mk2());
}

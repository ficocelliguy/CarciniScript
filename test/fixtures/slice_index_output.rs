// `I::Output` of an `I: SliceIndex<[T]>` at a call: `T` for an index, `[T]` for a range (on a
// method and on a free function), so `{:?}` and methods see the right type.
use std::slice::SliceIndex;
struct W { v: Vec<i32> }
impl W {
    fn pick<I: SliceIndex<[i32]>>(&self, i: I) -> &I::Output { &self.v[i] }
    fn via<I: SliceIndex<[i32]>>(&self, i: I) -> &I::Output { self.pick(i) }
}
fn pickf<T, I: SliceIndex<[T]>>(v: &[T], i: I) -> &I::Output { &v[i] }
fn main() {
    let w = W { v: vec![10, 20, 30] };
    println!("{:?} {:?}", w.pick(1..3), w.pick(0));
    println!("{:?} {:?}", pickf(&w.v, ..2), pickf(&w.v, 2));
    let x = w.pick(1);
    println!("{}", x + 1);
    println!("{}", pickf(&w.v, 1..).len());
    let r = 0..2;
    println!("{:?}", pickf(&w.v, r).iter().sum::<i32>());
    let names = vec!["a".to_string(), "b".to_string()];
    println!("{:?} {:?}", pickf(&names, 1), pickf(&names, ..=0));
    println!("{:?} {:?}", w.via(..), w.via(2));
}

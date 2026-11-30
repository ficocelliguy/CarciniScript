use std::iter::{Cloned, Copied, Map};
use std::slice::Iter;
struct A { v: Vec<usize> }
impl A {
    fn cl(&self) -> Cloned<Iter<'_, usize>> { self.v.iter().cloned() }
    fn cp(&self) -> Copied<Iter<'_, usize>> { self.v.iter().copied() }
    fn mp(&self) -> Map<Iter<'_, usize>, fn(&usize) -> usize> { fn d(x: &usize) -> usize { x * 2 } self.v.iter().map(d as fn(&usize) -> usize) }
}
struct W<'a> { it: Cloned<Iter<'a, u8>> }
impl<'a> Iterator for W<'a> { type Item = u8; fn next(&mut self) -> Option<u8> { self.it.next() } }
fn main() { let a = A { v: vec![1, 2] }; println!("{:?} {:?} {:?}", a.cl().collect::<Vec<_>>(), a.cp().sum::<usize>(), a.mp().collect::<Vec<_>>());
  let b = [7u8, 8]; let w = W { it: b.iter().cloned() }; println!("{:?}", w.collect::<Vec<_>>()); }

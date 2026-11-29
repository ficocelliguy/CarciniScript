// A closure given to `self.x.map(..)` that assigns `self.x`: the receiver is copied before the
// closure borrows the field, as rustc evaluates it.
use std::ptr::NonNull;
struct S { x: Option<u32>, p: Option<NonNull<u32>>, q: Option<*mut u32> }
impl S {
    fn a(&mut self) -> Option<u32> { self.x.map(|v| { self.x = None; v }) }
    fn b(&mut self) -> Option<u32> { self.p.map(|n| { self.p = None; unsafe { *n.as_ptr() } }) }
    fn c(&mut self) -> Option<u32> { self.q.map(|n| { self.q = None; unsafe { *n } }) }
}
fn main() {
    let mut v = 7u32;
    let mut w = 9u32;
    let mut s = S { x: Some(3), p: NonNull::new(&mut v), q: Some(&mut w as *mut u32) };
    println!("{:?} {:?}", s.a(), s.x);
    println!("{:?} {:?}", s.b(), s.p.is_none());
    println!("{:?} {:?}", s.c(), s.q.is_none());
}

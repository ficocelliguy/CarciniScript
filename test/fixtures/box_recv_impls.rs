// A method call on a `Box<T>` / `Rc<T>` receiver reaches `impl<T: Tr> Tr for Box<T>` (the box is
// erased, so the call goes through the box's class).
use std::rc::Rc;
trait Size { fn size(&self, scale: u32) -> u32; }
struct P { w: u32 }
impl Size for P { fn size(&self, scale: u32) -> u32 { self.w * scale } }
impl Size for String { fn size(&self, scale: u32) -> u32 { self.len() as u32 * scale } }
impl<T: Size> Size for Box<T> { fn size(&self, scale: u32) -> u32 { 1000 + (**self).size(scale) } }
impl<T: Size> Size for Rc<T> { fn size(&self, scale: u32) -> u32 { 500 + (**self).size(scale) } }
trait Name { fn name(&self) -> String; }
impl Name for u8 { fn name(&self) -> String { "u8".to_string() } }
impl<T: Name> Name for Box<T> { fn name(&self) -> String { format!("box({})", (**self).name()) } }
fn main() {
    println!("{} {}", Box::new(1u8).name(), 3u8.name());
    let nb: Box<u8> = Box::new(2);
    println!("{}", nb.name());
    println!("{}", Box::new(Box::new(4u8)).name());
    let b = Box::new(P { w: 3 });
    println!("{}", b.size(2));
    println!("{}", (&b).size(2));
    println!("{}", (*b).size(2));
    println!("{}", Box::new(String::from("ab")).size(10));
    let r = Rc::new(P { w: 4 });
    println!("{}", r.size(1));
    let r2: Rc<P> = Rc::clone(&r);
    println!("{}", r2.size(1));
    println!("{}", Rc::new(Box::new(P { w: 1 })).size(1));
    println!("{}", b.w);
}

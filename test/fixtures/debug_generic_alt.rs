// `{:#?}` of a hand-written generic `Debug`: its type parameter's floats keep `.0`.
use std::fmt;
struct W<T>(T);
impl<T: fmt::Debug> fmt::Debug for W<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("W").field("x", &self.0).finish()
    }
}
struct V(f64);
impl fmt::Debug for V {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("V").field("x", &self.0).finish()
    }
}
fn main() {
    println!("{:?}", W(2.0));
    println!("{:#?}", W(2.0));
    println!("{:#?}", V(2.0));
    println!("{:#?}", W(W(2.5f32)));
}

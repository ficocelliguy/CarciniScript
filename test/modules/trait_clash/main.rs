// A `mod` file's trait named like one of the loading file's (`Show` in both): each file
// keeps its own, the module's implemented here (with its default methods) for a struct and
// for a built-in type, and called through its generic functions and a `dyn`.
mod shapes;

trait Show {
    fn show(&self) -> String;
    fn twice(&self) -> String { format!("{0}{0}", self.show()) }
}
impl Show for u8 {
    fn show(&self) -> String { format!("u8 {}", self) }
}
struct Mine;
impl shapes::Show for Mine {
    fn show(&self) -> String { "mine".to_string() }
}
impl shapes::Show for u16 {
    fn show(&self) -> String { format!("u16 {}", self) }
}
fn main() {
    println!("{} {}", 3u8.show(), 4u8.twice());
    println!("{}", shapes::describe(&shapes::Sq(2)));
    println!("{} {}", shapes::describe(&Mine), shapes::loud(&Mine));
    let b: Box<dyn shapes::Show> = Box::new(shapes::Sq(5));
    println!("{}", b.shout());
    println!("{} {}", shapes::loud(&7u16), shapes::describe(&8u16));
}

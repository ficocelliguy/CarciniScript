// `fmt::write(w, args)` in a file that names nothing from `std::io`.
use std::fmt;

pub fn greet(s: &mut String, n: i32) -> fmt::Result {
    fmt::write(s, format_args!("hello {}", n))
}

fn main() {
    let mut s = String::new();
    greet(&mut s, 1).unwrap();
    s.push(' ');
    greet(&mut s, 2).unwrap();
    println!("{s}");
}

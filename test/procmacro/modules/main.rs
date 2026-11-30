use mac::{Getters, shout};

#[derive(Getters)]
struct Point {
    x: i32,
    y: i32,
    label: String,
}

fn main() {
    let p = Point { x: 3, y: 4, label: "origin".to_string() };
    println!("{} {} {}", p.get_x(), p.get_y(), p.get_label());
    println!("{:?}", Point::getter_names());
    println!("{}", shout!(hello there));
}

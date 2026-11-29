mod shapes {
    pub struct Circle {
        radius: f64,
    }
    pub fn unit() -> Circle {
        Circle { radius: 1.0 }
    }
}

fn main() {
    let c = shapes::unit();
    println!("{}", c.radius);
}

// A `mod` file's inline module brought in by a `use` and named by its last segment (or an `as`
// name): `use geo::shapes;` then `shapes::Circle { .. }` / `shapes::unit()`, `use geo::a::b;`
// then `b::X`, `use geo::a as aa;` then `aa::b::X`, and inside a function body.
mod geo;

use geo::a as aa;
use geo::a::b;
use geo::shapes;

fn inner() -> i32 {
    use geo::shapes as s;
    s::unit().r + s::Circle { r: 4 }.r
}

fn main() {
    let c = shapes::Circle { r: 5 };
    let u: shapes::Circle = shapes::unit();
    println!("{} {} {}", c.r, u.r, inner());
    println!("{:?} {:?}", b::X(1), aa::b::X(2));
}

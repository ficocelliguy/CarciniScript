// Renamed imports inside a block are the block's alone, as in rustc: `use geo::Point as P;` in a
// function body while the file has its own `P`, a constant, a function, an enum with its
// variants, an inline module's type, a module, a list (`use geo::{Point as Q, Kind as K};`) and
// a std type (`use std::collections::HashMap as P;`) in another block.
mod geo;

struct P(i32);
const O: i32 = 3;

fn point() -> i32 {
    use geo::Point as P;
    let p = P { x: 1 };
    let q: P = p;
    q.x
}

fn origin() -> i32 {
    use geo::ORIGIN as O;
    O + 1
}

fn kinds() -> String {
    use geo::{Kind as K, Point as Q};
    let q = Q { x: 2 };
    let k = if q.x > 1 { K::Big } else { K::Small };
    match k {
        K::Big => format!("{:?} big", k),
        K::Small => "small".to_string(),
    }
}

fn circle() -> i32 {
    use geo::shapes::Circle as C;
    use geo::area as ar;
    let c = C { r: 2 };
    ar(c.r)
}

fn module() -> i32 {
    use geo::shapes as sh;
    sh::Circle { r: 5 }.r
}

fn map() -> usize {
    use std::collections::HashMap as P;
    let mut m: P<i32, i32> = P::new();
    m.insert(1, 2);
    m.len()
}

fn main() {
    println!("{} {} {} {} {} {}", point(), origin(), kinds(), circle(), module(), map());
    let p = P(9);
    println!("{} {}", p.0, O);
}

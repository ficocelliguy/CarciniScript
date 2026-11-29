// A generic struct's field (`g: T`) holding a `&mut` to a number, given whole by shared
// reference (`show(&g)`, `let r = &g;`, a `&self` method, also inside `println!`): those see a
// copy with the values read, and writes through `g.g` still reach the place, with no `mut` on
// the binding. (`{:?}` of a generic field that holds a tuple prints a tuple.)
use std::fmt::Debug;

#[derive(Debug)]
struct G<T> {
    g: T,
}

impl<T: Debug> G<T> {
    fn show(&self) -> String {
        format!("<{:?}>", self.g)
    }
}

fn show<T: Debug>(g: &T) {
    println!("show {:?}", g);
}

fn main() {
    let mut y = 1;
    let mut w = 7;
    {
        let g = G { g: (1u8, &mut y) };
        *g.g.1 += 10;
        show(&g);
        println!("{}", g.show());
        *g.g.1 += 5;
        let r = &g;
        println!("{:?} {}", r, g.g.1);
        let gw = G { g: &mut w };
        *gw.g += 4;
        show(&gw);
        println!("{}", gw.show());
    }
    println!("{} {}", y, w);
    println!("{}", G { g: (1u8, "a") }.show());
}

// A generic struct whose field holds a `(u8, &mut i32)`, written through and then given whole to
// code generic over it: moved, `&mut`-borrowed, a method of `impl<T>`, dropped.
use std::fmt::Debug;

#[derive(Debug)]
struct G<T> {
    g: T,
}

fn consume<T>(g: G<T>) -> usize {
    let _ = g;
    1
}

fn bump<T: Debug>(g: &mut G<T>) -> String {
    format!("{:?}", g.g)
}

fn inner<T>(g: G<T>) -> T {
    g.g
}

impl<T: Debug> G<T> {
    fn show(self) -> String {
        format!("{:?}", self.g)
    }
    fn show_mut(&mut self) -> String {
        format!("{:?}", self)
    }
}

fn main() {
    let mut y = 1;
    {
        let g = G { g: (1u8, &mut y) };
        *g.g.1 += 10;
        println!("{}", consume(g));
    }
    println!("{}", y);

    let mut z = 1;
    {
        let mut g = G { g: (2u8, &mut z) };
        *g.g.1 += 10;
        println!("{}", bump(&mut g));
        *g.g.1 += 100;
        println!("{}", g.show_mut());
        *g.g.1 += 1000;
        println!("{}", g.show());
    }
    println!("{}", z);

    let mut w = 1;
    {
        let g = G { g: (3u8, &mut w) };
        *g.g.1 += 10;
        println!("{:?}", inner(g));
    }
    {
        let g = G { g: (4u8, &mut w) };
        *g.g.1 += 5;
        drop(g);
    }
    println!("{}", w);
}

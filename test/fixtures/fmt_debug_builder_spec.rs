// A width, precision or sign on `{:?}` of your `impl Debug` reaches the builders' fields, as
// Rust's builders format each value with the caller's options.
use std::fmt;

struct W(f64);
impl fmt::Debug for W {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("W").field("x", &self.0).finish()
    }
}

struct T(i32, &'static str, char);
impl fmt::Debug for T {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_tuple("T").field(&self.0).field(&self.1).field(&self.2).finish()
    }
}

struct L(Vec<u8>);
impl fmt::Debug for L {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_list().entries(self.0.iter()).finish()
    }
}

struct Outer(W, i64);
impl fmt::Debug for Outer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Outer").field("w", &self.0).field("n", &self.1).finish()
    }
}

struct M<T> {
    o: Option<f64>,
    b: bool,
    g: T,
    v: Vec<i32>,
}
impl<T: fmt::Debug> fmt::Debug for M<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("M")
            .field("o", &self.o)
            .field("b", &self.b)
            .field("g", &self.g)
            .field("v", &self.v)
            .finish()
    }
}

fn main() {
    println!("[{:>12?}]", W(1.0));
    println!("[{:<6?}]", T(3, "ab", 'c'));
    println!("[{:.2?}]", W(1.0));
    println!("[{:08.3?}]", W(-2.5));
    println!("[{:+?}]", T(4, "x", 'y'));
    println!("[{:^5?}]", L(vec![1, 22]));
    println!("[{:4?}]", Outer(W(0.5), 7));
    println!("[{:?}]", Outer(W(0.5), 7));
    println!("{:#?}", W(1.0));
    let w = 9;
    println!("[{:>w$?}]", W(2.0));
    println!("[{:.2?}]", M { o: Some(1.0), b: true, g: 2.5f64, v: vec![1] });
    println!("[{:>7?}]", M { o: None, b: false, g: 3u8, v: vec![] });
    println!("[{:.1?}]", M { o: Some(0.25), b: true, g: "s", v: vec![2, 3] });
}

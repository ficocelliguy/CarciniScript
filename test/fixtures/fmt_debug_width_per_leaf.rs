// A width (and `+`, `0`) on `{:?}` of a Vec, tuple, Option, map or derived struct pads each
// number, bool and `()` inside, as Rust's Formatter does; strings, chars and names don't pad.
use std::fmt;
#[derive(Debug)]
#[allow(dead_code)]
enum E { A, B(i32), C { s: String, c: char } }
#[derive(Debug)]
#[allow(dead_code)]
struct U(());
struct Wr(Vec<i32>, Option<f64>, String);
impl fmt::Debug for Wr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Wr").field("v", &self.0).field("o", &self.1).field("s", &self.2).finish()
    }
}
#[derive(Debug)]
#[allow(dead_code)]
struct P { x: i32, name: String }
fn main() {
    println!("{:>8?}", P { x: 1, name: "ab".into() });
    println!("{:5?}", Wr(vec![1, 2], Some(1.5), "q".into()));
    println!("[{:>6?}]", "hi");
    println!("[{:>6?}]", 'c');
    println!("[{:>6?}]", true);
    println!("[{:>6?}]", ());
    println!("[{:>6?}]", vec![true, false]);
    println!("[{:>4?}]", Some(()));
    println!("[{:>4?}]", E::A);
    println!("[{:>4?}]", vec![E::A, E::B(3)]);
    println!("[{:>4?}]", E::C { s: "x".into(), c: 'y' });
    println!("[{:+?}]", vec![1, -2]);
    println!("[{:+5?}]", vec![1.0, -2.5]);
    println!("[{:05?}]", vec![-1, 2]);
    println!("[{:^7?}]", (1u8, "a"));
    println!("[{:4?}]", U(()));
    println!("[{:>3?}]", std::collections::HashMap::from([(1, 2)]));
    println!("[{:6.2?}]", vec![1.0f64, 2.555]);
    println!("[{:>4?}]", 1..3);
    println!("[{:#4?}]", vec![1, 2]);
    println!("[{:>6?}]", vec![f64::NAN, f64::INFINITY, -f64::INFINITY, 1e20]);
    println!("[{:*>4?}]", vec![Some(1), None]);
}

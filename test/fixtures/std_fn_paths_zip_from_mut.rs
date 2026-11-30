#[derive(Debug)] struct P { x: i32 }
fn bump(s: &mut [P]) { for p in s { p.x += 1; } }
fn main() {
    let mut p = P { x: 1 }; bump(std::slice::from_mut(&mut p)); bump(core::slice::from_mut(&mut p)); println!("{:?}", p);
    for (a, b) in std::iter::zip([1, 2], ["x", "y"]) { println!("{} {}", a, b); }
    let v = vec![3, 4]; let z: Vec<(i32, char)> = std::iter::zip(v.iter().copied(), "ab".chars()).collect(); println!("{:?}", z);
    use std::iter::zip; for (a, b) in zip(&v, &v) { println!("{}", a + b); }
}

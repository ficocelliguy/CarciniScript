// A function's const parameter inferred from where its result goes, through its written return
// type: a `let` annotation, `Option<[T; M]>`, nested arrays, another function's parameter (also
// inside `println!`), a struct field, a const parameter of the caller, an array pattern, and an
// array local it's assigned to.
fn zeros<const M: usize>() -> [u8; M] {
    [0; M]
}
fn idx<const M: usize>() -> [usize; M] {
    std::array::from_fn(|i| i + 100)
}
fn maybe<const M: usize>(ok: bool) -> Option<[i32; M]> {
    if ok { Some([7; M]) } else { None }
}
fn grid<const R: usize, const C: usize>() -> [[u8; C]; R] {
    [[1; C]; R]
}
fn sum(a: [u8; 4]) -> u32 {
    a.iter().map(|&x| x as u32).sum()
}
fn wrap<const K: usize>() -> [u8; K] {
    zeros()
}
struct S {
    v: [usize; 2],
}
fn main() {
    let z: [u8; 3] = zeros();
    println!("{:?}", z);
    let i: [usize; 4] = idx();
    println!("{:?}", i);
    let m: Option<[i32; 2]> = maybe(true);
    println!("{:?} {:?}", m, maybe::<3>(false));
    let g: [[u8; 2]; 3] = grid();
    println!("{:?}", g);
    let t = sum(zeros());
    println!("{} {}", t, sum(zeros()));
    let s = S { v: idx() };
    println!("{:?}", s.v);
    let w: [u8; 5] = wrap();
    println!("{:?}", w);
    let [a, b] = idx();
    println!("{} {}", a, b);
    let mut q = [9u8; 2];
    println!("{:?}", q);
    q = zeros();
    println!("{:?}", q);
}

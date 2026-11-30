// `mem::swap` / `replace` / `take` through `&mut` bindings and parameters of numbers, strings and
// `Option`s (cells), and of structs and collections.
fn sw(a: &mut i32, b: &mut i32) { std::mem::swap(a, b); }
fn main() {
    let mut x = 1; let mut y = 2;
    { let a = &mut x; let b = &mut y; std::mem::swap(a, b); }
    println!("{} {}", x, y);
    sw(&mut x, &mut y);
    println!("{} {}", x, y);
    let mut v = vec![1, 2];
    { let (p, q) = v.split_at_mut(1); std::mem::swap(&mut p[0], &mut q[0]); }
    println!("{:?}", v);
    let mut s = String::from("a"); let mut t = String::from("b");
    { let a = &mut s; let b = &mut t; std::mem::swap(a, b); }
    println!("{} {}", s, t);
    { let r = &mut x; let old = std::mem::replace(r, 50); println!("{}", old); }
    println!("{}", x);
    two_slots();
    main2();
}
fn two(v: &mut [i32]) -> (&mut i32, &mut i32) { let (a, b) = v.split_at_mut(1); (&mut a[0], &mut b[0]) }
fn two_slots() {
    let mut v = vec![1, 2, 3];
    { let (p, q) = two(&mut v); *p += 10; std::mem::swap(p, q); }
    println!("{:?}", v);
    let mut x = 1; let mut y = 2;
    { let (a, b) = (&mut x, &mut y); std::mem::swap(a, b); }
    println!("{} {}", x, y);
}
#[derive(Debug, Default)]
struct S { name: String, v: Vec<i32>, o: Option<u8> }
fn grab(s: &mut String) -> String { std::mem::take(s) }
fn grab_o(o: &mut Option<u8>) -> Option<u8> { std::mem::take(o) }
fn put(o: &mut Option<u8>, n: u8) -> Option<u8> { std::mem::replace(o, Some(n)) }
fn grab_v(v: &mut Vec<i32>) -> Vec<i32> { std::mem::take(v) }
fn swap_s(a: &mut S, b: &mut S) { std::mem::swap(a, b); }
fn main2() {
    let mut s = S { name: "n".into(), v: vec![1], o: Some(4) };
    let n = grab(&mut s.name);
    let o = grab_o(&mut s.o);
    let p = put(&mut s.o, 9);
    let v = grab_v(&mut s.v);
    println!("{} {:?} {:?} {:?} {:?}", n, o, p, v, s);
    let mut t = S::default();
    swap_s(&mut s, &mut t);
    println!("{:?} {:?}", s, t);
    let mut x = String::from("q");
    let r = &mut x;
    let old = std::mem::take(r);
    println!("{:?} {:?}", old, x);
}

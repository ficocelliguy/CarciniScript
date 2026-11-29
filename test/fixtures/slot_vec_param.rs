// A parameter written as a Vec (or slice) of `&mut` numbers or tuples holding them: given a
// literal, a Vec of slots or a plain Vec, writes through its items reach the places.
struct V<'a> {
    v: Vec<(u8, &'a mut i32)>,
}
fn wrap(v: Vec<(u8, &mut i32)>) -> V<'_> {
    V { v }
}
fn add_all(v: &mut Vec<&mut i32>, n: i32) {
    for r in v.iter_mut() {
        **r += n;
    }
}
fn bump_slice(v: &mut [&mut i32]) {
    *v[0] += 100;
}
fn show(v: &[(u8, &mut i32)]) {
    println!("{:?}", v);
}
fn total(v: Vec<&mut i32>) -> i32 {
    let mut t = 0;
    for r in v {
        *r += 1;
        t += *r;
    }
    t
}
struct S;
impl S {
    fn take_m(&self, mut v: Vec<(u8, &mut i32)>) {
        *v[0].1 += 5;
    }
    fn bump_m(v: &mut Vec<&mut i32>) {
        *v[0] += 7;
    }
}
fn take(mut v: Vec<(u8, &mut i32)>) {
    *v[0].1 += 5;
    v.pop();
}
fn make(a: &mut i32) -> Vec<&mut i32> {
    vec![a]
}
fn main() {
    let mut x = 1;
    let mut y = 2;
    take(vec![(1, &mut x), (2, &mut y)]);
    println!("{} {}", x, y);
    let mut v = vec![(1u8, &mut x)];
    *v[0].1 += 1;
    take(v);
    println!("{}", x);
    {
        let mut s = wrap(vec![(1, &mut x), (2, &mut y)]);
        *s.v[1].1 += 40;
    }
    println!("{} {}", x, y);
    let (mut a, mut b) = (1, 2);
    let mut rs = vec![&mut a, &mut b];
    add_all(&mut rs, 10);
    bump_slice(&mut rs);
    println!("{:?}", rs);
    println!("{}", total(rs));
    println!("{} {}", a, b);
    let mut c = 5;
    show(&[(7, &mut c)]);
    show(&vec![(8, &mut c)]);
    // (A Vec your function returns holds copies: the writes stay there.)
    let mut q = 3;
    println!("{}", total(make(&mut q)));
    let e: Vec<&mut i32> = Vec::new();
    println!("{}", total(e));
    S.take_m(vec![(1, &mut x)]);
    let mut r = vec![&mut a];
    S::bump_m(&mut r);
    println!("{:?} {}", r, x);
}

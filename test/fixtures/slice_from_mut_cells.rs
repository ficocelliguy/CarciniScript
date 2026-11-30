// `slice::from_mut(&mut x)` of a number, string, bool or `Option`: a one-element slice whose item
// is `x`'s cell or slot, so writes through it reach `x`.
fn bump(s: &mut [i32]) { s[0] += 5; }
fn main() {
    let mut x = 3;
    bump(std::slice::from_mut(&mut x));
    let s = std::slice::from_mut(&mut x);
    s[0] *= 2;
    println!("{}", x);
    let mut t = String::from("a");
    let u = core::slice::from_mut(&mut t);
    u[0].push('b');
    println!("{}", t);
    let mut b = false;
    std::slice::from_mut(&mut b).fill(true);
    let mut w = vec![1, 2];
    std::slice::from_mut(&mut w[1])[0] += 7;
    let mut o = Some(3);
    let so = std::slice::from_mut(&mut o);
    if let Some(q) = so[0].as_mut() { *q += 1; }
    println!("{:?} {:?}", w, o);
    println!("{}", b);
}

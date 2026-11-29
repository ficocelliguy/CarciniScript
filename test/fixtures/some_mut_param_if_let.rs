fn m(v: &mut Vec<i32>) {
    let x = Some(v);
    if let Some(v) = x {
        v.push(5);
    }
}
fn n(v: &mut Vec<i32>) {
    let x = Some(v);
    match x {
        Some(v) => v.push(6),
        None => {}
    }
}
fn main() {
    let mut a = vec![1];
    m(&mut a);
    n(&mut a);
    let o: Option<&mut Vec<i32>> = Some(&mut a);
    if let Some(w) = o { w.push(7); }
    println!("{:?}", a);
    after();
}
fn slot(n: &mut i32) {
    let x = Some(n);
    if let Some(n) = x { *n += 10; }
}
fn s2(s: &mut String) {
    let x = Some(s);
    match x { Some(s) => s.push('!'), None => {} }
}
fn after() {
    let mut k = 1; slot(&mut k); println!("{}", k);
    let mut t = String::from("hi"); s2(&mut t); println!("{}", t);
}

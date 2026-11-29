// A bound whole item of a `Vec<(usize, &mut i32)>` of slots pushed into an untyped Vec.
fn main() {
    let mut w = vec![1, 2, 3];
    let mut rs: Vec<(usize, &mut i32)> = w.iter_mut().enumerate().collect();
    let t = &mut rs[1];
    let mut v = Vec::new();
    v.push(t);
    *v[0].1 += 5;
    println!("{} {}", v[0].0, v.len());
    for u in v {
        *u.1 *= 10;
    }
    drop(rs);
    println!("{:?}", w);
}

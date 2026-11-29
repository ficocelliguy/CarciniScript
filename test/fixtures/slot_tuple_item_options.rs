// A whole item of a `Vec<(usize, &mut i32)>` collected from `iter_mut()`, wrapped in an
// `Option`: `Some(&mut rs[1])` kept in a local, `rs.get_mut(i)`, `first_mut()`, `last_mut()`.
// And bindings inside an `Option<&mut (A, B)>` / `Option<&mut Struct>` payload written through
// (`if let Some((i, r)) = v.iter_mut().find(..) { *i += 1 }`), which alias the element's field.
#[derive(Debug)]
struct P {
    x: i32,
    y: i32,
}

fn main() {
    let mut ab = vec![1, 2];
    let mut rs: Vec<(usize, &mut i32)> = ab.iter_mut().enumerate().collect();
    let o = Some(&mut rs[1]);
    if let Some(t) = o {
        *t.1 += 10;
        t.0 = 7;
    }
    let p = Some(&mut rs[0]);
    match p {
        Some((i, r)) => {
            **r += 1;
            *i += 1;
        }
        None => {}
    }
    println!("{:?}", rs);

    let mut xs = vec![1, 2, 3];
    let mut ts: Vec<(usize, &mut i32)> = xs.iter_mut().enumerate().collect();
    let q = Some(&mut ts[2]);
    if let Some((_, r)) = q {
        **r = 30;
    }
    if let Some(t) = ts.get_mut(0) {
        *t.1 += 100;
        t.0 = 9;
    }
    if let Some((_, r)) = ts.last_mut() {
        **r += 1000;
    }
    if let Some((i, r)) = ts.first_mut() {
        *i += 1;
        **r += 1;
    }
    if let Some((i, r)) = ts.iter_mut().find(|t| t.0 == 1) {
        **r += 5;
        *i += 10;
    }
    println!("{:?}", ts);
    println!("{:?}", xs);

    // Plain tuples and structs.
    let mut ps: Vec<(usize, i32)> = vec![(0, 1), (1, 2)];
    if let Some((i, r)) = ps.iter_mut().find(|t| t.0 == 1) {
        *r += 5;
        *i += 10;
    }
    if let Some((i, _)) = ps.get_mut(0) {
        *i += 3;
    }
    match ps.last_mut() {
        Some((i, _)) => *i += 7,
        None => {}
    }
    let mut pts = vec![P { x: 1, y: 2 }, P { x: 3, y: 4 }];
    if let Some(P { x, y }) = pts.get_mut(1) {
        *x += 10;
        *y *= 2;
    }
    if let Some(P { x, .. }) = pts.iter_mut().next() {
        *x = -1;
    }
    println!("{:?} {:?}", ps, pts);
}

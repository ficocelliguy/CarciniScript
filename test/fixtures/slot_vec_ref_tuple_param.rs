// A `Vec<&mut (usize, &mut i32)>` parameter: each item is the tuple, whose `.1` writes through.
fn bump(v: Vec<&mut (usize, &mut i32)>) {
    for t in v {
        *t.1 += t.0 as i32 + 1;
    }
}

fn first(v: &[&mut (usize, &mut i32)]) -> i32 {
    *v[0].1
}

fn main() {
    let mut w = vec![10, 20, 30];
    let mut rs: Vec<(usize, &mut i32)> = w.iter_mut().enumerate().collect();
    bump(rs.iter_mut().collect());
    println!("{:?}", rs.iter().map(|t| *t.1).collect::<Vec<_>>());
    let refs: Vec<&mut (usize, &mut i32)> = rs.iter_mut().skip(1).collect();
    println!("{}", first(&refs));
    bump(refs);
    drop(rs);
    println!("{:?}", w);
}

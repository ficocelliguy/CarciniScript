// A `Vec<(usize, &mut i32)>` collected from a `vec![&mut a, &mut b]` literal holds slots.
fn main() {
    let (mut a, mut b) = (1, 2);
    let mut rs: Vec<(usize, &mut i32)> = vec![&mut a, &mut b].into_iter().enumerate().collect();
    *rs[1].1 += 10;
    *rs[0].1 -= 1;
    println!("{} {}", rs[1].0, rs.len());
    drop(rs);
    println!("{} {}", a, b);
    let (mut c, mut d, mut e) = (5, 6, 7);
    let rs: Vec<(usize, &mut i32)> = [&mut c, &mut d, &mut e].into_iter().rev().skip(1).enumerate().collect();
    for (i, r) in rs {
        *r += i as i32 * 100;
    }
    println!("{} {} {}", c, d, e);
}

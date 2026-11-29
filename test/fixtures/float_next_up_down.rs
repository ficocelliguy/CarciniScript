// `f64::next_up` / `next_down` and their `f32` twins step one ulp, through zero, subnormals and
// infinities.
fn main() {
    for x in [1.0f64, -1.0, 0.0, -0.0, 0.1, 1e300, f64::MAX, f64::MIN_POSITIVE, 5e-324, -5e-324] {
        println!("{:?} {:?} {:?}", x, x.next_up(), x.next_down());
    }
    println!("{:?} {:?}", f64::INFINITY.next_up(), f64::INFINITY.next_down());
    println!("{:?} {:?}", f64::NEG_INFINITY.next_up(), f64::NEG_INFINITY.next_down());
    println!("{}", f64::NAN.next_up().is_nan());
    for x in [1.0f32, -1.0, 0.0, 0.1, f32::MAX, 1e-45] {
        println!("{:?} {:?} {:?}", x, x.next_up(), x.next_down());
    }
    let mut n = 0;
    let mut x = 1.0f64;
    while x < 1.0 + 8.0 * f64::EPSILON {
        x = x.next_up();
        n += 1;
    }
    println!("{n}");
}

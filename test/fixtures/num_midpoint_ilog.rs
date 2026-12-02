// Integer and float midpoint, checked_ilog2 / checked_ilog10 / ilog, round_ties_even.
fn main() {
    println!("{} {} {}", 3u32.midpoint(8), 0usize.midpoint(7), u8::MAX.midpoint(253));
    println!("{} {}", (-3i32).midpoint(8), i32::MIN.midpoint(i32::MAX));
    println!("{}", 1.5f64.midpoint(4.0));
    println!("{:?} {:?} {:?}", 0u32.checked_ilog2(), 8u32.checked_ilog2(), 1000u64.checked_ilog10());
    println!("{:?} {:?}", (-5i32).checked_ilog10(), 99i32.checked_ilog10());
    println!("{:?}", 100u32.checked_ilog(3));
    println!("{} {} {} {}", 2.5f64.round_ties_even(), 3.5f64.round_ties_even(), (-2.5f64).round_ties_even(), 2.4f32.round_ties_even());
}

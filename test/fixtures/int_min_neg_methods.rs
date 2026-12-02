// `wrapping_neg` / `checked_neg` / `saturating_neg` called on a negative constant.
fn main() {
    println!("{}", i32::MIN.wrapping_neg());
    println!("{:?}", i32::MIN.checked_neg());
    println!("{}", i32::MIN.saturating_neg());
    println!("{}", i8::MIN.wrapping_neg());
    println!("{:?}", i16::MIN.checked_neg());
    println!("{}", (-5i32).wrapping_neg());
    println!("{}", i128::MIN.wrapping_neg());
}

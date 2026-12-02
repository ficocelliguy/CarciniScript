// num-bigint with a primitive on the left of an operator.
use num::bigint::BigUint;
use num::bigint::BigInt;
fn main() {
    let n = BigUint::from(7u32);
    println!("{}", 2u32 * &n);
    println!("{}", 2u32 * n.clone());
    println!("{}", 100u64 - &n);
    println!("{}", 10u32 + n.clone());
    let i = BigInt::from(-3);
    println!("{}", 4i32 * &i);
    println!("{}", 4i64 - i.clone());
    println!("{}", 20u32 / &n);
    println!("{}", 20u32 % &n);
    more();
}
fn more() {
    let n = num::bigint::BigUint::from(7u32);
    let i = num::bigint::BigInt::from(-3);
    let a = 3u8 + &n;
    let b = 9usize % n.clone();
    let c = -10i64 / &i;
    let d = 5u32 + &i;
    let e = 2i128 * i.clone();
    println!("{} {} {} {} {}", a, b, c, d, e);
}

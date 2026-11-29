// Primitive associated constants as paths (`char::MAX`, `core::char::MAX`, `usize::BITS`) and
// `NonZero*::get` named as a function, also in a file with the nonzero prelude's types.
use core::num::NonZeroUsize;
use std::num::{NonZeroU32, NonZeroU8};

pub const TOP: char = char::MAX;
pub const W: u32 = usize::BITS;

trait Tr {
    fn k(&self) -> u32;
}
impl Tr for u8 {
    fn k(&self) -> u32 {
        1
    }
}
impl Tr for NonZeroU8 {
    fn k(&self) -> u32 {
        2
    }
}

fn top() -> char {
    core::char::MAX
}

fn bit_len(x: usize) -> u32 {
    usize::BITS - x.leading_zeros()
}

fn gets(v: &[NonZeroUsize]) -> Vec<usize> {
    v.iter().copied().map(NonZeroUsize::get).collect()
}

fn main() {
    println!("{} {} {}", TOP as u32, W, top() as u32);
    println!("{} {} {} {} {} {}", bit_len(5), u8::BITS, u16::BITS, u32::BITS, u64::BITS, u128::BITS);
    println!("{} {} {} {}", i8::BITS, i32::BITS, char::MIN as u32, char::REPLACEMENT_CHARACTER);
    let v = vec![NonZeroUsize::new(3).unwrap(), NonZeroUsize::new(7).unwrap()];
    println!("{:?}", gets(&v));
    let w: Vec<u32> = [NonZeroU32::new(2).unwrap()].iter().map(|x| NonZeroU32::get(*x)).collect();
    println!("{:?}", w);
    let b = [NonZeroU8::new(4).unwrap(), NonZeroU8::new(9).unwrap()];
    let g: Vec<u8> = b.iter().copied().map(NonZeroU8::get).collect();
    println!("{:?} {} {}", g, b[0].k(), 3u8.k());
    let shift = u32::BITS as usize - 4;
    println!("{}", shift);
}

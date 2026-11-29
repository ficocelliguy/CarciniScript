// `std::mem::zeroed()`: the all-zeros value of numbers, `bool`, `char`, `Option`s (None),
// null raw pointers, tuples, arrays (long ones too), structs (generic ones by their
// arguments) and an enum's variant with discriminant 0; by turbofish, a `let`'s type, or a
// struct field's.
#![allow(dead_code)]
use std::mem;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Off,
    On,
}

#[derive(Debug)]
struct P {
    x: i32,
    y: f64,
    ok: bool,
    c: char,
    t: (u8, i64),
    a: [u16; 3],
    o: Option<Box<i32>>,
    k: Kind,
}

#[derive(Debug)]
struct Pair<T> {
    a: T,
    b: [T; 2],
}

#[derive(Debug)]
struct Outer {
    inner: Pair<u8>,
    n: u128,
}

fn main() {
    let p: P = unsafe { mem::zeroed() };
    println!("{:?}", p);
    let n = unsafe { mem::zeroed::<u32>() };
    let f: f32 = unsafe { std::mem::zeroed() };
    println!("{} {} {}", n, f, unsafe { mem::zeroed::<i64>() } + 1);
    let big: [u8; 40] = unsafe { mem::zeroed() };
    println!("{} {}", big.len(), big.iter().all(|&b| b == 0));
    let ptr: *const i32 = unsafe { mem::zeroed() };
    println!("{}", ptr.is_null());
    let o: Option<&str> = unsafe { mem::zeroed() };
    let k: Kind = unsafe { mem::zeroed() };
    println!("{:?} {:?}", o, k == Kind::Off);
    let pair: Pair<i16> = unsafe { mem::zeroed() };
    let outer = Outer {
        inner: unsafe { mem::zeroed() },
        n: unsafe { mem::zeroed() },
    };
    println!("{:?} {:?}", pair, outer);
    let mut grid: [[u8; 3]; 2] = unsafe { mem::zeroed() };
    grid[1][2] = 5;
    println!("{:?}", grid);
}

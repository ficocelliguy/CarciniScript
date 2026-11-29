// `size_of` / `align_of` / `needs_drop` as rustc lays types out on a 64-bit target:
// `repr(C)` padding, `packed`, `align(N)`, `transparent`, `repr(u16)`, default-repr field
// ordering, fieldless and data enums (tags, explicit discriminants, niche filling for
// `Option<&T>`, `Option<bool>`, `Result<u8, String>`), generic structs, `Cell` / `RefCell` /
// `Rc`, in consts and array lengths too; and `hint::unreachable_unchecked` on a path that is
// never taken.
#![allow(dead_code)]
use std::cell::{Cell, RefCell};
use std::mem::{align_of, needs_drop, size_of, size_of_val};
use std::rc::Rc;

#[repr(C)]
struct C {
    a: u8,
    b: u32,
    c: u16,
}
struct R {
    a: u8,
    b: u32,
    c: u16,
}
#[repr(C, packed)]
struct Pk {
    a: u8,
    b: u32,
}
#[repr(align(16))]
struct Al {
    a: u8,
}
#[repr(transparent)]
struct T(u32);
#[repr(u16)]
enum Wide {
    A,
    B,
}
enum Plain {
    X,
    Y,
    Z,
}
enum Neg {
    A = -1,
    B = 1,
}
enum Data {
    A(u32),
    B,
}
enum Two {
    A(u8, u32),
    B(u64),
}
enum Ni {
    A(bool),
    B,
    C,
}
enum Big {
    A(String),
    B,
    C,
}
enum Mixed {
    A(u8),
    B(u16),
    C(u32, u8),
}
struct G<T, U> {
    t: T,
    u: U,
}
struct Unit;
struct Drops;
impl Drop for Drops {
    fn drop(&mut self) {}
}
struct HasDrops {
    d: Drops,
    n: u8,
}

const CS: usize = size_of::<C>();
static BUF: [u8; size_of::<C>()] = [0; size_of::<C>()];

fn pick(x: u8) -> u8 {
    match x % 2 {
        0 => 10,
        1 => 11,
        _ => unsafe { std::hint::unreachable_unchecked() },
    }
}

fn main() {
    println!("{} {} {} {}", size_of::<u8>(), size_of::<u64>(), size_of::<char>(), size_of::<bool>());
    println!("{} {} {}", size_of::<[u32; 4]>(), size_of::<(u8, u32)>(), size_of::<(u8, u16)>());
    println!("{} {} {} {}", size_of::<C>(), align_of::<C>(), size_of::<R>(), align_of::<R>());
    println!("{} {} {} {}", size_of::<Pk>(), align_of::<Pk>(), size_of::<Al>(), size_of::<T>());
    println!("{} {} {} {}", size_of::<Wide>(), size_of::<Plain>(), size_of::<Neg>(), size_of::<Unit>());
    println!("{} {} {} {}", size_of::<Data>(), size_of::<Two>(), size_of::<Ni>(), size_of::<Option<Ni>>());
    println!("{} {} {}", size_of::<Big>(), size_of::<Mixed>(), size_of::<G<u8, u64>>());
    println!("{} {} {}", size_of::<Option<Box<i32>>>(), size_of::<Option<&u8>>(), size_of::<String>());
    println!("{} {} {}", size_of::<Option<u32>>(), size_of::<Option<bool>>(), size_of::<Option<char>>());
    println!("{} {} {}", size_of::<Result<u8, String>>(), size_of::<Option<&str>>(), size_of::<[Option<u8>; 3]>());
    println!("{} {} {} {}", size_of::<Rc<u8>>(), size_of::<Cell<u32>>(), size_of::<RefCell<u8>>(), size_of::<Option<Cell<bool>>>());
    let x = [1u16; 5];
    println!("{} {} {}", size_of_val(&x), size_of_val(&3u64), align_of::<G<u8, u16>>());
    println!("{} {} {} {}", needs_drop::<String>(), needs_drop::<u32>(), needs_drop::<(u8, Vec<u8>)>(), needs_drop::<&String>());
    println!("{} {} {}", needs_drop::<R>(), needs_drop::<G<String, u8>>(), needs_drop::<HasDrops>());
    println!("{} {}", needs_drop::<Option<Rc<u8>>>(), needs_drop::<G<u8, [u8; 2]>>());
    const N: usize = core::mem::size_of::<u32>() * 2;
    println!("{} {} {}", N, CS, BUF.len());
    println!("{} {}", pick(4), pick(7));
}

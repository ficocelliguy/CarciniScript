use std::ptr::NonNull;
fn first(p: *const [u8; 4]) -> *const u8 { p.cast() }
fn same(p: NonNull<u32>) -> NonNull<u32> { p.cast() }
fn main() {
    let arr = [1u8, 2, 3, 4];
    let pa: *const [u8; 4] = &arr;
    let s: &[u8] = unsafe { core::slice::from_raw_parts(pa.cast(), 4) };
    println!("{:?}", s);
    unsafe { println!("{}", *first(pa).add(2)); }
    let mut x = 7u32;
    let q = same(NonNull::from(&mut x));
    unsafe { println!("{}", *q.as_ptr()); }
}

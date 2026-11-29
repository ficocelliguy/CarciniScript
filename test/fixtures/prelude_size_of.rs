// `size_of` / `size_of_val` / `align_of` / `align_of_val` with no `use`: they are in the prelude
// since Rust 1.80.
#[allow(dead_code)]
struct Pair {
    a: u8,
    b: u32,
}

fn bytes(xs: &[u64]) -> usize {
    size_of_val(xs)
}

mod shadow {
    // (A function of the same name hides the prelude one.)
    pub fn size_of<T>() -> usize {
        99
    }
    pub fn f() -> usize {
        size_of::<u8>()
    }
}

fn main() {
    println!("{}", shadow::f());
    println!("{}", size_of::<u32>());
    println!("{}", size_of::<Pair>());
    println!("{}", align_of::<Pair>());
    println!("{}", align_of::<u16>());
    let xs = [1u64, 2, 3];
    println!("{}", size_of_val(&xs));
    println!("{}", align_of_val(&xs));
    println!("{}", bytes(&xs[1..]));
    const N: usize = size_of::<[u16; 4]>();
    println!("{N}");
}

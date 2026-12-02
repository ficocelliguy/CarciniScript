// `capacity()` remembers `with_capacity` / `reserve` / `shrink_to`, as std does (values that
// std fixes: requested sizes, doubling on `reserve`, kept through `clear`).
fn main() {
    let mut v: Vec<i32> = Vec::with_capacity(10);
    println!("{} {}", v.len(), v.capacity());
    v.extend([1, 2, 3]);
    println!("{} {}", v.len(), v.capacity());
    v.clear();
    println!("{} {}", v.len(), v.capacity());
    v.shrink_to(4);
    println!("{}", v.capacity());
    v.shrink_to_fit();
    println!("{}", v.capacity());
    let mut w: Vec<u64> = Vec::new();
    w.reserve_exact(7);
    println!("{}", w.capacity());
    for i in 0..7 {
        w.push(i);
    }
    println!("{}", w.capacity());
    w.reserve(1);
    println!("{}", w.capacity());
    let r = w.try_reserve_exact(100);
    println!("{:?} {}", r.is_ok(), w.capacity());
    let x = Vec::<String>::with_capacity(3);
    println!("{} {}", x.capacity(), x.is_empty());
    let y: Vec<u8> = vec![1, 2];
    println!("{}", y.capacity());
    let mut z = Vec::with_capacity(2);
    z.push('a');
    z.push('b');
    z.push('c');
    println!("{} {}", z.len(), z.capacity() >= 3);
}

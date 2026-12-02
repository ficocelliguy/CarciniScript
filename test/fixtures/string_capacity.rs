// `String::capacity()`: what `with_capacity` / `reserve` / `shrink_to` set, doubled by pushes past
// it as std does; `Vec` reserve minimums and push growth.
fn main() {
    let mut s = String::with_capacity(5);
    println!("{} {}", s.len(), s.capacity());
    s.push_str("abcdef");
    println!("{} {}", s.len(), s.capacity());
    s.clear();
    println!("{}", s.capacity());
    s.shrink_to(3);
    println!("{}", s.capacity());
    s.shrink_to_fit();
    println!("{}", s.capacity());
    let mut t = String::new();
    t.reserve(3);
    println!("{}", t.capacity());
    for _ in 0..20 {
        t.push('x');
    }
    println!("{}", t.capacity());
    t.reserve_exact(100);
    println!("{}", t.capacity());
    let u = String::from("héllo");
    println!("{}", u.capacity());
    let mut w = String::with_capacity(4);
    let mut add = |c: char| w.push(c);
    add('a');
    add('b');
    println!("{} {}", w, w.capacity());
    let mut a: Vec<i32> = Vec::new();
    a.reserve(1);
    println!("{}", a.capacity());
    let mut b: Vec<u8> = Vec::new();
    b.reserve(1);
    println!("{}", b.capacity());
    let mut v: Vec<i32> = Vec::with_capacity(2);
    for i in 0..9 {
        v.push(i);
        print!("{} ", v.capacity());
    }
    println!();
}

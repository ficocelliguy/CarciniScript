// A tuple holding a `&mut` that a generic function hands back writes through.
struct G<T> {
    g: T,
}

fn inner<T>(g: G<T>) -> T {
    g.g
}

fn id<T>(x: T) -> T {
    x
}

fn main() {
    let mut y = 1;
    let t = inner(G { g: (1u8, &mut y) });
    *t.1 += 5;
    println!("{}", t.0);
    println!("{}", y);
    let mut z = String::from("a");
    let u = id((2u8, &mut z));
    u.1.push('b');
    println!("{} {}", u.0, z);
}

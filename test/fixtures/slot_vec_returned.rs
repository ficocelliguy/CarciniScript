// A function or method declared `-> Vec<(u8, &mut i32)>` returns items holding slots, so writes
// through them reach the variables, whether the call's result is bound to a local, passed to a
// `Vec<(u8, &mut i32)>` parameter, or looped over. A returned local Vec of slots goes as it is.
fn pairs<'a>(a: &'a mut i32, b: &'a mut i32) -> Vec<(u8, &'a mut i32)> {
    vec![(1, a), (2, b)]
}

fn pushed<'a>(a: &'a mut i32, b: &'a mut i32) -> Vec<(u8, &'a mut i32)> {
    let mut v: Vec<(u8, &mut i32)> = Vec::new();
    v.push((3, a));
    v.push((4, b));
    v
}

fn bump_all(v: Vec<(u8, &mut i32)>) {
    for (k, r) in v {
        *r += k as i32 * 100;
    }
}

struct Pair {
    a: i32,
    b: i32,
}

impl Pair {
    fn both(&mut self) -> Vec<(u8, &mut i32)> {
        vec![(1, &mut self.a), (2, &mut self.b)]
    }
}

fn main() {
    let (mut x, mut y) = (1, 2);
    let mut v = pairs(&mut x, &mut y);
    for (k, r) in v.iter_mut() {
        **r += *k as i32;
    }
    *v[0].1 += 10;
    drop(v);
    println!("{x} {y}");

    bump_all(pairs(&mut x, &mut y));
    println!("{x} {y}");

    for (k, r) in pushed(&mut x, &mut y) {
        *r -= k as i32;
    }
    println!("{x} {y}");

    let mut p = Pair { a: 5, b: 6 };
    for (k, r) in p.both() {
        *r *= k as i32;
    }
    let w = p.both();
    println!("{}", w.len());
    println!("{} {}", p.a, p.b);
}

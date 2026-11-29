// Vecs and arrays of `&mut i32` bindings: `vec![a, b]` of parameters (given on, or kept in a
// `let`), and an array parameter `[&mut i32; 2]`.
fn take(v: Vec<&mut i32>) {
    for r in v {
        *r += 1;
    }
}

fn via(a: &mut i32, b: &mut i32) {
    take(vec![a, b]);
}

fn kept(a: &mut i32, b: &mut i32) {
    let v = vec![a, b];
    for r in v {
        *r *= 10;
    }
}

fn arr(v: [&mut i32; 2]) {
    for r in v {
        *r -= 3;
    }
}

fn main() {
    let (mut a, mut b) = (1, 2);
    via(&mut a, &mut b);
    println!("{} {}", a, b);
    kept(&mut a, &mut b);
    println!("{} {}", a, b);
    arr([&mut a, &mut b]);
    println!("{} {}", a, b);
    let x = &mut a;
    let mut v = vec![x];
    *v[0] += 100;
    println!("{}", a);
}

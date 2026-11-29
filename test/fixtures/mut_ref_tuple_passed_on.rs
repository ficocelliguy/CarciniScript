// A `&mut` to a tuple or `Copy` struct handed on (`b(t)`, `let u = t;`) is the same reference,
// not a copy: writes through it reach the original.
#[derive(Clone, Copy, Debug)]
struct P {
    x: i32,
}

fn b1(t: &mut (usize, i32)) {
    t.0 += 1;
    t.1 -= 1;
}

fn t1(t: &mut (usize, i32)) {
    b1(t);
    b1(t);
    let u = t;
    u.0 += 10;
}

fn b2(t: &mut (usize, &mut i32)) {
    t.0 += 1;
    *t.1 += 1;
}

fn t2(t: &mut (usize, &mut i32)) {
    b2(t);
    b2(t);
}

fn bp(p: &mut P) {
    p.x *= 2;
}

fn tp(p: &mut P) {
    bp(p);
    bp(p);
    let copy = *p;
    bp(p);
    println!("{:?} {:?}", copy, p);
}

fn main() {
    let mut p = (0, 0);
    t1(&mut p);
    let mut x = 0;
    let mut q = (0, &mut x);
    t2(&mut q);
    println!("{:?} {}", p, q.0);
    println!("{}", x);
    let mut s = P { x: 1 };
    tp(&mut s);
    println!("{:?}", s);
}

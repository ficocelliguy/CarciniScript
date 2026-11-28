// A tuple holding a `&mut` to a number or string returned from your function or method
// (`-> (u8, &mut i32)`): writes through `t.1` (or a destructured `r`) reach the place, and the
// binding needn't be `mut`. Also an associated function with a `&mut i32` parameter called by
// path (`S::bump(&mut x)`).
struct S {
    n: i32,
    name: String,
}

impl S {
    fn parts(&mut self) -> (&mut i32, &mut String) {
        (&mut self.n, &mut self.name)
    }
    fn first(&mut self, k: bool) -> (bool, &mut i32) {
        if !k {
            return (false, &mut self.n);
        }
        (true, &mut self.n)
    }
    fn via(s: &mut S) -> (u8, &mut i32) {
        Self::helper(&mut s.n)
    }
    fn helper(n: &mut i32) -> (u8, &mut i32) {
        (7, n)
    }
    fn bump(n: &mut i32) -> u8 {
        *n += 1;
        1
    }
}

fn pick(x: &mut i32) -> (u8, &mut i32) {
    (1, x)
}

fn pick2<'a>(x: &'a mut i32, y: &'a mut i32, f: bool) -> (u8, &'a mut i32) {
    if f { (1, x) } else { (2, y) }
}

fn label(s: &mut String) -> (usize, &mut String) {
    (s.len(), s)
}

fn add(r: &mut i32, k: i32) {
    *r += k;
}

fn main() {
    let mut x = 5;
    let t = pick(&mut x);
    *t.1 += 10;
    println!("{} {}", t.0, x);
    let mut t = pick(&mut x);
    *t.1 += 1;
    t.0 += 1;
    println!("{} {}", t.0, x);
    let (n, r) = pick(&mut x);
    *r += 1;
    println!("{} {}", n, x);
    let mut y = 0;
    let t2 = pick2(&mut x, &mut y, false);
    *t2.1 = 42;
    println!("{} {} {}", t2.0, x, y);

    let mut s = S { n: 1, name: "a".into() };
    let (n, name) = s.parts();
    *n += 1;
    name.push('b');
    let t = s.first(true);
    *t.1 *= 10;
    println!("{} {}", t.0, s.n);
    let u = s.first(false);
    add(u.1, 3);
    println!("{} {} {}", u.0, s.n, s.name);
    let v = S::via(&mut s);
    *v.1 += 1;
    println!("{} {}", v.0, s.n);
    S::bump(&mut s.n);
    S::bump(&mut x);
    println!("{} {}", s.n, x);

    let mut w = String::from("hi");
    let l = label(&mut w);
    l.1.push_str("!!");
    println!("{} {}", l.0, w);
    let m = label(&mut w);
    println!("{:?}", m);
}

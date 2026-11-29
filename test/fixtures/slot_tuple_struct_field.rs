#[derive(Debug)]
struct H<'a> { t: (u8, &'a mut i32), n: u8 }
#[derive(Debug)]
struct P<'a>((u8, &'a mut String));
#[derive(Debug)]
enum E<'a> { A((u8, &'a mut i32)), B { t: (bool, &'a mut bool) } }
fn bump(h: &mut H) { *h.t.1 += 1; }
fn main() {
    let mut x = 5;
    let mut h = H { t: (1, &mut x), n: 2 };
    *h.t.1 += 10;
    bump(&mut h);
    println!("{:?}", h);
    {
        let H { t: (a, r), n } = &mut h;
        **r += 1000;
        println!("{} {}", a, n);
    }
    let t = &mut h.t;
    *t.1 += 7;
    let (a, r) = h.t;
    *r += 100;
    println!("{}", a);
    println!("{}", x);

    let mut s = String::from("a");
    let mut p = P((3, &mut s));
    p.0.1.push('b');
    println!("{:?}", p);
    let P((_, q)) = p;
    q.push('c');
    println!("{}", s);

    let mut y = 1;
    let mut e = E::A((0, &mut y));
    if let E::A((_, r)) = &mut e { **r += 41; }
    println!("{:?}", e);
    match e { E::A((_, r)) => *r += 1, _ => {} }
    println!("{}", y);
    let mut b = false;
    let mut e2 = E::B { t: (true, &mut b) };
    if let E::B { t } = &mut e2 { *t.1 = true; }
    println!("{:?}", e2);
    println!("{}", b);
    assign_cases();
}
struct H2<'a> { t: (u8, &'a mut i32) }
fn mk(r: &mut i32) -> H2<'_> { H2 { t: (0, r) } }
fn assign_cases() {
    let mut x = 5;
    let mut y = 1;
    {
        let mut h = H2 { t: (1, &mut x) };
        h.t = (2, &mut y);
        *h.t.1 += 10;
    }
    {
        let h = mk(&mut x);
        *h.t.1 += 3;
    }
    println!("{} {}", x, y);
}

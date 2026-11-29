// An item taken out of a `Vec<(u8, &mut i32)>` by value (`pop`, `remove`, `swap_remove`,
// `into_iter().next()`): writes through `.1` reach the place, and the binding needn't be `mut`.
fn main() {
    let mut a = 1;
    let mut b = 2;
    let mut c = 3;
    let mut d = 4;
    {
        let mut v: Vec<(u8, &mut i32)> = vec![(0, &mut a), (1, &mut b), (2, &mut c), (3, &mut d)];
        let last = v.pop().unwrap();
        *last.1 += 100;
        println!("{}", last.0);
        let first = v.remove(0);
        *first.1 += 10;
        let mut mid = v.swap_remove(0);
        *mid.1 += 7;
        mid.0 += 1;
        println!("{} {}", first.0, mid.0);
        let mut it = v.into_iter();
        let n = it.next().unwrap();
        *n.1 += 1000;
    }
    println!("{} {} {} {}", a, b, c, d);

    let mut s = String::from("x");
    let mut t = String::from("y");
    {
        let mut names: Vec<(usize, &mut String)> = vec![(0, &mut s), (1, &mut t)];
        if let Some(p) = names.pop() {
            p.1.push_str("!");
        }
        let (i, r) = names.pop().unwrap();
        r.push('?');
        println!("{}", i);
    }
    println!("{} {}", s, t);

    let mut xs = vec![1, 2, 3];
    {
        let mut rs: Vec<(usize, &mut i32)> = xs.iter_mut().enumerate().collect();
        let (i, r) = rs.pop().unwrap();
        *r *= 10;
        let q = rs.remove(0);
        *q.1 -= 5;
        println!("{} {}", i, q.0);
    }
    println!("{:?}", xs);
}

// `if let Some(ref mut v) = o` / `match` of a generic `Option<T>` local, `v` handed to a
// closure's `&mut T` parameter: writes reach the option, for numbers, strings and structs.
#[derive(Debug)]
struct P {
    x: i32,
}

fn bump<T>(o: Option<T>, f: impl FnOnce(&mut T)) -> Option<T> {
    let mut s = o;
    if let Some(ref mut val) = s {
        f(val);
    }
    s
}

fn bump_match<T>(o: Option<T>, f: impl FnOnce(&mut T)) -> Option<T> {
    let mut s = o;
    match s {
        Some(ref mut val) => f(val),
        None => {}
    }
    s
}

fn main() {
    println!("{:?}", bump(Some(1), |x| *x += 1));
    println!("{:?}", bump(Some(String::from("a")), |s| s.push('b')));
    println!("{:?}", bump(Some(P { x: 1 }), |p| p.x *= 7));
    println!("{:?}", bump(None::<i32>, |x| *x += 1));
    println!("{:?}", bump_match(Some(2.5), |x| *x *= 2.0));
    println!("{:?}", bump_match(Some(vec![1]), |v| v.push(2)));
}

// `Ok(v)` out of a `Result<&mut T, E>` over numbers, strings and bools (a local, a parameter,
// `?`, `.unwrap()`, your own `-> Result<&mut i32, E>`) is written through without `mut`, and
// the writes reach the place.
fn bump_ok(r: Result<&mut i32, ()>) {
    if let Ok(v) = r {
        *v += 1;
    }
}

fn grow(r: Result<&mut Vec<u8>, String>) {
    if let Ok(v) = r {
        v.push(9);
    }
}

fn try_add(r: Result<&mut i32, String>) -> Result<(), String> {
    let v = r?;
    *v += 100;
    Ok(())
}

fn double(r: Result<&mut f64, ()>) {
    *r.unwrap() *= 2.0;
}

fn pick<'a>(a: &'a mut i32, ok: bool) -> Result<&'a mut i32, String> {
    if ok { Ok(a) } else { Err("no".to_string()) }
}

fn main() {
    let mut x = 5;
    let r: Result<&mut i32, ()> = Ok(&mut x);
    if let Ok(v) = r {
        *v += 7;
    }
    println!("{}", x);
    let r2: Result<&mut i32, ()> = Ok(&mut x);
    match r2 {
        Ok(v) => *v *= 2,
        Err(_) => {}
    }
    println!("{}", x);
    bump_ok(Ok(&mut x));
    println!("{}", x);

    let mut s = String::from("a");
    let rs: Result<&mut String, ()> = Ok(&mut s);
    if let Ok(v) = rs {
        v.push('b');
    }
    println!("{}", s);

    let mut bytes = vec![1u8];
    grow(Ok(&mut bytes));
    let rv: Result<&mut Vec<u8>, String> = Ok(&mut bytes);
    if let Ok(w) = rv {
        w.push(3);
    }
    println!("{:?}", bytes);

    println!("{:?}", try_add(Ok(&mut x)));
    println!("{:?}", try_add(Err("bad".into())));
    println!("{}", x);

    let mut f = 1.5;
    double(Ok(&mut f));
    println!("{}", f);

    let mut b = false;
    let rb: Result<&mut bool, ()> = Ok(&mut b);
    match rb {
        Ok(p) => *p = true,
        Err(()) => {}
    }
    println!("{}", b);

    if let Ok(p) = pick(&mut x, true) {
        *p += 1;
    }
    match pick(&mut x, false) {
        Ok(p) => *p = 0,
        Err(e) => println!("{}", e),
    }
    println!("{}", x);
}

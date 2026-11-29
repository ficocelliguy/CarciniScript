// `try_into()` from a slice or `Vec` to an array checks the length when the array is built into
// a struct field: `S { a: v.try_into().unwrap() }`, a tuple struct `T(v.try_into()?)`, an enum
// variant's field, and `.map(|a| S { a })` / `.map(|x| S { a: x })` on the `Result`.
use std::convert::TryInto;

const N: usize = 3;

#[derive(Debug)]
struct S {
    tag: u8,
    a: [u8; 4],
}

#[derive(Debug)]
struct T([i32; N]);

#[derive(Debug)]
enum E {
    Pair { xy: [u8; 2] },
    Other,
}

fn tuple(v: &[i32]) -> Result<T, String> {
    Ok(T(v.try_into().map_err(|_| format!("bad length {}", v.len()))?))
}

fn main() {
    let v = vec![1u8, 2, 3, 4];
    let s = S { tag: 1, a: v.as_slice().try_into().unwrap() };
    println!("{:?}", s);

    let short = vec![1u8, 2, 3];
    let r: Result<S, _> = short.as_slice().try_into().map(|a| S { tag: 2, a });
    println!("{}", r.is_err());
    let r = v.as_slice().try_into().map(|a| S { tag: 3, a });
    println!("{:?}", r.ok());
    let r = short.as_slice().try_into().map(|x| S { tag: 4, a: x });
    println!("{}", r.is_ok());

    let long = vec![1u8, 2, 3, 4, 5];
    let s = S { tag: 5, a: long[1..].try_into().unwrap_or([0; 4]) };
    println!("{:?}", s);
    let s = S { tag: 6, a: long.as_slice().try_into().unwrap_or([9; 4]) };
    println!("{:?}", s);

    println!("{:?}", tuple(&[7, 8, 9]));
    println!("{:?}", tuple(&[7, 8]));

    let e = E::Pair { xy: v[..2].try_into().unwrap() };
    println!("{:?}", e);
    let e = match v.as_slice().try_into() {
        Ok(xy) => E::Pair { xy },
        Err(_) => E::Other,
    };
    println!("{:?}", e);
}

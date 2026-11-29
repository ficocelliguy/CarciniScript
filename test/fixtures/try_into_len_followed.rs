// `try_into()` from a slice to an array checks the length where it's found away from the call:
// through the local it's bound to (`let a = s.try_into()?;` then `u32::from_le_bytes(a)`, a
// returned local, a field shorthand), and in a generic struct's field whose type the code
// around the struct writes (`let g: G<[u8; 4]> = G { g: s.try_into()? }`).
use std::convert::TryInto;

#[derive(Debug)]
struct G<T> {
    tag: u8,
    g: T,
}

#[derive(Debug)]
struct S {
    a: [u8; 2],
}

fn word(s: &[u8]) -> Result<u32, std::array::TryFromSliceError> {
    let a = s.try_into()?;
    Ok(u32::from_le_bytes(a))
}

fn pair(s: &[u8]) -> Option<[u8; 2]> {
    let a = s.try_into().ok()?;
    Some(a)
}

fn first2(s: &[u8]) -> [u8; 2] {
    let a = s[..2].try_into().unwrap();
    a
}

fn shorthand(s: &[u8]) -> Option<S> {
    let a = s.try_into().ok()?;
    Some(S { a })
}

fn wrapped(s: &[u8]) -> Result<G<[u8; 3]>, String> {
    Ok(G { tag: 1, g: s.try_into().map_err(|_| "bad".to_string())? })
}

fn takes(a: [u8; 3]) -> u8 {
    a.iter().sum()
}

fn main() {
    println!("{:?}", word(&[1, 0, 0, 0]));
    println!("{}", word(&[1, 0, 0]).is_err());
    println!("{:?}", pair(&[1, 2]));
    println!("{:?}", pair(&[1, 2, 3]));
    println!("{:?}", first2(&[4, 5, 6]));
    println!("{:?}", shorthand(&[7, 8]));
    println!("{:?}", shorthand(&[7]));
    println!("{:?}", wrapped(&[1, 2, 3]));
    println!("{:?}", wrapped(&[1, 2]));

    let v = vec![1u8, 2, 3, 4];
    let g: G<[u8; 4]> = G { tag: 2, g: v.as_slice().try_into().unwrap() };
    println!("{:?}", g);
    let r: Result<G<[u8; 2]>, _> = v.as_slice().try_into().map(|g| G { tag: 3, g });
    println!("{}", r.is_err());

    let b = v[1..].try_into().unwrap();
    println!("{}", takes(b));

    let flag = v.len() > 2;
    let c: [u8; 2] = if flag { v[..2].try_into().unwrap() } else { [0, 0] };
    println!("{:?}", c);
    let d: Result<[u8; 2], _> = if flag { v[..3].try_into() } else { v[..2].try_into() };
    println!("{}", d.is_err());
    let e: Option<[u8; 3]> = match v.len() {
        4 => v[..2].try_into().ok(),
        _ => None,
    };
    println!("{:?}", e);

    let short: &[u8] = &v[..3];
    let g: G<[u8; 4]> = G { tag: 4, g: short.try_into().unwrap() };
    println!("{:?}", g);
}

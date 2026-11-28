// `try_into()` from a slice or `Vec` to an array whose length comes from the local it's
// assigned to (`let mut a: [u8; 4]`): `a = x.try_into().unwrap()`, `*out = s.try_into()?`, and
// an `Ok(b)` / `Some(b)` binding assigned in a `match`, `if let` or `while let`. A wrong length
// is an `Err`.
use std::array::TryFromSliceError;
use std::convert::TryInto;

fn fill(out: &mut [u8; 2], s: &[u8]) -> Result<(), TryFromSliceError> {
    *out = s.try_into()?;
    Ok(())
}

fn main() {
    let v = vec![1u8, 2, 3];
    let mut a: [u8; 4] = [0; 4];
    match v.as_slice().try_into() {
        Ok(b) => a = b,
        Err(_) => println!("err"),
    }
    println!("{:?}", a);
    let w = vec![1u8, 2, 3, 4];
    match w.as_slice().try_into() {
        Ok(b) => a = b,
        Err(_) => println!("err"),
    }
    println!("{:?}", a);
    if let Ok(b) = v.clone().try_into() {
        a = b;
    } else {
        println!("err2");
    }
    println!("{:?}", a);

    let mut c: [u8; 3] = [0; 3];
    println!("{:?}", c);
    c = v.as_slice().try_into().unwrap();
    println!("{:?}", c);

    let mut b: [u8; 2] = [0; 2];
    println!("{:?} {:?}", fill(&mut b, &v).is_err(), b);
    println!("{:?} {:?}", fill(&mut b, &v[1..]).is_ok(), b);

    let mut d: [u8; 2] = [9; 2];
    if let Some(x) = v[..2].try_into().ok() {
        d = x;
    }
    println!("{:?}", d);

    let mut e: [u8; 4] = [7; 4];
    match v.as_slice().try_into() {
        Ok(x) => {
            println!("ok");
            e = x;
        }
        Err(err) => println!("e {}", err),
    }
    println!("{:?}", e);

    let mut chunks = vec![vec![1u8, 2], vec![3], vec![4, 5]];
    let mut last: [u8; 2] = [0; 2];
    while let Ok(x) = chunks.pop().unwrap_or_default().try_into() {
        last = x;
        println!("{:?}", last);
    }
    println!("{:?} {}", last, chunks.len());
}

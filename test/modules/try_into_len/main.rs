// `try_into()` to an array passed to another file's function checks the length that function's
// parameter is written with.
mod bytes;

use bytes::pair;
use std::convert::TryInto;

fn main() {
    let v = vec![1u8, 0, 0, 0, 9];
    println!("{}", bytes::word(v[..4].try_into().unwrap()));
    println!("{}", pair(v[..2].try_into().ok()));
    println!("{}", pair(v[..3].try_into().ok()));
    let r: Result<[u8; 4], _> = v[1..].try_into();
    println!("{}", r.is_ok());
    println!("{}", bytes::word(v[..3].try_into().unwrap_or([7, 0, 0, 0])));
}

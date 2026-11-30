use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;
fn main() {
    let mut h = DefaultHasher::new(); Hash::hash(&3u32, &mut h); std::hash::Hash::hash("ab", &mut h); println!("{}", h.finish() > 0);
    let v: Result<u8, _> = TryFrom::try_from(300u32); println!("{:?}", v.is_err());
    let w: Result<u8, _> = std::convert::TryFrom::try_from(30u32); println!("{:?}", w);
    let f: fn(u32) -> Result<u8, _> = TryFrom::try_from; println!("{:?}", f(3));
    let xs: Vec<u8> = [1u32, 2].iter().map(|&x| TryFrom::try_from(x).unwrap()).collect(); println!("{:?}", xs);
}

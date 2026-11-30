// `<RandomState as BuildHasher>::Hasher`: std's `DefaultHasher`, in a field and a `let`.
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
struct W { h: <RandomState as BuildHasher>::Hasher }
fn main() {
    let s = RandomState::new();
    let mut w = W { h: s.build_hasher() };
    w.h.write_u32(5);
    let a = w.h.finish();
    let mut h2: <RandomState as BuildHasher>::Hasher = s.build_hasher();
    h2.write_u32(5);
    println!("{}", a == h2.finish());
}

use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;
fn main() {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap(); println!("{}", d.as_secs() > 0);
    let e: String = b"a\n\x01\"'\\~\x7f\xff".iter().flat_map(|&b| core::ascii::escape_default(b)).map(|c| c as char).collect();
    println!("{}", e);
    let mut h1 = DefaultHasher::new(); Hash::hash_slice(&[1u32, 2], &mut h1);
    let mut h2 = DefaultHasher::new(); 1u32.hash(&mut h2); 2u32.hash(&mut h2);
    println!("{}", h1.finish() == h2.finish());
}

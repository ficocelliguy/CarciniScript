fn main() { let v = [1u8, 2, 3, 4, 5]; let mut w = v.to_vec(); let mut c = w.chunks_exact_mut(2); for x in &mut c { x[0] = 0; } let r = c.into_remainder(); r[0] = 9; println!("{:?}", w); }

fn main() { let mut w = vec![1u8, 2, 3, 4, 5]; let mut c = w.chunks_exact_mut(2); for x in &mut c { x[0] = 0; } println!("{:?}", w);
  let v = vec![1, 2, 3]; let mut it = v.iter(); for x in &mut it { println!("{}", x); break; } println!("{:?}", it.next()); }

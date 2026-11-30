struct H { s: u128 }
fn wn<T: Into<u128>>(x: T) -> u128 { x.into() }
impl H {
    fn write_num<T: Into<u128>>(&mut self, x: T) { self.s = self.s.wrapping_add(x.into()); }
    fn a(&mut self, i: usize) { let j = i as u64; self.write_num(j); }
    fn b(&mut self, i: u32) { self.write_num(i as u64); }
    fn c(&mut self, i: usize) { let k = wn(i as u64); self.s += k; }
}
fn main() { let mut h = H { s: 0 }; h.a(5); h.b(6); h.c(7); println!("{}", h.s); }

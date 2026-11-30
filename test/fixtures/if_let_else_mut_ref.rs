struct H { n: u32 }
impl H { fn bump(&mut self) { self.n += 1; } }
struct S { h: Option<H> }
impl S { fn go(&mut self) -> u32 {
    let h = if let Some(t) = self.h.as_mut() { t } else { self.h.insert(H { n: 0 }) };
    h.bump(); h.bump(); h.n } }
fn main() { let mut s = S { h: None }; println!("{}", s.go()); second(); }
fn first_bump(s: &mut Option<H>) -> u32 {
    let g = if let Some(t) = s.as_mut() { t } else { return 0 };
    g.bump();
    g.n
}
fn second() { let mut o = Some(H { n: 1 }); println!("{} {}", first_bump(&mut o), { let mut z: Option<H> = None; first_bump(&mut z) }); }

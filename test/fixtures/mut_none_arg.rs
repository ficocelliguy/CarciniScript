// `&mut None` / `&mut Some(..)` into a `&mut Option<T>` parameter: a temporary's cell.
struct H { n: u32 }
impl H { fn bump(&mut self) { self.n += 1; } }
fn first_bump(s: &mut Option<H>) -> u32 {
    let g = match s.as_mut() { Some(t) => t, None => return 0 };
    g.bump();
    g.n
}
fn fill(s: &mut Option<u32>) -> u32 { *s.get_or_insert(3) += 1; s.unwrap() }
fn main() { let mut o = Some(H { n: 1 }); println!("{} {}", first_bump(&mut o), first_bump(&mut None));
  println!("{} {}", fill(&mut None), fill(&mut Some(9))); }

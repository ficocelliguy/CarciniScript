// A `&mut` to a number or string bound from an `if let` / `match` whose arms are the pattern's
// binding through `as_mut()` or a `&mut Option` and `o.insert(..)`: a slot over the `Option`.
fn locals() {
    let mut o: Option<u32> = None;
    let h = if let Some(t) = o.as_mut() { t } else { o.insert(4) };
    *h += 1;
    println!("{:?}", o);
    let mut p: Option<u32> = Some(7);
    let g = if let Some(t) = p.as_mut() { t } else { p.insert(4) };
    *g += 1;
    println!("{:?}", p);
}
fn more() {
    let mut o: Option<u32> = None;
    let h = o.insert(4);
    *h += 1;
    println!("{:?}", o);
    let g = o.as_mut().unwrap();
    *g += 1;
    println!("{:?}", o);
    let j = match o.as_mut() { Some(t) => t, None => o.insert(1) };
    *j += 1;
    println!("{:?}", o);
}
fn f(o: &mut Option<u32>) { let j = match o { Some(t) => t, None => return }; *j += 1; }
struct S { o: Option<u32>, name: Option<String> }
impl S {
    fn bump(&mut self) -> u32 {
        let h = match self.o.as_mut() { Some(t) => t, None => self.o.insert(10) };
        *h += 1;
        *h
    }
    fn tag(&mut self) {
        let n = if let Some(n) = self.name.as_mut() { n } else { self.name.insert(String::new()) };
        n.push('x');
    }
}
fn g(o: &mut Option<u32>) { let j = if let Some(t) = o { t } else { return }; *j += 1; }
fn main() {
    locals();
    more();
    let mut p = Some(1);
    f(&mut p);
    println!("{:?}", p);
    let mut s = S { o: None, name: None };
    println!("{} {}", s.bump(), s.bump());
    s.tag(); s.tag();
    println!("{:?} {:?}", s.o, s.name);
    let mut o = Some(4); g(&mut o); g(&mut o); println!("{:?}", o);
    let mut q: Option<u32> = None; g(&mut q); println!("{:?}", q);
}

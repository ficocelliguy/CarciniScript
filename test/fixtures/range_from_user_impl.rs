use std::ops::Range;
#[derive(Clone, Copy)] struct Span { start: usize, end: usize }
impl From<Span> for Range<usize> { fn from(s: Span) -> Range<usize> { s.start..s.end } }
fn main() { let s = Span { start: 1, end: 3 }; let a = Range::from(s); let r: Range<usize> = s.into(); let lit = Range { start: 0, end: 2 }; println!("{:?} {:?} {:?}", a, r, lit); }

// `&mut v[a..b]` through your own `impl IndexMut<Range<usize>>` is a view of that part, as on a
// Vec: writes through it, `v[a..b][i] = x`, in-place slice methods and `iter_mut` reach `v`.
// Also `&mut v[r]` on a Vec with a range value `r`.
use std::ops::{Index, IndexMut, Range, RangeFrom};
struct V { d: Vec<i32> }
impl Index<Range<usize>> for V {
    type Output = [i32];
    fn index(&self, r: Range<usize>) -> &[i32] { &self.d[r] }
}
impl IndexMut<Range<usize>> for V {
    fn index_mut(&mut self, r: Range<usize>) -> &mut [i32] { &mut self.d[r] }
}
impl Index<RangeFrom<usize>> for V {
    type Output = [i32];
    fn index(&self, r: RangeFrom<usize>) -> &[i32] { &self.d[r.start..] }
}
impl IndexMut<RangeFrom<usize>> for V {
    fn index_mut(&mut self, r: RangeFrom<usize>) -> &mut [i32] { &mut self.d[r.start..] }
}
fn bump(s: &mut [i32]) { for x in s.iter_mut() { *x += 1000; } }
fn part(v: &mut Vec<i32>, r: Range<usize>) -> &mut [i32] { &mut v[r] }
fn main() {
    let mut v = V { d: vec![1, 2, 3, 4, 5] };
    let s = &mut v[1..3];
    s[0] = 9;
    v[2..4][1] = 7;
    for x in &mut v[0..2] { *x += 100; }
    v[0..4].reverse();
    bump(&mut v[3..]);
    for x in v[4..].iter_mut() { *x *= 2; }
    println!("{:?} {:?} {}", v.d, &v[1..3], v[2..].len());
    let mut w = vec![1, 2, 3, 4];
    part(&mut w, 0..2)[1] = 20;
    let r = 2..4;
    let t = &mut w[r];
    t[0] = 30;
    println!("{:?}", w);
}

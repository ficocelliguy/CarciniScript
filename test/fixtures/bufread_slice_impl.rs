// `BufRead` for `&[u8]`: `read_line` / `read_until` / `lines` on a slice binding (advancing it,
// not what it was sliced from), and through a generic `impl<R: BufRead> BufRead for Cr<R>`.
use std::io;
use std::io::prelude::*;
pub struct Cr<R> { inner: R, n: usize }
impl<R: Read> Read for Cr<R> { fn read(&mut self, into: &mut [u8]) -> io::Result<usize> { let a = self.inner.read(into)?; self.n += a; Ok(a) } }
impl<R: BufRead> BufRead for Cr<R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> { self.inner.fill_buf() }
    fn consume(&mut self, amt: usize) { self.n += amt; self.inner.consume(amt) }
}
fn main() {
    let mut c = Cr { inner: &b"ab\ncd"[..], n: 0 };
    let mut s = String::new();
    c.read_line(&mut s).unwrap();
    println!("{:?} {}", s, c.n);
    let mut rest = String::new();
    c.read_to_string(&mut rest).unwrap();
    println!("{:?} {}", rest, c.n);
    let data = b"xy\nz\n\nw".to_vec();
    let mut d: &[u8] = &data;
    let mut l = String::new();
    d.read_line(&mut l).unwrap();
    println!("{:?} {:?} {}", l, d, data.len());
    let mut until = Vec::new();
    d.read_until(b'\n', &mut until).unwrap();
    println!("{:?} {:?}", until, d.fill_buf().unwrap());
    d.consume(1);
    let lines: Vec<String> = d.lines().map(|l| l.unwrap()).collect();
    println!("{:?}", lines);
    let all: Vec<String> = (&b"1\n2\r\n3"[..]).lines().map(|l| l.unwrap()).collect();
    println!("{:?}", all);
}

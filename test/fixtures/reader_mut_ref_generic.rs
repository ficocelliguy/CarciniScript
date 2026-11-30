// A `&mut` reader given to a by-value reader parameter (`BufReader::new(&mut c)`) reads the
// caller's reader, which moves on; so does one given to your own generic function. A `Copy`
// struct given to a generic function is still copied.
use std::io::{BufRead, BufReader, Cursor, Read};

fn first_line<R: BufRead>(mut r: R) -> String {
    let mut l = String::new();
    r.read_line(&mut l).unwrap();
    l
}

fn read_two<R: Read>(mut r: R) -> Vec<u8> {
    let mut b = [0u8; 2];
    r.read_exact(&mut b).unwrap();
    b.to_vec()
}

#[derive(Clone, Copy, Debug)]
struct P {
    n: i32,
}
struct W<T> {
    t: T,
}
fn wrap<T>(t: T) -> W<T> {
    W { t }
}

fn main() {
    let mut c = Cursor::new(b"ab\ncd\nef\n".to_vec());
    {
        let mut r = BufReader::new(&mut c);
        let mut l = String::new();
        r.read_line(&mut l).unwrap();
        print!("{l}");
    }
    println!("{}", c.position());
    let mut c2 = Cursor::new(b"xy\nzw\n".to_vec());
    print!("{}", first_line(BufReader::new(&mut c2)));
    println!("{}", c2.position());
    let mut c3 = Cursor::new(vec![1u8, 2, 3, 4, 5]);
    println!("{:?} {:?} {}", read_two(&mut c3), read_two(&mut c3), c3.position());

    let p = P { n: 1 };
    let mut w = wrap(p);
    w.t.n = 5;
    println!("{:?} {:?}", p, w.t);
}

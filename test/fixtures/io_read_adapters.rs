// `Read::take` and `chain`, on concrete readers and through an `R: Read` parameter.
use std::io::{self, BufRead, BufReader, Cursor, Read};

fn first_n<R: Read>(r: R, n: u64) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    r.take(n).read_to_end(&mut out)?;
    Ok(out)
}

fn both<A: Read, B: Read>(a: A, b: B) -> io::Result<String> {
    let mut s = String::new();
    a.chain(b).read_to_string(&mut s)?;
    Ok(s)
}

fn main() -> io::Result<()> {
    println!("{:?}", first_n(&b"hello world"[..], 5)?);
    println!("{:?}", first_n(Cursor::new(vec![1u8, 2, 3]), 10)?);
    println!("{}", both(&b"ab"[..], Cursor::new("cd".as_bytes().to_vec()))?);

    let mut t = Cursor::new(b"0123456789".to_vec()).take(4);
    let mut buf = [0u8; 3];
    let n = t.read(&mut buf)?;
    println!("{} {:?} limit {}", n, &buf[..n], t.limit());
    t.set_limit(5);
    let mut rest = String::new();
    t.read_to_string(&mut rest)?;
    println!("{rest:?} {}", t.limit());
    let inner = t.into_inner();
    println!("{}", inner.position());

    let lines: Vec<String> = BufReader::new((&b"x\ny\n"[..]).chain(&b"z\n"[..]))
        .lines()
        .map(|l| l.unwrap())
        .collect();
    println!("{lines:?}");
    let (a, b) = Cursor::new(vec![1u8]).chain(Cursor::new(vec![2u8])).into_inner();
    println!("{:?} {:?}", a.into_inner(), b.get_ref());
    Ok(())
}

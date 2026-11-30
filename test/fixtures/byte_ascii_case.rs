fn up(b: &[u8]) -> Vec<u8> { b.to_ascii_uppercase() }
fn main() {
    let b: &[u8] = b"aBc-1";
    let u = b.to_ascii_uppercase();
    let l = b.to_ascii_lowercase();
    println!("{:?} {:?}", u, l);
    let v = vec![b'x', b'Y'];
    println!("{:?} {:?}", v.to_ascii_uppercase(), up(&v[1..]));
    let mut w = b"Hello".to_vec();
    w.make_ascii_uppercase();
    w[1..3].make_ascii_lowercase();
    println!("{}", String::from_utf8(w).unwrap());
    let mut a = [b'q', b'R'];
    a.make_ascii_uppercase();
    println!("{:?}", a);
}

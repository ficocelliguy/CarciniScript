use std::str::FromStr;
#[derive(Debug)]
struct P(i32);
impl FromStr for P {
    type Err = String;
    fn from_str(s: &str) -> Result<P, String> { s.parse::<i32>().map(P).map_err(|_| format!("bad {}", s)) }
}
fn main() {
    let v: Result<Vec<P>, String> = "1 2".split(' ').map(FromStr::from_str).collect();
    println!("{:?}", v);
    let w: Result<P, _> = std::str::FromStr::from_str("q");
    println!("{:?}", w);
    let x = P::from_str("5");
    println!("{:?}", x);
    std_targets();
}
fn std_targets() {
    let v: Vec<Result<i32, _>> = "1 2 x".split(' ').map(|s| FromStr::from_str(s)).collect();
    println!("{:?}", v.iter().map(|r| r.is_ok()).collect::<Vec<_>>());
    let w: Result<Vec<u8>, _> = "1 2 3".split(' ').map(FromStr::from_str).collect();
    println!("{:?}", w);
    let f: f64 = FromStr::from_str("2.5").unwrap();
    println!("{}", f);
    let g = u16::from_str("7").unwrap();
    println!("{}", g);
}

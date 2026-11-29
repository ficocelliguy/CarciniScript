fn main() {
    let s = b"123a";
    println!("{}", s.iter().all(u8::is_ascii_digit));
    println!("{}", s[..3].iter().all(u8::is_ascii_digit));
    let v: Vec<u8> = b"HeLLo".iter().map(u8::to_ascii_lowercase).collect();
    println!("{:?}", String::from_utf8(v).unwrap());
    println!("{}", u8::leading_ones(0b1110_0000));
    println!("{}", u32::count_ones(7));
    let w: Vec<u32> = vec![1u32, 2, 3].into_iter().map(u32::swap_bytes).collect();
    println!("{:?}", w);
    let c: Vec<char> = "aB".chars().map(|c| c.to_ascii_uppercase()).collect();
    println!("{:?}", c);
    println!("{}", "a1".chars().any(char::is_numeric));
    let m = [3i32, -4].iter().copied().map(i32::abs).max();
    println!("{:?}", m);
    more();
}
fn more() {
    for x in [0u8, 255, 0b1101_0111, 1] { println!("{} {}", x.leading_ones(), x.trailing_ones()); }
    for x in [-1i8, -128, 0, 7] { println!("{} {}", x.leading_ones(), x.trailing_ones()); }
    println!("{}", i32::trailing_ones(0b0111));
    println!("{:?}", b"a1 ".iter().map(u8::is_ascii_alphanumeric).collect::<Vec<_>>());
}

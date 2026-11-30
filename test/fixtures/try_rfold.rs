fn main() {
    let r: Option<i32> = [1, 2, 3].iter().try_rfold(0i32, |a, &x| a.checked_add(x)); println!("{:?}", r);
    let s: Result<String, String> = ["a", "b", "c"].iter().try_rfold(String::new(), |mut a, x| { if *x == "z" { return Err("z".to_string()); } a.push_str(x); Ok(a) }); println!("{:?}", s);
    let v = vec![1u8, 200, 100]; let t: Option<u8> = v.iter().try_rfold(0u8, |a, &x| a.checked_add(x)); println!("{:?}", t);
}

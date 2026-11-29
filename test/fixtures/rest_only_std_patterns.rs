fn f(x: Option<i32>) -> bool { matches!(x, Some(..)) }
fn main() {
    println!("{} {}", f(Some(1)), f(None));
    let r: Result<u8, String> = Err("e".into());
    match r { Ok(..) => println!("ok"), Err(..) => println!("err") }
    if let Some(..) = Some((1, 2)) { println!("some"); }
    let r2: Result<(u8, u8), ()> = Ok((1, 2));
    println!("{}", matches!(r2, Ok(..)));
}

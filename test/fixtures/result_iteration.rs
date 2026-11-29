// Option and Result as zero or one items: `for x in opt` / `&res` / `&mut res`, `res.iter()` /
// `iter_mut()` / `into_iter()`, `extend` / `chain` with one, `flat_map` to a Result, `flatten`.
fn main() {
    let r: Result<i32, String> = Ok(1);
    for x in r.iter() { println!("{}", x); }
    let mut r2: Result<Vec<i32>, String> = Ok(vec![1]);
    for x in r2.iter_mut() { x.push(2); }
    for x in &r2 { println!("{:?}", x); }
    let v: Vec<i32> = r.clone().into_iter().chain(Err::<i32, ()>(()).into_iter()).collect();
    println!("{:?} {}", v, r.iter().count());
    for x in r { println!("{}", x); }
    let mut q: Result<Vec<i32>, u8> = Ok(vec![]);
    for v in q.iter_mut() { v.push(1); }
    for v in &mut q { v.push(2); }
    println!("{:?}", q);
    let rs = vec![Ok(1), Err("x"), Ok(3)];
    let s: Vec<i32> = rs.into_iter().flatten().collect();
    println!("{:?}", s);
    more();
}
fn more() {
    let mut o: Option<Vec<i32>> = Some(vec![1]);
    for v in &mut o { v.push(5); }
    for v in o.iter_mut() { v.push(6); }
    for (i, v) in o.iter().enumerate() { println!("{} {:?}", i, v); }
    let r: Result<String, u8> = Ok("a".to_string());
    println!("{:?}", r);
    let e: Result<String, u8> = Err(1);
    for s in &e { println!("never {}", s); }
    let n: Option<i32> = None;
    for s in n { println!("never {}", s); }
    let mut v = vec![1];
    v.extend(Ok::<i32, ()>(4));
    v.extend(Some(5));
    println!("{:?} {:?}", v, o);
    let x: Vec<i32> = (0..5).flat_map(|i| if i % 2 == 0 { Ok(i) } else { Err("odd") }).collect();
    println!("{:?}", x);
    let y: i32 = Ok::<i32, ()>(3).into_iter().chain(Some(4)).sum();
    println!("{}", y);
}

fn main() {
    let a: [usize; 5] = std::array::from_fn(|i| i * i);
    println!("{:?}", a);
    let b = core::array::from_fn::<u8, 3, _>(|i| i as u8 + 1);
    println!("{:?}", b);
    let s: [String; 2] = std::array::from_fn(|i| format!("s{}", i));
    println!("{:?}", s);
    use std::array;
    let c: [[i32; 2]; 2] = array::from_fn(|i| array::from_fn(|j| (i * 2 + j) as i32));
    println!("{:?}", c);
}

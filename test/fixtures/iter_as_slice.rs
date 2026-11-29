fn main() {
    let v = vec![1, 2, 3, 4];
    let mut it = v.iter();
    it.next();
    println!("{:?}", it.as_slice());
    it.next_back();
    println!("{:?} {}", it.as_slice(), it.as_slice().len());
    let a = [5u8, 6];
    let mut j = a.iter();
    println!("{:?}", j.as_slice());
    j.next();
    println!("{:?}", j.as_slice());
    let mut k = v.into_iter();
    k.next();
    println!("{:?}", k.as_slice());
}

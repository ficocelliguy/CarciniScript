// Type aliases in turbofishes and `as` casts inside macro arguments.
type Pair = (u8, u16);
type List<T> = Vec<T>;
type Big = i64;

fn main() {
    println!("{}", Vec::<Pair>::new().len());
    println!("{}", std::mem::size_of::<Big>());
    println!("{}", std::iter::empty::<Pair>().count());
    println!("{}", Vec::<List<Pair>>::with_capacity(4).len());
    println!("{:?}", List::<u8>::from([1, 2]));
    println!("{}", 3i32 as Big * 2);
    let v = vec![(1u8, 2u16)];
    println!("{:?}", v.iter().copied().collect::<List<Pair>>());
}

struct P<T> { a: u8, m: core::marker::PhantomData<T> }
struct Q<T> { m: std::marker::PhantomData<T> }
fn main() {
    let p: P<String> = P { a: 1, m: core::marker::PhantomData };
    let q: Q<u8> = Q { m: std::marker::PhantomData };
    let _ = q.m;
    println!("{}", p.a);
}

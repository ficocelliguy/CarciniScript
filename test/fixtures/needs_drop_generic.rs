// `mem::needs_drop::<T>()` of a type parameter is `true` (rustc allows that answer for any type:
// it's a hint), so code that branches on it takes the dropping path. Concrete types answer as
// rustc does.
use std::mem;

fn clear<T>(v: &mut Vec<T>) -> &'static str {
    if mem::needs_drop::<T>() {
        v.clear();
        "dropped one by one"
    } else {
        v.clear();
        "forgotten"
    }
}

fn main() {
    let mut a = vec![String::from("x")];
    println!("{} {}", clear(&mut a), a.len());
    println!("{} {}", mem::needs_drop::<u8>(), mem::needs_drop::<String>());
    println!("{}", mem::needs_drop::<(u8, Vec<u8>)>());
}

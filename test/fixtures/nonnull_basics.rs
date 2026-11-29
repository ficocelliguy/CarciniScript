// `NonNull<T>`: `new` of a null pointer is `None`, `dangling()` compares but isn't read,
// `NonNull::from(&mut x)` writes reach `x`, and NonNulls work as `HashMap` keys.
use std::collections::HashMap;
use std::ptr::{self, NonNull};

#[derive(Debug)]
struct Counter {
    hits: u32,
}

fn main() {
    let null: *mut i32 = ptr::null_mut();
    println!("{}", NonNull::new(null).is_none());

    let mut x = 5i32;
    let nx = NonNull::from(&mut x);
    unsafe {
        *nx.as_ptr() += 1;
        nx.as_ptr().write(nx.as_ptr().read() * 2);
        println!("{}", *nx.as_ref());
    }
    println!("{x}");
    let some = NonNull::new(&mut x as *mut i32);
    println!("{} {}", some.is_some(), some == Some(nx));

    let d1: NonNull<u64> = NonNull::dangling();
    let d2: NonNull<u64> = NonNull::dangling();
    println!("{}", d1 == d2);

    let mut a = Counter { hits: 0 };
    let mut b = Counter { hits: 0 };
    let pa = NonNull::from(&mut a);
    let pb = NonNull::new(&mut b as *mut Counter).unwrap();
    let mut names: HashMap<NonNull<Counter>, &str> = HashMap::new();
    names.insert(pa, "a");
    names.insert(pb, "b");
    names.insert(pa, "a again");
    println!("{} {} {}", names.len(), names[&pa], names[&pb]);
    for p in [pa, pb, pa] {
        unsafe { (*p.as_ptr()).hits += 1 };
    }
    unsafe {
        let mut m = pb;
        m.as_mut().hits += 10;
    }
    println!("{:?} {:?}", a, b);
    let back: *const Counter = pa.as_ptr();
    println!("{} {}", ptr::eq(back, &a), pa == pb);
    let c = pa.cast::<Counter>();
    println!("{}", unsafe { c.as_ref().hits });
}

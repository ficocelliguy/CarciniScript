// A `get_mut(..).ok_or(e)` Result kept in a local, given to `and`, `or`, `or_else`, `iter` and
// `into_iter`, looped over, printed through `or` / `map_err`, and moved to another local.
use std::collections::HashMap;

fn main() {
    let mut m: HashMap<&str, i32> = HashMap::new();
    m.insert("a", 1);
    let mut spare = 0;

    // and: the slot is dropped, the other Result taken.
    let r = m.get_mut("a").ok_or("missing");
    let x: Result<u8, &str> = r.and(Ok(3));
    println!("{:?}", x);
    let r = m.get_mut("q").ok_or("missing");
    println!("{:?}", r.and(Ok::<u8, &str>(3)));

    // or: Ok(slot), or the other one.
    let r = m.get_mut("a").ok_or("missing");
    *r.or(Ok::<&mut i32, u8>(&mut spare)).unwrap() += 10;
    let r = m.get_mut("q").ok_or("missing");
    *r.or(Ok::<&mut i32, u8>(&mut spare)).unwrap() += 10;
    let r = m.get_mut("q").ok_or("missing");
    let r2: Result<&mut i32, u8> = r.or(Err(4));
    println!("{:?}", r2);
    println!("{:?} {}", m, spare);

    // or_else
    let r = m.get_mut("q").ok_or(2);
    *r.or_else(|e| if e > 1 { Ok::<&mut i32, ()>(&mut spare) } else { Err(()) }).unwrap() += 1;
    let r = m.get_mut("a").ok_or(2);
    *r.or_else(|_| Ok::<&mut i32, ()>(&mut spare)).unwrap() += 1;
    println!("{:?} {}", m, spare);

    // iter / into_iter
    let r = m.get_mut("a").ok_or(2);
    for v in r.iter() {
        println!("it {}", v);
    }
    let r = m.get_mut("a").ok_or(2);
    println!("{}", r.iter().count());
    let r = m.get_mut("a").ok_or(2);
    for v in r.into_iter() {
        *v += 1000;
    }
    let r = m.get_mut("a").ok_or(2);
    for v in r {
        *v += 1000;
    }
    let r = m.get_mut("zz").ok_or(2);
    for v in r.into_iter() {
        *v += 1000;
    }
    let mut n: HashMap<u8, i32> = HashMap::new();
    n.insert(1, 50);
    let r = m.get_mut("zz").ok_or(1);
    *r.or(n.get_mut(&1).ok_or(2)).unwrap() += 1;
    let r = m.get_mut("a").ok_or(2);
    r.into_iter().for_each(|v| *v -= 2000);
    let r = m.get_mut("zz").ok_or(5);
    println!("{:?}", r.or(Err::<&mut i32, u8>(6)));
    let r = m.get_mut("a").ok_or(5);
    println!("{:?}", r.map_err(|e| e + 1));
    let r = m.get_mut("a").ok_or(5);
    let r2 = r;
    *r2.unwrap() += 1;
    println!("{:?} {}", m, spare);
}

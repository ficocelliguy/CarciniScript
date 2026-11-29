// `&m.get_mut(k)` / `&v.get_mut(i)` / `&it.peek_mut()` of numbers, strings or bools: a
// `&Option<&mut T>` nothing writes through, so a copy of the value is passed, kept or compared.
use std::collections::HashMap;
use std::fmt::Debug;

fn show_ref<T: Debug>(t: &T) {
    println!("{:?}", t);
}

fn main() {
    let mut m: HashMap<&str, i32> = HashMap::new();
    m.insert("a", 1);
    show_ref(&m.get_mut("a"));
    show_ref(&m.get_mut("b"));
    let mut v = vec![String::from("x")];
    show_ref(&v.get_mut(0));
    show_ref(&v.last_mut());
    *m.get_mut("a").unwrap() += 1;
    show_ref(&m);
    let r = &m.get_mut("a");
    if let Some(v) = r {
        println!("got {}", v);
    }
    println!("{:?} {}", r, r.is_some());
    let mut it = [1u8, 2].into_iter().peekable();
    show_ref(&it.peek_mut());
    let mut flags = vec![true];
    println!("{}", &flags.first_mut() == &Some(&mut true));
}

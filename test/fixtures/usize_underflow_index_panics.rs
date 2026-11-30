// An underflowed `usize` index (`i - 1` with `i == 0`): every indexing and position-taking call
// panics with rustc's wrapped value in the message, never acting on the end of the Vec (JS's
// negative `splice` / `slice` offsets).
use std::panic::{self, AssertUnwindSafe};

fn message(e: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = e.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = e.downcast_ref::<String>() {
        s.clone()
    } else {
        "?".to_string()
    }
}

fn main() {
    // (rustc also prints each panic to stderr; only stdout is compared.)
    let i: usize = std::hint::black_box(0);
    let j = i.wrapping_sub(1);
    let mut v = vec![1, 2, 3];
    let s = String::from("abc");
    let cases: Vec<(&str, Box<dyn Fn(&mut Vec<i32>)>)> = vec![
        ("index", Box::new(move |v| println!("{}", v[j]))),
        ("assign", Box::new(move |v| v[j] = 5)),
        ("remove", Box::new(move |v| { v.remove(j); })),
        ("insert", Box::new(move |v| v.insert(j, 9))),
        ("swap_remove", Box::new(move |v| { v.swap_remove(j); })),
        ("split_off", Box::new(move |v| { v.split_off(j); })),
        ("slice from", Box::new(move |v| println!("{:?}", &v[j..]))),
        ("slice to", Box::new(move |v| println!("{:?}", &v[..j]))),
        ("mut slice", Box::new(move |v| { let m = &mut v[j..]; m[0] = 1; })),
        ("str slice", Box::new(move |_| println!("{}", &s[j..]))),
    ];
    for (name, f) in &cases {
        let r = panic::catch_unwind(AssertUnwindSafe(|| f(&mut v)));
        println!("{name}: {:?}", r.map_err(|e| message(&e)));
    }
    println!("{:?}", v);
}

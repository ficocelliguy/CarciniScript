// `_ = expr;` (Rust 1.59): evaluates `expr` for its side effects and drops the value.
fn noisy(n: i32) -> i32 {
    println!("noisy {n}");
    n * 2
}

fn main() {
    let mut v = vec![1, 2, 3];
    _ = v.pop();
    println!("{v:?}");
    _ = noisy(4);
    let mut s = String::from("ab");
    _ = s.pop();
    println!("{s}");
    let r: Result<i32, String> = Err("no".into());
    _ = r;
    let mut count = 0;
    let mut bump = || {
        count += 1;
        count
    };
    _ = bump();
    _ = bump();
    println!("{count}");
    // In a tuple destructuring assignment, beside other places.
    let (mut a, mut b) = (0, 0);
    println!("{a} {b}");
    (a, _) = (5, noisy(1));
    (_, b) = (noisy(2), 7);
    println!("{a} {b}");
    if v.len() > 1 {
        _ = v.remove(0);
    }
    println!("{v:?}");
}

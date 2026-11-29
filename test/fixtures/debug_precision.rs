// `{:.N?}`: the precision reaches every float in the value, nested in a Vec, tuple, Option or
// derived `Debug`; integers and strings ignore it.
#[derive(Debug)]
struct P {
    x: f64,
    y: f32,
    n: i32,
}

fn main() {
    let x = 0.123456789f64;
    println!("{:.3?}", x);
    println!("{:.3?}", vec![x, 1.0, -2.5]);
    println!("{:.3?}", (x, 2.5f32, 7, "s"));
    println!("{:.2?}", Some(x));
    println!("{:.1?}", P { x: 1.25, y: 0.75, n: 3 });
    println!("{:.0?} {:?}", [2.5, 3.5], x);
    let p = 4;
    println!("{:.p$?} {:.*?}", x, 1, x);
    println!("{:#.1?}", vec![(1.0, 2.0)]);
}

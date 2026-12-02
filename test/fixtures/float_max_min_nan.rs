// `f64::max` / `f64::min` (and `f32`'s) ignore a NaN operand: the other one wins. A NaN comes
// from `0.0 / 0.0`, as a server with no money gives `money / max_money`.
fn ratio(money: f64, max_money: f64) -> f64 {
    money / max_money
}

fn main() {
    let nan = f64::NAN;
    println!("{} {} {} {}", 2.5f64.max(nan), nan.max(2.5), 2.5f64.min(nan), nan.min(2.5));
    println!("{} {}", nan.max(nan).is_nan(), f64::min(nan, nan).is_nan());
    println!("{} {}", 1.0f64.max(2.0), 1.0f64.min(2.0));
    println!("{} {}", f64::max(-1.0, 3.0), f64::min(f64::INFINITY, 7.0));
    let ratios = [ratio(5.0, 10.0), ratio(0.0, 0.0), ratio(9.0, 10.0), ratio(1.0, 4.0)];
    let best = ratios.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let worst = ratios.iter().copied().fold(f64::INFINITY, f64::min);
    println!("{best} {worst}");
    println!("{:?}", ratios.iter().copied().reduce(f64::max));
    println!("{}", [0.5f32, f32::NAN, 0.25].iter().fold(0.0f32, |a, &b| a.max(b)));
    println!("{}", 0.5f32.min(f32::NAN));
    // `clamp` keeps a NaN.
    println!("{}", nan.clamp(0.0, 1.0).is_nan());
}

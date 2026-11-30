// `js_sys` (wasm-bindgen's crate of JS globals) is the `js` crate: `js_sys::Math`'s functions,
// `js_sys::Date::now()` / `Date::new_0()`, by path and through `use js_sys::{..}`.
use js_sys::Math;

fn main() {
    println!("{} {} {} {}", Math::floor(2.7), Math::ceil(2.1), Math::trunc(-2.7), Math::round(2.5));
    println!("{} {} {} {}", js_sys::Math::max(3.0, 7.5), Math::min(3.0, 7.5), Math::hypot(3.0, 4.0), Math::pow(2.0, 10.0));
    println!("{} {} {}", Math::sign(-4.0), Math::abs(-4.5), Math::sqrt(81.0));
    println!("{} {}", Math::clz32(1), Math::imul(0x7fffffff, 3));
    let r = Math::random();
    println!("{}", (0.0..1.0).contains(&r));
    let now = js_sys::Date::now();
    let d = js_sys::Date::new_0();
    println!("{}", d.get_time() >= now && now > 1.7e12);
}

// A generic trait's associated functions per trait argument: `<A as Conv<u16>>::make()` and
// `C::make()` through a `C: Conv<String>` bound pick that impl's.
trait Conv<T> { const K: u32; fn make(x: u32) -> u32; fn tag() -> &'static str; }
struct A;
impl Conv<u8> for A { const K: u32 = 10; fn make(x: u32) -> u32 { x + 1 } fn tag() -> &'static str { "u8" } }
impl Conv<u16> for A { const K: u32 = 20; fn make(x: u32) -> u32 { x + 2 } fn tag() -> &'static str { "u16" } }
impl Conv<String> for A { const K: u32 = 30; fn make(x: u32) -> u32 { x + 3 } fn tag() -> &'static str { "string" } }
fn via<C: Conv<String>>() -> String { format!("{} {} {}", C::K, C::make(5), C::tag()) }
fn main() {
    println!("{} {}", <A as Conv<u16>>::make(1), <A as Conv<u16>>::tag());
    println!("{} {}", <A as Conv<String>>::make(1), <A as Conv<u8>>::tag());
    println!("{}", <A as Conv<String>>::K);
    println!("{}", via::<A>());
}

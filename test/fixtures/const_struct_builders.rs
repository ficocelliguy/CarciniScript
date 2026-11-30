// Const arguments from `const fn` builders on a constant struct (time's
// `Config::DEFAULT.set_..(..).encode()`): `Self { .. }`, `..self`, chained methods and an
// associated `const fn` constructor.
#[derive(Clone, Copy)]
pub struct Config { n: u128, f: bool }
impl Config {
    pub const DEFAULT: Self = Self { n: 3, f: false };
    pub const fn new(n: u128) -> Self { Self { n, f: true } }
    pub const fn set(self, n: u128) -> Self { Self { n, ..self } }
    pub const fn flag(self) -> Self { Config { f: true, ..self } }
    pub const fn encode(self) -> u128 { if self.f { self.n * 2 + 1 } else { self.n * 2 } }
}
pub struct Iso<const C: u128>;
impl<const C: u128> Iso<C> { fn c(&self) -> u128 { C } }
const CFG: u128 = Config::DEFAULT.set(5).encode();
fn show<const C: u128>(_: Iso<C>) -> u128 { C + 1 }
fn main() {
    let a: Iso<{ Config::DEFAULT.encode() }> = Iso;
    let b = Iso::<{ Config::DEFAULT.set(7).flag().encode() }>;
    let c = Iso::<CFG>;
    let d = Iso::<{ Config::new(4).encode() }>;
    println!("{} {} {} {} {}", a.c(), b.c(), c.c(), d.c(), show(Iso::<{ Config::DEFAULT.encode() }>));
}

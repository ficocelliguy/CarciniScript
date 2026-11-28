// An argument-position `impl Tr` of the file's trait is an anonymous type parameter: its class
// is handed on to a generic function that reads `T::V`.
trait Tr { const V: u32; fn name(&self) -> String; }
impl Tr for u8 { const V: u32 = 1; fn name(&self) -> String { format!("u8 {}", self) } }
struct S;
impl Tr for S { const V: u32 = 7; fn name(&self) -> String { "S".to_string() } }
fn get<T: Tr>(_: T) -> u32 { T::V }
fn get2<T: Tr>(x: &T) -> String { format!("{} {}", T::V, x.name()) }
fn per(x: impl Tr) -> u32 { get(x) }
fn per2(x: &impl Tr) -> String { get2(x) }
fn per3(x: impl Tr) -> String { get2(&x) }
fn main() {
    println!("{}", per(3u8));
    println!("{}", per(S));
    println!("{}", per2(&5u8));
    println!("{}", per2(&S));
    println!("{}", per3(S));
}

// `o.unwrap_or(default)` evaluates `default` even for `Some`, as Rust does: its side effects run.
struct Ids { next: u32 }
impl Ids { fn fresh(&mut self) -> u32 { self.next += 1; println!("fresh {}", self.next); self.next } }
fn main() {
    let mut ids = Ids { next: 0 };
    let a: Option<u32> = Some(7);
    let x = a.unwrap_or(ids.fresh());
    let y = None.unwrap_or(ids.fresh());
    let z = a.unwrap_or(0);
    let s: Option<String> = Some("k".into());
    let t = s.unwrap_or(String::new());
    let w = a.map(|v| v * 2).unwrap_or({ println!("block"); 1 });
    println!("{} {} {} {} {} {}", x, y, z, t, w, ids.next);
}

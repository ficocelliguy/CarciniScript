// One trait implemented for slices and Vecs of different element types (`[u8]`, `[char]`,
// `Vec<String>`), which are one type in JS: each call picks the impl by the receiver's element
// type. Beside them, a `[T]` / `Vec<T>` pair over the same items keeps the owned impl's body.
trait Sum2 {
    fn sum2(&self) -> String;
    fn loud(&self) -> String {
        self.sum2().to_uppercase()
    }
}

impl Sum2 for [u8] {
    fn sum2(&self) -> String {
        format!("bytes {}", self.iter().map(|&b| b as u32).sum::<u32>())
    }
}

impl Sum2 for [char] {
    fn sum2(&self) -> String {
        format!("chars {}", self.iter().collect::<String>())
    }
}

impl Sum2 for Vec<String> {
    fn sum2(&self) -> String {
        self.join("+")
    }
}

trait Kind {
    fn kind(&self) -> String;
}

impl Kind for [i32] {
    fn kind(&self) -> String {
        format!("slice{}", self.len())
    }
}

impl Kind for Vec<i32> {
    fn kind(&self) -> String {
        format!("vec{}", self.len())
    }
}

fn s<T: Sum2 + ?Sized>(t: &T) -> String {
    t.sum2()
}

fn main() {
    let b = vec![1u8, 2];
    let c = vec!['h', 'i'];
    let w = vec!["a".to_string(), "b".to_string()];
    println!("{} | {} | {}", b.sum2(), c[..].sum2(), w.sum2());
    println!("{} | {} | {}", s(&b[..]), s(&c[..]), s(&w));
    println!("{} | {}", b.loud(), w.loud());
    let v = vec![1, 2, 3];
    println!("{} {}", v.kind(), v[..2].kind());
}

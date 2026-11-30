// An impl's associated type naming `Self`: `type W = [Self; Self::ROUNDS];`, `Vec<Self>`.
trait R { const ROUNDS: usize; type W; type All; fn w(&self) -> Self::W; fn all(&self) -> Self::All; }
#[derive(Clone, Copy, Debug)]
struct K(u32);
impl R for K {
    const ROUNDS: usize = 3;
    type W = [Self; Self::ROUNDS];
    type All = Vec<Self>;
    fn w(&self) -> Self::W { [*self; 3] }
    fn all(&self) -> Self::All { vec![*self, K(self.0 + 1)] }
}
fn main() { let k = K(5); let w = k.w(); println!("{:?} {} {:?}", w, w.len(), k.all()); }

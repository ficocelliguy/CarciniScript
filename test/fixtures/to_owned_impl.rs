use std::borrow::{Borrow, Cow};
#[derive(Debug, PartialEq)] struct Name { s: String }
#[derive(Debug, Clone, PartialEq)] struct NameBuf { s: String }
impl Borrow<Name> for NameBuf { fn borrow(&self) -> &Name { panic!("unused") } }
impl ToOwned for Name { type Owned = NameBuf; fn to_owned(&self) -> NameBuf { NameBuf { s: self.s.to_uppercase() } } }
#[derive(Debug)] struct Node { v: u32 }
impl ToOwned for Node { type Owned = Box<Node>; fn to_owned(&self) -> Box<Node> { Box::new(Node { v: self.v + 1 }) } }
fn main() {
    let n = Name { s: "ab".into() }; let b: NameBuf = n.to_owned(); println!("{:?}", b);
    let x = Node { v: 3 }; println!("{:?}", x.to_owned());
    let s: String = "hi".to_owned(); let v: Vec<u8> = [1u8, 2][..].to_owned(); println!("{} {:?}", s, v);
    let c: Cow<str> = Cow::Borrowed("x"); println!("{}", c.into_owned());
}

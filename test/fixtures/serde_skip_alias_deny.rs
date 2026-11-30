// `#[serde(skip_serializing_if = "..")]` with std predicates, the file's own functions and
// associated functions (on the value or taking it); `#[serde(alias = "..")]` and
// `#[serde(deny_unknown_fields)]`, with serde_json's errors and their positions.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn is_zero(n: &u32) -> bool {
    *n == 0
}

#[derive(Serialize, Deserialize, Debug, Default)]
struct Inner {
    v: Vec<u8>,
}

impl Inner {
    fn blank(&self) -> bool {
        self.v.is_empty()
    }
    fn none(i: &Inner) -> bool {
        i.v.is_empty()
    }
}

#[derive(Serialize, Deserialize, Debug, Default)]
struct S {
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    v: Vec<u8>,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    s: String,
    #[serde(skip_serializing_if = "HashMap::is_empty", default)]
    m: HashMap<String, u8>,
    #[serde(skip_serializing_if = "is_zero", default)]
    n: u32,
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    b: bool,
    #[serde(skip_serializing_if = "Option::is_some")]
    o: Option<u8>,
    #[serde(skip_serializing_if = "Inner::blank", default)]
    i: Inner,
    #[serde(skip_serializing_if = "Inner::none", default)]
    j: Inner,
}

#[derive(Serialize, Debug)]
#[serde(tag = "t")]
enum Tagged {
    A {
        #[serde(skip_serializing_if = "Option::is_none")]
        x: Option<i32>,
        y: i32,
    },
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct A {
    #[serde(skip_serializing_if = "Option::is_none")]
    x: Option<i32>,
    #[serde(alias = "yy", alias = "yyy")]
    y: i32,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct One {
    a: i32,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Three {
    a: i32,
    b: i32,
    c: i32,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize, Debug)]
struct Lenient {
    #[serde(alias = "w")]
    v: i32,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
enum En {
    V { a: i32 },
    W(i32),
}

fn main() {
    let a = S::default();
    println!("{}", serde_json::to_string(&a).unwrap());
    let mut m = HashMap::new();
    m.insert("k".to_string(), 1);
    let b = S { v: vec![1], s: "x".into(), m, n: 2, b: true, o: Some(3), i: Inner { v: vec![1] }, j: Inner { v: vec![2] } };
    println!("{}", serde_json::to_string_pretty(&b).unwrap());
    println!("{}", serde_json::to_string(&Tagged::A { x: None, y: 1 }).unwrap());
    println!("{}", serde_json::to_string(&Tagged::A { x: Some(2), y: 1 }).unwrap());
    let back: S = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
    println!("{:?}", back);

    println!("{}", serde_json::to_string(&A { x: None, y: 1 }).unwrap());
    println!("{:?}", serde_json::from_str::<A>(r#"{"y":2, "z":1}"#));
    println!("{:?}", serde_json::from_str::<A>("{\"x\":1,\n \"zz\" : 1}"));
    println!("{:?}", serde_json::from_str::<One>(r#"{"q":1}"#));
    println!("{:?}", serde_json::from_str::<Three>(r#"{"q":1}"#));
    println!("{:?}", serde_json::from_str::<Empty>(r#"{"q":1}"#));
    println!("{:?}", serde_json::from_str::<A>(r#"{"y":1,"yy":2}"#));
    println!("{:?}", serde_json::from_str::<A>(r#"{"yyy":7}"#));
    println!("{:?}", serde_json::from_str::<Lenient>(r#"{"w":1,"z":2}"#));
    println!("{:?}", serde_json::from_str::<En>(r#"{"V":{"a":1,"b":2}}"#));
    println!("{:?}", serde_json::from_str::<En>(r#"{"W":3}"#));
}

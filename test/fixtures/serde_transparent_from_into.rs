// `#[serde(transparent)]` (a newtype and a one-field struct), `#[serde(from = "T", into = "T")]`
// through the file's `From` impls (to a number, from a struct), and `try_from` with its error's
// text and serde_json's positions for it (none at the top, the enclosing sequence or map's).
use serde::{Deserialize, Serialize};
use std::convert::TryFrom;
use std::fmt;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(transparent)]
struct Meters(f64);

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(transparent)]
struct Tags {
    items: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug)]
struct Trip {
    name: String,
    dist: Meters,
    tags: Tags,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Level {
    Low,
    High,
}

impl From<u8> for Level {
    fn from(n: u8) -> Self {
        if n >= 5 { Level::High } else { Level::Low }
    }
}

impl From<Level> for u8 {
    fn from(l: Level) -> u8 {
        match l {
            Level::Low => 1,
            Level::High => 9,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
#[serde(from = "u8", into = "u8")]
struct Wrapped {
    level: Level,
}

impl From<u8> for Wrapped {
    fn from(n: u8) -> Self {
        Wrapped { level: Level::from(n) }
    }
}

impl From<Wrapped> for u8 {
    fn from(w: Wrapped) -> u8 {
        u8::from(w.level)
    }
}

#[derive(Debug)]
struct BadPort(i64);

impl fmt::Display for BadPort {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "port {} out of range", self.0)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(try_from = "i64", into = "String")]
struct Port(u16);

impl TryFrom<i64> for Port {
    type Error = BadPort;
    fn try_from(n: i64) -> Result<Self, Self::Error> {
        if (1..=65535).contains(&n) { Ok(Port(n as u16)) } else { Err(BadPort(n)) }
    }
}

impl From<Port> for String {
    fn from(p: Port) -> String {
        format!(":{}", p.0)
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct Pair {
    p: Port,
    q: Port,
}

#[derive(Serialize, Deserialize, Debug)]
struct Raw {
    level: u8,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(from = "Raw")]
struct Cooked {
    high: bool,
}

impl From<Raw> for Cooked {
    fn from(r: Raw) -> Self {
        Cooked { high: r.level > 4 }
    }
}

fn main() {
    let t = Trip { name: "a".into(), dist: Meters(2.5), tags: Tags { items: vec!["x".into(), "y".into()] } };
    let s = serde_json::to_string(&t).unwrap();
    println!("{s}");
    let back: Trip = serde_json::from_str(&s).unwrap();
    println!("{:?}", back);
    let m: Meters = serde_json::from_str("7").unwrap();
    println!("{:?} {}", m, serde_json::to_string(&m).unwrap());
    let e = serde_json::from_str::<Meters>("\"x\"").unwrap_err();
    println!("{e}");

    let ws = vec![Wrapped::from(2), Wrapped::from(7)];
    let s = serde_json::to_string(&ws).unwrap();
    println!("{s}");
    let back: Vec<Wrapped> = serde_json::from_str("[0, 6, 3]").unwrap();
    println!("{:?}", back);

    let p: Port = serde_json::from_str("8080").unwrap();
    println!("{:?} {}", p, serde_json::to_string(&p).unwrap());
    let err = serde_json::from_str::<Port>("70000").unwrap_err();
    println!("{err}");
    let err = serde_json::from_str::<Vec<Port>>("[80, 0]").unwrap_err();
    println!("{err}");

    let err = serde_json::from_str::<Vec<Port>>("[0, 80]").unwrap_err();
    println!("{err}");
    let err = serde_json::from_str::<Pair>(r#"{"p": 0, "q": 1}"#).unwrap_err();
    println!("{err}");
    let err = serde_json::from_str::<Pair>(r#"{"p": 5,
 "q": 99999}"#).unwrap_err();
    println!("{err}");
    let pr: Pair = serde_json::from_str(r#"{"p": 5, "q": 6}"#).unwrap();
    println!("{}", serde_json::to_string(&pr).unwrap());
    let c: Cooked = serde_json::from_str(r#"{"level": 7}"#).unwrap();
    println!("{:?} {}", c, serde_json::to_string(&c).unwrap());
}

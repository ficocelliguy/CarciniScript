// `m.get_mut(k).ok_or(..)` returned from a lookup helper declared `-> Result<&mut V, E>` over
// numbers or strings: `Ok` of the value's slot, so writes through the unwrapped, `?`-ed or
// matched result reach the map.
use std::collections::HashMap;

fn lookup<'a>(m: &'a mut HashMap<String, i32>, k: &str) -> Result<&'a mut i32, String> {
    m.get_mut(k).ok_or(format!("missing {}", k))
}

fn lookup_else<'a>(m: &'a mut HashMap<u32, String>, k: u32) -> Result<&'a mut String, String> {
    if k == 0 {
        return Err("zero".to_string());
    }
    m.get_mut(&k).ok_or_else(|| format!("no {}", k))
}

fn early<'a>(m: &'a mut HashMap<String, i32>, k: &str) -> Result<&'a mut i32, &'static str> {
    if k.is_empty() {
        return m.get_mut("default").ok_or("no default");
    }
    m.get_mut(k).ok_or("absent")
}

struct Store {
    counts: HashMap<String, i32>,
}

impl Store {
    fn count_mut(&mut self, k: &str) -> Result<&mut i32, String> {
        self.counts.get_mut(k).ok_or_else(|| k.to_string())
    }
}

fn bump(m: &mut HashMap<String, i32>, k: &str) -> Result<i32, String> {
    *lookup(m, k)? += 1;
    let v = lookup(m, k)?;
    *v += 1;
    Ok(*v)
}

fn main() {
    let mut m = HashMap::new();
    m.insert("a".to_string(), 1);
    m.insert("default".to_string(), 0);
    *lookup(&mut m, "a").unwrap() += 5;
    *lookup(&mut m, "a").expect("a") *= 2;
    if let Ok(v) = lookup(&mut m, "a") {
        *v -= 1;
    }
    match lookup(&mut m, "z") {
        Ok(_) => println!("?"),
        Err(e) => println!("{}", e),
    }
    println!("{:?} {:?}", bump(&mut m, "a"), bump(&mut m, "q"));
    *early(&mut m, "").unwrap() += 7;
    if let Err(e) = early(&mut m, "x") {
        println!("{}", e);
    }
    let mut keys: Vec<_> = m.iter().collect();
    keys.sort();
    println!("{:?}", keys);

    let mut names = HashMap::new();
    names.insert(3, String::from("c"));
    lookup_else(&mut names, 3).unwrap().push_str("++");
    println!("{:?}", lookup_else(&mut names, 0));
    println!("{:?}", lookup_else(&mut names, 9));
    println!("{}", names[&3]);

    let mut s = Store { counts: HashMap::new() };
    s.counts.insert("k".into(), 10);
    *s.count_mut("k").unwrap() += 1;
    if let Ok(c) = s.count_mut("k") {
        *c *= 3;
    }
    println!("{:?}", s.count_mut("nope"));
    println!("{}", s.counts["k"]);
}

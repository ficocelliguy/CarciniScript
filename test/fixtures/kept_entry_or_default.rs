// A map entry kept in a variable, then filled with `.or_default()` / `.or_insert_with_key(..)`
// (gimli's `let entry = self.files.entry(key); .. entry.or_default();`).
use std::collections::hash_map::{self, Entry};
use std::collections::{BTreeMap, HashMap};

#[derive(Default, Debug)]
struct Info {
    hits: u32,
}

fn first_seen(m: &mut HashMap<(String, u32), u32>, key: (String, u32)) -> bool {
    let entry = m.entry(key);
    let new = matches!(entry, hash_map::Entry::Vacant(_));
    *entry.or_default() += 1;
    new
}

fn main() {
    let mut m = HashMap::new();
    println!("{}", first_seen(&mut m, ("a".into(), 1)));
    println!("{}", first_seen(&mut m, ("a".into(), 1)));
    println!("{}", first_seen(&mut m, ("b".into(), 2)));
    let mut v: Vec<_> = m.iter().collect();
    v.sort();
    println!("{v:?}");

    let mut lens: HashMap<String, usize> = HashMap::new();
    for w in ["ab", "abc", "ab"] {
        let e = lens.entry(w.to_string());
        let n = e.or_insert_with_key(|k| k.len() * 10);
        *n += 1;
    }
    let mut v: Vec<_> = lens.into_iter().collect();
    v.sort();
    println!("{v:?}");

    let mut infos: HashMap<&str, Info> = HashMap::new();
    for k in ["x", "y", "x"] {
        let e = infos.entry(k);
        e.or_default().hits += 1;
    }
    let mut v: Vec<_> = infos.iter().map(|(k, i)| (*k, i.hits)).collect();
    v.sort();
    println!("{v:?}");

    let mut lists: HashMap<u8, Vec<u8>> = HashMap::new();
    for (k, x) in [(1, 10), (2, 20), (1, 11)] {
        let e = lists.entry(k);
        if let Entry::Occupied(ref o) = e {
            println!("had {:?}", o.get());
        }
        e.or_default().push(x);
    }
    let mut v: Vec<_> = lists.into_iter().collect();
    v.sort();
    println!("{v:?}");

    let mut b: BTreeMap<u32, u32> = BTreeMap::new();
    let e = b.entry(3);
    *e.or_default() += 5;
    println!("{b:?}");
}

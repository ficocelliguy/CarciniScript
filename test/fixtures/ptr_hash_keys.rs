// Raw pointers as `HashSet` / `HashMap` keys and as struct fields with derived `PartialEq` /
// `Hash`: compared by where they point, never by the pointee's contents.
use std::collections::{HashMap, HashSet};
use std::ptr;

#[derive(Debug)]
struct Node {
    name: String,
    weight: u32,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
struct Edge {
    from: *const Node,
    to: *const Node,
}

fn main() {
    let a = Node { name: String::from("same"), weight: 1 };
    let b = Node { name: String::from("same"), weight: 1 };
    let pa = &a as *const Node;
    let pb = &b as *const Node;
    let pa2 = &a as *const Node;

    let mut seen: HashSet<*const Node> = HashSet::new();
    println!("{} {} {}", seen.insert(pa), seen.insert(pb), seen.insert(pa2));
    println!("{} {}", seen.len(), seen.contains(&pa2));

    let mut weights: HashMap<*const Node, u32> = HashMap::new();
    *weights.entry(pa).or_insert(0) += 5;
    *weights.entry(pb).or_insert(0) += 7;
    *weights.entry(pa2).or_insert(0) += 1;
    println!("{} {}", weights[&pa], weights[&pb]);

    let e1 = Edge { from: pa, to: pb };
    let e2 = Edge { from: pa2, to: pb };
    let e3 = Edge { from: pb, to: pa };
    println!("{} {}", e1 == e2, e1 == e3);
    let edges: HashSet<Edge> = [e1, e2, e3].into_iter().collect();
    println!("{}", edges.len());

    println!("{} {} {}", pa == pa2, pa == pb, ptr::eq(pa, &a));
    let boxed = Box::into_raw(Box::new(Node { name: String::from("b"), weight: 2 }));
    let mut owners: HashSet<*mut Node> = HashSet::new();
    owners.insert(boxed);
    owners.insert(boxed);
    println!("{}", owners.len());
    unsafe {
        (*boxed).weight += 40;
        println!("{} {}", (*boxed).name, (*boxed).weight);
        drop(Box::from_raw(boxed));
    }
    println!("{} {}", a.weight + b.weight, a.name == b.name);
}

// A `mod` file's generic `pub type` aliases, used from the file that loads it: imported by
// name, renamed, through a glob, and as qualified paths in types and expressions.
mod geo;
mod grid;
use geo::{Pair, Points as Pts};
use grid::*;

fn total(g: &Grid<u32>) -> u32 {
    g.iter().flatten().sum()
}

fn main() {
    let p: Pair<i32> = (1, 2);
    let pts: Pts<i32> = vec![geo::Point { x: 1, y: 2 }];
    let q: geo::Pair<&str> = ("a", "b");
    let mut g: Grid<u32> = grid::Grid::<u32>::new();
    g.push(vec![1, 2]);
    g.push(vec![3]);
    let r: Row<u32> = vec![4, 5];
    g.push(r);
    let named: grid::Named<u8> = std::collections::HashMap::from([("k".to_string(), vec![vec![7u8]])]);
    println!("{:?} {:?} {:?} {} {:?}", p, pts, q, total(&g), named);
    println!("{}", geo::norm1(&pts));
}

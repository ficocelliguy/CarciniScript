// `IteratorRandom::choose` by Rust's `size_hint` through `zip`, `flat_map` / `flatten`,
// `cycle`, `step_by` and `bytes()`, and over char ranges. A fresh RNG per line, so one line's
// pick doesn't shift the next.
use rand::rngs::{SmallRng, StdRng};
use rand::seq::IteratorRandom;
use rand::SeedableRng;

fn main() {
    let v = vec![10, 20, 30, 40, 50];
    let words = vec!["ab", "cde", "", "f"];
    for s in 0..4u64 {
        let r = || StdRng::seed_from_u64(s);
        println!("{:?}", ('a'..='z').choose(&mut r()));
        println!("{:?}", ('a'..'z').choose(&mut r()));
        println!("{:?}", (0..100).step_by(7).choose(&mut r()));
        println!("{:?}", (0..10).zip(5..30).choose(&mut r()));
        println!("{:?}", vec![1, 2, 3].iter().zip("abcdef".chars()).choose(&mut r()));
        println!("{:?}", (0..3).zip(&v).choose(&mut r()));
        println!("{:?}", "xyz".chars().zip(v.clone()).choose(&mut r()));
        println!("{:?}", words.iter().map(|w| w.len()).zip(1..).choose(&mut r()));
        println!("{:?}", v.iter().step_by(2).zip("héllo".chars().step_by(2)).choose(&mut r()));
        println!("{:?}", (0..5).flat_map(|i| 0..i).choose(&mut r()));
        println!("{:?}", (0..3).flat_map(|i| vec![i; 3]).choose(&mut r()));
        println!("{:?}", vec![vec![1, 2], vec![3]].into_iter().flatten().choose(&mut r()));
        println!("{:?}", words.iter().flat_map(|w| w.chars()).choose(&mut r()));
        println!("{:?}", (0..4).flat_map(|i| (0..i).map(move |j| (i, j))).choose(&mut r()));
        println!("{:?}", vec![Some(1), None, Some(3)].into_iter().flatten().choose(&mut r()));
        println!("{:?}", (0..10).flat_map(|i| vec![i; i % 3]).choose(&mut SmallRng::seed_from_u64(s)));
        println!("{:?}", (0..9).cycle().take(20).choose(&mut r()));
        println!("{:?}", (0..5).filter(|x| x % 2 == 0).cycle().take(7).choose(&mut r()));
        println!("{:?}", v.iter().cycle().skip(3).take(12).choose(&mut r()));
        println!("{:?}", (0..0).cycle().take(3).choose(&mut r()));
        println!("{:?}", "abc".bytes().choose(&mut r()));
        println!("{:?}", "hello".bytes().rev().choose(&mut r()));
    }
}

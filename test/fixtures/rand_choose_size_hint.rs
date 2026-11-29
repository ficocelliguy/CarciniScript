// `IteratorRandom::choose` samples by the iterator's `size_hint`, so a seed gives rand's pick
// only when the hint is Rust's: through `chain`, `skip`, `take`, `map`, `filter` and
// `enumerate`, over ranges, Vecs, `chars()` (a quarter of the bytes left, at least) and `once`.
use rand::rngs::StdRng;
use rand::seq::IteratorRandom;
use rand::SeedableRng;

fn main() {
    let mut rng = StdRng::seed_from_u64(7);
    for _ in 0..3 {
        println!("{:?}", (0..10).chain(20..30).choose(&mut rng));
        println!("{:?}", "hello world".chars().skip(2).choose(&mut rng));
        println!("{:?}", "hello world".chars().take(5).choose(&mut rng));
        println!("{:?}", "héllo wörld".chars().skip(3).choose(&mut rng));
        println!("{:?}", "abc".chars().chain("défgh".chars()).choose(&mut rng));
        println!("{:?}", vec![1, 2, 3].into_iter().chain(4..9).skip(2).choose(&mut rng));
        println!("{:?}", (0..5).map(|x| x * 2).chain(std::iter::once(99)).choose(&mut rng));
        println!("{:?}", (0..40).filter(|x| x % 3 == 0).take(6).choose(&mut rng));
        println!("{:?}", "a long line of text".chars().enumerate().skip(4).take(9).choose(&mut rng));
        let v = vec![7, 8, 9];
        println!("{:?}", (1..3).chain(v.iter().copied()).choose(&mut rng));
        println!("{:?}", "xyz".chars().filter(|c| *c != 'y').choose(&mut rng));
        println!("{:?}", (0..3).skip(5).choose(&mut rng));
        println!("{:?}", std::iter::empty::<u8>().chain(0..0).choose(&mut rng));
    }
}

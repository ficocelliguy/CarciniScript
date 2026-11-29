// `Uniform::new` / `new_inclusive` over integers sample with rand 0.8's own rejection zone
// (`ints_to_reject`), not `gen_range`'s, so a seeded sequence gives rand's numbers.
use rand::distributions::{Distribution, Uniform};
use rand::rngs::{SmallRng, StdRng};
use rand::{Rng, SeedableRng};

fn main() {
    let mut rng = StdRng::seed_from_u64(7);
    let d = Uniform::new_inclusive(-50i32, 50);
    let v: Vec<i32> = (0..12).map(|_| d.sample(&mut rng)).collect();
    println!("{:?}", v);

    let mut rng = StdRng::seed_from_u64(7);
    let d = Uniform::new_inclusive(-50i64, 50);
    let v: Vec<i64> = (0..12).map(|_| d.sample(&mut rng)).collect();
    println!("{:?}", v);

    let mut rng = StdRng::seed_from_u64(7);
    let d = Uniform::new(0u64, 1_000_003);
    let v: Vec<u64> = (0..12).map(|_| d.sample(&mut rng)).collect();
    println!("{:?}", v);

    let mut rng = StdRng::seed_from_u64(7);
    let d = Uniform::new(3usize, 1_000);
    let v: Vec<usize> = (0..12).map(|_| rng.sample(d)).collect();
    println!("{:?}", v);

    let mut rng = SmallRng::seed_from_u64(7);
    let d = Uniform::new(0u8, 200);
    let v: Vec<u8> = d.sample_iter(&mut rng).take(12).collect();
    println!("{:?}", v);

    let mut rng = SmallRng::seed_from_u64(7);
    let d = Uniform::new_inclusive(-1000i16, 1000);
    let v: Vec<i16> = (0..12).map(|_| d.sample(&mut rng)).collect();
    println!("{:?}", v);

    let mut rng = SmallRng::seed_from_u64(9);
    let d = Uniform::new_inclusive(0u32, 4_000_000_000);
    let v: Vec<u32> = (0..12).map(|_| d.sample(&mut rng)).collect();
    println!("{:?}", v);

    // Full range: a plain `gen`.
    let mut rng = SmallRng::seed_from_u64(9);
    let d = Uniform::new_inclusive(i32::MIN, i32::MAX);
    println!("{} {}", d.sample(&mut rng), d.sample(&mut rng));

    // Floats are unchanged.
    let mut rng = StdRng::seed_from_u64(7);
    let d = Uniform::new(0.0f64, 10.0);
    println!("{:.6}", d.sample(&mut rng));
}

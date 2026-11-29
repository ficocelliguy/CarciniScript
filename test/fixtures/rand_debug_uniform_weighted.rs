// `{:?}` of `Uniform`, `WeightedIndex` and `Bernoulli` is rand 0.8's (the sampler's fields), and
// `WeightedIndex` over integer weights samples an integer, as rand does.
use rand::distributions::{Bernoulli, Distribution, Uniform, WeightedIndex};
use rand::rngs::StdRng;
use rand::SeedableRng;

fn main() {
    println!("{:?}", Uniform::new(1, 11));
    println!("{:?}", Uniform::new_inclusive(1u8, 200));
    println!("{:?}", Uniform::new_inclusive(-5i16, 5));
    println!("{:?}", Uniform::new(0usize, 7));
    println!("{:?}", Uniform::new(10u64, 1000));
    println!("{:?}", Uniform::new_inclusive(0i64, 100));
    println!("{:?}", Uniform::new(1.0, 2.5));
    println!("{:?}", Uniform::new_inclusive(0.0f64, 1.0));
    println!("{:?}", Uniform::new(-3.0f32, 7.0));
    println!("{:?}", Uniform::new_inclusive(0.1f32, 0.3));
    println!("{:?}", Bernoulli::new(0.5).unwrap());
    println!("{:?}", Bernoulli::new(1.0).unwrap());
    println!("{:?}", Bernoulli::new(0.0).unwrap());
    println!("{:?}", Bernoulli::new(0.3).unwrap());
    println!("{:?}", Bernoulli::from_ratio(2, 3).unwrap());
    println!("{:?}", WeightedIndex::new([1, 2, 3]).unwrap());
    println!("{:?}", WeightedIndex::new(vec![5u32, 0, 7, 1]).unwrap());
    println!("{:?}", WeightedIndex::new([0.5, 1.5, 2.0]).unwrap());
    println!("{:?}", WeightedIndex::new(&[3usize, 4]).unwrap());

    let mut rng = StdRng::seed_from_u64(42);
    let w = WeightedIndex::new([1, 2, 3, 4]).unwrap();
    let picks: Vec<usize> = (0..20).map(|_| w.sample(&mut rng)).collect();
    println!("{:?}", picks);
    let wf = WeightedIndex::new([0.25, 1.0, 0.5]).unwrap();
    let picks: Vec<usize> = (0..20).map(|_| wf.sample(&mut rng)).collect();
    println!("{:?}", picks);
    let wu = WeightedIndex::new([10u8, 20, 30]).unwrap();
    let picks: Vec<usize> = (0..20).map(|_| wu.sample(&mut rng)).collect();
    println!("{:?}", picks);
    let b = Bernoulli::new(0.3).unwrap();
    let flips: Vec<bool> = (0..20).map(|_| b.sample(&mut rng)).collect();
    println!("{:?}", flips);
    let u = Uniform::new(1.0, 2.5);
    let xs: Vec<f64> = (0..5).map(|_| u.sample(&mut rng)).collect();
    println!("{:?}", xs);
    let u = Uniform::new(0u64, 1000);
    let xs: Vec<u64> = (0..5).map(|_| u.sample(&mut rng)).collect();
    println!("{:?}", xs);
    println!("{:#?}", Uniform::new(2, 9));
    println!("{:#?}", WeightedIndex::new([2.0f32, 1.0]).unwrap());
    println!("{:#?}", Bernoulli::new(0.25).unwrap());
}

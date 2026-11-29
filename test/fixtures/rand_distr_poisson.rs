// rand_distr's Poisson: Knuth's method under λ = 12 and rejection against a Cauchy above,
// at f64 and f32 precision, give rand_distr's own numbers for a seed.
use rand::rngs::StdRng;
use rand::SeedableRng;
use rand_distr::{Distribution, Poisson};

fn main() {
    let mut rng = StdRng::seed_from_u64(7);
    let p = Poisson::new(3.0).unwrap();
    let v: Vec<f64> = (0..10).map(|_| p.sample(&mut rng)).collect();
    println!("{:?}", v);
    let big = Poisson::new(40.0).unwrap();
    let v: Vec<f64> = (0..10).map(|_| big.sample(&mut rng)).collect();
    println!("{:?}", v);
    let huge = Poisson::new(1234.5).unwrap();
    let s: f64 = (0..2000).map(|_| huge.sample(&mut rng)).sum();
    println!("{}", s);
    let pf = Poisson::new(2.5f32).unwrap();
    let v: Vec<f32> = (0..10).map(|_| pf.sample(&mut rng)).collect();
    println!("{:?}", v);
    let bf = Poisson::new(20.0f32).unwrap();
    let v: Vec<f32> = (0..10).map(|_| bf.sample(&mut rng)).collect();
    println!("{:?}", v);
    let small = Poisson::new(0.01).unwrap();
    let s: f64 = (0..1000).map(|_| small.sample(&mut rng)).sum();
    println!("{} {:?}", s, Poisson::new(0.0).is_err());
}

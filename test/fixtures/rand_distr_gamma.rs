// rand_distr's Gamma (Marsaglia and Tsang with the squeeze, `Exp` for a shape of 1, the boost
// below 1) and the distributions built on it (ChiSquared, StudentT) plus Beta (Cheng's BB and
// BC), at f64 and f32 precision, give rand_distr's own numbers for a seed. (An f32
// `powf` / `ln` can be off by an ulp natively, so those lines print rounded.)
use rand::rngs::StdRng;
use rand::SeedableRng;
use rand_distr::{Beta, ChiSquared, Distribution, Gamma, StudentT};

fn main() {
    let mut rng = StdRng::seed_from_u64(11);
    for (shape, scale) in [(2.5, 1.0), (1.0, 3.0), (0.4, 2.0), (30.0, 0.5)] {
        let g = Gamma::new(shape, scale).unwrap();
        let v: Vec<f64> = (0..6).map(|_| g.sample(&mut rng)).collect();
        println!("gamma({}, {}) {:?}", shape, scale, v);
    }
    let gf = Gamma::new(3.5f32, 2.0).unwrap();
    let v: Vec<f32> = (0..6).map(|_| gf.sample(&mut rng)).collect();
    println!("gamma f32 {:?}", v);
    let gs = Gamma::new(0.3f32, 1.0).unwrap();
    let v: Vec<f32> = (0..6).map(|_| gs.sample(&mut rng)).collect();
    println!("gamma small f32 {:.6?}", v);
    let s: f64 = (0..2000).map(|_| Gamma::new(7.0, 1.5).unwrap().sample(&mut rng)).sum();
    println!("gamma sum {}", s);

    for k in [1.0, 4.0, 0.5] {
        let c = ChiSquared::new(k).unwrap();
        let v: Vec<f64> = (0..5).map(|_| c.sample(&mut rng)).collect();
        println!("chi2({}) {:?}", k, v);
    }
    let t = StudentT::new(5.0).unwrap();
    let v: Vec<f64> = (0..5).map(|_| t.sample(&mut rng)).collect();
    println!("t {:?}", v);
    let tf = StudentT::new(1.0f32).unwrap();
    let v: Vec<f32> = (0..5).map(|_| tf.sample(&mut rng)).collect();
    println!("t f32 {:?}", v);

    for (a, b) in [(2.0, 5.0), (5.0, 2.0), (0.5, 0.5), (0.3, 4.0), (3.0, 0.7)] {
        let d = Beta::new(a, b).unwrap();
        let v: Vec<f64> = (0..5).map(|_| d.sample(&mut rng)).collect();
        println!("beta({}, {}) {:?}", a, b, v);
    }
    let bf = Beta::new(2.0f32, 3.0).unwrap();
    let v: Vec<f32> = (0..5).map(|_| bf.sample(&mut rng)).collect();
    println!("beta f32 {:?}", v);
    let bs = Beta::new(0.5f32, 0.8).unwrap();
    let v: Vec<f32> = (0..5).map(|_| bs.sample(&mut rng)).collect();
    println!("beta small f32 {:.6?}", v);
    println!("{:?} {:?}", Gamma::new(0.0, 1.0).is_err(), ChiSquared::new(0.0).is_err());
}

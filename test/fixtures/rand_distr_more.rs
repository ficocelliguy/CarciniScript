// rand_distr's Binomial (BINV under n * p = 10, BTPE above, p flipped past 0.5), Geometric (the
// trivial algorithm from p = 2/3, Bringmann and Friedrich's below), Triangular, Pareto, Cauchy
// and Weibull give rand_distr's own numbers for a seed, at f64 and f32. (A `powf` can be off
// by an ulp natively, as can an f32 `ln` or `tan`, so those lines print rounded.)
use rand::rngs::StdRng;
use rand::SeedableRng;
use rand_distr::{Binomial, Cauchy, Distribution, Geometric, Pareto, Triangular, Weibull};

fn main() {
    let mut rng = StdRng::seed_from_u64(5);
    for (n, p) in [(10u64, 0.3), (40, 0.8), (1000, 0.5), (500, 0.9), (100000, 0.02), (60, 0.25)] {
        let b = Binomial::new(n, p).unwrap();
        let v: Vec<u64> = (0..8).map(|_| b.sample(&mut rng)).collect();
        println!("binomial({}, {}) {:?}", n, p, v);
    }
    let s: u64 = (0..3000).map(|_| Binomial::new(200, 0.35).unwrap().sample(&mut rng)).sum();
    println!("binomial sum {}", s);
    println!("{:?} {:?}", Binomial::new(7, 0.0).unwrap().sample(&mut rng), Binomial::new(7, 1.0).unwrap().sample(&mut rng));

    for p in [0.9, 0.5, 0.1, 0.003, 1.0] {
        let g = Geometric::new(p).unwrap();
        let v: Vec<u64> = (0..8).map(|_| g.sample(&mut rng)).collect();
        println!("geometric({}) {:?}", p, v);
    }
    println!("{}", Geometric::new(1.5).is_err());

    let t = Triangular::new(0.0, 10.0, 2.0).unwrap();
    println!("triangular {:?}", (0..6).map(|_| t.sample(&mut rng)).collect::<Vec<f64>>());
    let tf = Triangular::new(-1.0f32, 3.0, 2.5).unwrap();
    println!("triangular f32 {:?}", (0..6).map(|_| tf.sample(&mut rng)).collect::<Vec<f32>>());

    let p = Pareto::new(2.0, 3.0).unwrap();
    println!("pareto {:.12?}", (0..6).map(|_| p.sample(&mut rng)).collect::<Vec<f64>>());
    let pf = Pareto::new(1.5f32, 0.7).unwrap();
    println!("pareto f32 {:.4?}", (0..6).map(|_| pf.sample(&mut rng)).collect::<Vec<f32>>());

    let c = Cauchy::new(1.0, 2.5).unwrap();
    println!("cauchy {:?}", (0..6).map(|_| c.sample(&mut rng)).collect::<Vec<f64>>());
    let cf = Cauchy::new(0.0f32, 1.0).unwrap();
    println!("cauchy f32 {:.4?}", (0..6).map(|_| cf.sample(&mut rng)).collect::<Vec<f32>>());

    let w = Weibull::new(1.5, 2.0).unwrap();
    println!("weibull {:?}", (0..6).map(|_| w.sample(&mut rng)).collect::<Vec<f64>>());
    let wf = Weibull::new(3.0f32, 0.5).unwrap();
    println!("weibull f32 {:.4?}", (0..6).map(|_| wf.sample(&mut rng)).collect::<Vec<f32>>());
}

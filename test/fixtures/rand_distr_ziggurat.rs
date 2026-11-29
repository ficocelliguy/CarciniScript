// rand_distr's ziggurat: `StandardNormal`, `Normal`, `LogNormal`, `Exp1` and `Exp` give rand's
// own numbers for a seed (f64 and f32), as do `Open01` and `OpenClosed01`.
use rand::distributions::{Open01, OpenClosed01};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rand_distr::{Distribution, Exp, Exp1, LogNormal, Normal, StandardNormal};

fn main() {
    let mut rng = StdRng::seed_from_u64(7);
    let z: Vec<f64> = (0..100000).map(|_| rng.sample(StandardNormal)).collect();
    // The tail (layer 0) is rare; 100000 draws reach it (past 3.654).
    let far = z.iter().filter(|x| x.abs() > 3.654).count();
    println!("{:?} {:?} far {}", &z[..4], z.iter().sum::<f64>(), far);
    let zf: f32 = StandardNormal.sample(&mut rng);
    println!("{}", zf);

    let n = Normal::new(10.0, 2.5).unwrap();
    let ns: Vec<f64> = n.sample_iter(&mut rng).take(5).collect();
    println!("{:?}", ns);
    let nf = Normal::new(1.0f32, 0.5).unwrap();
    println!("{} {}", nf.sample(&mut rng), nf.sample(&mut rng));
    let ln = LogNormal::new(0.0, 1.0).unwrap();
    println!("{} {}", ln.sample(&mut rng), ln.sample(&mut rng));

    let e: Vec<f64> = (0..20000).map(|_| rng.sample(Exp1)).collect();
    let far = e.iter().filter(|x| **x > 7.69).count();
    println!("{:?} {:?} far {}", &e[..4], e.iter().sum::<f64>(), far);
    let ef: f32 = rng.sample(Exp1);
    println!("{}", ef);
    let ex = Exp::new(3.0).unwrap();
    println!("{} {}", ex.sample(&mut rng), ex.sample(&mut rng));
    let exf = Exp::new(0.7f32).unwrap();
    println!("{} {}", exf.sample(&mut rng), exf.sample(&mut rng));

    let o: f64 = rng.sample(Open01);
    let of: f32 = rng.sample(Open01);
    let c: f64 = rng.sample(OpenClosed01);
    let cf: f32 = rng.sample(OpenClosed01);
    println!("{} {} {} {}", o, of, c, cf);
}

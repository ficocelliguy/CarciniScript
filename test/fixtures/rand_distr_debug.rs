// `{:?}` of the bundled rand distributions: rand's names and fields.
use rand::distributions::{Alphanumeric, Bernoulli, Standard};
use rand_distr::{
    Beta, Binomial, Cauchy, ChiSquared, Exp, Exp1, Gamma, Geometric, LogNormal, Normal, NormalError, Pareto, Poisson,
    StandardNormal, StudentT, Triangular, Weibull,
};

fn main() {
    println!("{:?} {:?} {:?} {:?}", Standard, StandardNormal, Exp1, Alphanumeric);
    println!("{:?}", Bernoulli::new(2.0));
    println!("{:?}", Normal::new(1.0, 2.0).unwrap());
    let bad = Normal::new(1.0, f64::NAN).map_err(|e: NormalError| e);
    println!("{:?}", bad);
    println!("{:?}", LogNormal::new(1.0, 2.0).unwrap());
    println!("{:?}", Exp::new(1.5).unwrap());
    println!("{:?}", Exp::new(1.5f32).unwrap());
    println!("{:?}", Poisson::new(2.0).unwrap());
    println!("{:?}", Poisson::new(20.0f32).unwrap());
    println!("{:?}", Binomial::new(10, 0.3).unwrap());
    println!("{:?}", Gamma::new(2.0, 3.0).unwrap());
    println!("{:?}", Gamma::new(1.0, 3.0).unwrap());
    println!("{:?}", Gamma::new(0.5f32, 3.0).unwrap());
    println!("{:?}", Beta::new(2.0, 3.0).unwrap());
    println!("{:?}", Beta::new(0.5, 0.7).unwrap());
    println!("{:?}", Beta::new(3.0, 0.7f32).unwrap());
    println!("{:?}", ChiSquared::new(1.0).unwrap());
    println!("{:?}", ChiSquared::new(4.0).unwrap());
    println!("{:?}", StudentT::new(3.0).unwrap());
    println!("{:?}", Triangular::new(0.0, 10.0, 4.0).unwrap());
    println!("{:?}", Pareto::new(1.0, 2.0).unwrap());
    println!("{:?}", Cauchy::new(1.0, 2.0).unwrap());
    println!("{:?}", Weibull::new(1.0, 2.0).unwrap());
    println!("{:?}", Geometric::new(0.25).unwrap());
    println!("{:#?}", Gamma::new(0.5, 1.0).unwrap());
}

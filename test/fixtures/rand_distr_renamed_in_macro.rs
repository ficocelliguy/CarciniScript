// A bundled crate's renamed type in a closure's annotation inside `println!`.
use rand_distr::{Normal, NormalError, Exp, ExpError};

fn main() {
    println!("{:?}", Normal::new(1.0, f64::NAN).map_err(|e: NormalError| e));
    println!("{:?}", Exp::new(-1.0).map_err(|e: ExpError| e.to_string()).is_err());
    println!("{}", Normal::new(0.0, 1.0).map(|n: Normal<f64>| n.mean()).unwrap_or(-1.0));
    let ok = Normal::new(2.0, 0.5).map_err(|e: NormalError| e);
    println!("{:?}", ok.map(|n| n.std_dev()));
}

// Renamed re-exports (`pub use area::Error as AreaError;`) reach the loading file through a
// glob import of the module, `use geo::*`, beside its other items.
mod geo;
use geo::*;

fn main() {
    let e: AreaError = AreaError::Neg;
    let s = Sq { side: 3 };
    println!("{:?} {} {}", e, area(2), s.side);
    match check(-1) {
        Err(AreaError::Neg) => println!("negative"),
        Ok(v) => println!("{}", v),
    }
}

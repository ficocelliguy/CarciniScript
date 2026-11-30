// `try_into()` to an array checks the length a closure's written parameter type gives:
// `.map(|a: [u8; 2]| ..)`, `.ok().map(..)`, `.and_then(..)`, `.is_ok_and(..)`, `.is_some_and(..)`.
use std::convert::TryInto;
fn main() {
    let ws: Vec<&[u8]> = vec![&[1, 2], &[1, 2, 3]];
    for w in &ws {
        let f = w.to_vec();
        let a = (*w).try_into().map(|a: [u8; 2]| a[0] + a[1]);
        let b = (*w).try_into().ok().map(|a: [u8; 2]| a.len());
        let c = (*w).try_into().and_then(|a: [u8; 2]| Ok::<u8, std::array::TryFromSliceError>(a[1]));
        let d = f.clone().try_into().map(|a: [u8; 3]| a[2]);
        let e = (*w).try_into().is_ok_and(|a: [u8; 3]| a[0] == 1);
        let g = (*w).try_into().ok().is_some_and(|a: [u8; 2]| a[0] == 1);
        println!("{:?} {:?} {:?} {:?} {} {}", a.is_ok(), b, c.is_ok(), d.ok(), e, g);
    }
}

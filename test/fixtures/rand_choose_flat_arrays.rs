// rand's `iter.choose` through `flat_map` / `flatten` to fixed-size arrays, whose `size_hint` counts
// the items still to come by the arrays' length.
use rand::rngs::StdRng;
use rand::seq::IteratorRandom;
use rand::SeedableRng;

fn main() {
    let rows = vec![[1, 2], [3, 4], [5, 6], [7, 8]];
    let grid = [[1, 2, 3], [4, 5, 6]];
    for seed in 0..6u64 {
        let a = (0..10).flat_map(|i| [i, i + 100]).choose(&mut StdRng::seed_from_u64(seed));
        let b = (0..7).map(|i| [i; 3]).flatten().choose(&mut StdRng::seed_from_u64(seed));
        let c = rows.iter().flatten().choose(&mut StdRng::seed_from_u64(seed));
        let d = grid.iter().flatten().choose(&mut StdRng::seed_from_u64(seed));
        let e = rows.iter().copied().flatten().choose(&mut StdRng::seed_from_u64(seed));
        let f = (0..5).flat_map(|i| {
            let x = i * 2;
            [x, x + 1, x + 2, x + 3]
        }).choose(&mut StdRng::seed_from_u64(seed));
        let g = (0..0).flat_map(|i| [i, i]).choose(&mut StdRng::seed_from_u64(seed));
        let h = (0..9).filter(|i| i % 2 == 0).flat_map(|i| [i, -i]).choose(&mut StdRng::seed_from_u64(seed));
        let k = (0..4).flat_map(|i| [i; 5]).skip(3).choose(&mut StdRng::seed_from_u64(seed));
        println!("{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", a, b, c, d, e, f, g, h, k);
    }
}

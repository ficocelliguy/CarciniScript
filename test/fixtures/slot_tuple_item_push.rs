// A whole item of a `Vec<(usize, &mut i32)>` collected from `iter_mut()`, pushed into a local
// Vec or passed inside a `vec![..]`: the item goes whole, so writes through it reach the
// original numbers.
fn bump_all(v: Vec<&mut (usize, &mut i32)>) {
    for t in v {
        *t.1 += 5 * (t.0 as i32 + 1);
    }
}

fn main() {
    let mut nums = vec![1, 2, 3];
    {
        let mut rs: Vec<(usize, &mut i32)> = nums.iter_mut().enumerate().collect();
        let mut picked = Vec::new();
        picked.push(&mut rs[2]);
        *picked[0].1 += 10;
        for t in picked.iter_mut() {
            *t.1 *= 2;
        }
        println!("{}", picked.len());
        bump_all(vec![&mut rs[1]]);
        println!("{:?}", rs);
    }
    println!("{:?}", nums);
}

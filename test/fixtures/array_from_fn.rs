const N: usize = 4;

struct Grid {
    cells: [[u8; 3]; 2],
    row: [i32; N],
}

fn ret() -> [u32; 3] {
    std::array::from_fn(|i| i as u32 * 10)
}

fn take(a: [i64; 2]) -> i64 {
    a[0] + a[1]
}

fn generic<const M: usize>() -> [usize; M] {
    std::array::from_fn(|i| i + 100)
}

fn generic_turbofish<const M: usize>() -> Vec<u8> {
    std::array::from_fn::<u8, M, _>(|i| i as u8).to_vec()
}

fn make_closure() -> impl FnMut(usize) -> u8 {
    println!("made once");
    |i| i as u8 * 2
}

fn main() {
    let a: [usize; 5] = std::array::from_fn(|i| i * i);
    println!("{:?}", a);
    let b = core::array::from_fn::<u8, 3, _>(|i| i as u8 + 1);
    println!("{:?}", b);
    let s: [String; 2] = std::array::from_fn(|i| format!("s{}", i));
    println!("{:?}", s);
    use std::array;
    let c: [[i32; 2]; 2] = array::from_fn(|i| array::from_fn(|j| (i * 2 + j) as i32));
    println!("{:?}", c);

    // A named const in the annotation and in the turbofish.
    let d: [usize; N] = std::array::from_fn(|i| i);
    let e = std::array::from_fn::<_, N, _>(|i| i * 2);
    println!("{:?} {:?}", d, e);
    // A function's return, struct fields (nested too), a parameter (also inside `println!`).
    println!("{:?}", ret());
    let g = Grid {
        cells: std::array::from_fn(|r| std::array::from_fn(|c| (r * 3 + c) as u8)),
        row: std::array::from_fn(|i| i as i32),
    };
    println!("{:?} {:?}", g.cells, g.row);
    let t = take(std::array::from_fn(|i| i as i64 + 1));
    println!("{} {}", t, take(std::array::from_fn(|i| i as i64 * 3)));
    // A const parameter's length.
    println!("{:?} {:?}", generic::<3>(), generic_turbofish::<2>());
    // The pattern it's destructured by; an array local it's assigned to.
    let [x, y, z] = std::array::from_fn(|i| i * 7);
    println!("{} {} {}", x, y, z);
    let mut m = [0u8; 4];
    println!("{:?}", m);
    m = std::array::from_fn(|i| i as u8);
    println!("{:?}", m);
    // A closure from a call: made once, then called per index.
    let h: [u8; 3] = std::array::from_fn(make_closure());
    println!("{:?}", h);
    let patt: [&str; 3] = ["r", "g", "b"];
    let p: [&str; 3] = std::array::from_fn(|i| patt[2 - i]);
    println!("{:?}", p);
}

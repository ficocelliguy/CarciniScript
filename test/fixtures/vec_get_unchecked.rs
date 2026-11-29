// `get_unchecked` / `get_unchecked_mut` on Vecs, arrays and slices: plain (checked) indexing.
fn sum(xs: &[u32]) -> u32 {
    let mut s = 0;
    for i in 0..xs.len() {
        s += unsafe { *xs.get_unchecked(i) };
    }
    s
}

struct Grid {
    cells: Vec<i32>,
}

impl Grid {
    fn bump(&mut self, i: usize) {
        unsafe {
            *self.cells.get_unchecked_mut(i) += 10;
        }
    }
}

fn main() {
    let v = vec![1u32, 2, 3, 4];
    println!("{}", sum(&v));
    let first = unsafe { v.get_unchecked(0) };
    println!("{first}");
    let mid = unsafe { v.get_unchecked(1..3) };
    println!("{:?}", mid);

    let mut a = [10, 20, 30];
    unsafe {
        *a.get_unchecked_mut(2) = 33;
        let r = a.get_unchecked_mut(0);
        *r += 1;
    }
    println!("{:?}", a);

    let mut g = Grid { cells: vec![0; 3] };
    g.bump(1);
    g.bump(1);
    println!("{:?}", g.cells);

    let words = vec![String::from("a"), String::from("b")];
    let w = unsafe { words.get_unchecked(1) };
    println!("{}", w.len() + w.as_str().len());
}

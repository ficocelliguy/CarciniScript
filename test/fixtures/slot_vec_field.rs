// A struct field written `Vec<(u8, &'a mut i32)>` (or `Vec<&'a mut i32>`) holds slots, as a
// local Vec written so does: writes through its items reach the places they borrow, whether
// the Vec came from a literal, `push` / `insert`, a local or the struct's own methods.
#[derive(Debug)]
struct V<'a> {
    v: Vec<(u8, &'a mut i32)>,
}

impl<'a> V<'a> {
    fn new() -> V<'a> {
        V { v: Vec::new() }
    }
    fn add(&mut self, t: u8, r: &'a mut i32) {
        self.v.push((t, r));
    }
    fn first(&mut self) -> &mut i32 {
        self.v[0].1
    }
    fn bump(&mut self) {
        for t in self.v.iter_mut() {
            *t.1 += 100;
        }
    }
    fn total(&self) -> i32 {
        self.v.iter().map(|t| *t.1).sum()
    }
}

struct R<'a>(Vec<&'a mut i32>);

fn main() {
    let (mut x, mut y) = (1, 2);
    {
        let mut s = V { v: vec![(1, &mut x)] };
        *s.v[0].1 += 10;
        s.v.push((2, &mut y));
        *s.v[1].1 *= 3;
        println!("{:?} {}", s, s.total());
        s.bump();
        println!("{} {}", s.v.len(), s.total());
        for (tag, r) in s.v.iter_mut() {
            **r += *tag as i32;
        }
    }
    println!("{} {}", x, y);

    let mut a = 5;
    {
        let mut r = R(vec![&mut a]);
        *r.0[0] += 1;
        for p in r.0.iter_mut() {
            **p *= 2;
        }
    }
    println!("{}", a);

    let (mut p, mut q, mut z) = (1, 2, 3);
    {
        let lv = vec![(1u8, &mut p)];
        let mut s = V { v: lv };
        *s.v[0].1 += 10;
        let mut lw: Vec<(u8, &mut i32)> = Vec::new();
        lw.push((1, &mut q));
        lw.insert(0, (2, &mut z));
        *lw[0].1 += 20;
        let mut t = V { v: lw };
        *t.v[1].1 += 30;
        println!("{:?}", s);
    }
    println!("{} {} {}", p, q, z);

    let mut m = 3;
    {
        let mut s = V::new();
        s.add(7, &mut m);
        *s.first() += 5;
        let n: Vec<u8> = s.v.iter().map(|t| t.0).collect();
        println!("{:?} {}", n, s.v.iter().any(|t| *t.1 > 5));
    }
    println!("{}", m);
}

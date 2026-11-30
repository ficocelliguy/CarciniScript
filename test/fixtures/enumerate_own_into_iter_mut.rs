// `.enumerate()` over `(&mut s).into_iter()` of your `impl IntoIterator for &'a mut S`: the
// items are `&mut`s into `s` (numbers, structs, strings), and writes through them reach it. Also
// `v.iter_mut().enumerate()` items bound whole (`for e in ..`, then `*e.1 += 1`).
struct S {
    v: Vec<u8>,
}
impl<'a> IntoIterator for &'a mut S {
    type Item = &'a mut u8;
    type IntoIter = std::slice::IterMut<'a, u8>;
    fn into_iter(self) -> Self::IntoIter {
        self.v.iter_mut()
    }
}

#[derive(Debug)]
struct P {
    x: i32,
    name: String,
}
struct Ps {
    ps: Vec<P>,
}
impl<'a> IntoIterator for &'a mut Ps {
    type Item = &'a mut P;
    type IntoIter = std::slice::IterMut<'a, P>;
    fn into_iter(self) -> Self::IntoIter {
        self.ps.iter_mut()
    }
}

struct Words {
    w: Vec<String>,
}
impl<'a> IntoIterator for &'a mut Words {
    type Item = &'a mut String;
    type IntoIter = std::slice::IterMut<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.w.iter_mut()
    }
}

fn main() {
    let mut s = S { v: vec![1, 2, 3] };
    for (i, x) in (&mut s).into_iter().enumerate() {
        *x += i as u8;
    }
    println!("{:?}", s.v);

    let mut ps = Ps { ps: vec![P { x: 1, name: "a".into() }, P { x: 2, name: "b".into() }] };
    for (i, p) in (&mut ps).into_iter().enumerate() {
        p.x *= 10 + i as i32;
        p.name.push_str(&i.to_string());
    }
    println!("{:?}", ps.ps);

    let mut w = Words { w: vec!["x".into(), "y".into()] };
    for (i, s) in (&mut w).into_iter().enumerate().skip(1) {
        s.push(char::from(b'0' + i as u8));
    }
    println!("{:?}", w.w);

    let mut v = vec![1u8, 2];
    for e in v.iter_mut().enumerate() {
        *e.1 += e.0 as u8;
        println!("{:?}", e);
    }
    let mut names = vec![String::from("a"), String::from("b")];
    for e in names.iter_mut().enumerate() {
        e.1.push('!');
    }
    println!("{:?} {:?}", v, names);
}

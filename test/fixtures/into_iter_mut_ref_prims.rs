// `for x in &mut s` over your `impl IntoIterator for &'a mut S` whose items are `&mut` numbers
// or strings: the items write through to the struct's Vec.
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

struct Names {
    all: Vec<String>,
}

impl<'a> IntoIterator for &'a mut Names {
    type Item = &'a mut String;
    type IntoIter = std::slice::IterMut<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.all.iter_mut()
    }
}

fn main() {
    let mut s = S { v: vec![1, 2] };
    for x in &mut s {
        *x += 1;
    }
    println!("{:?}", s.v);
    for x in (&mut s).into_iter() {
        *x *= 2;
    }
    println!("{:?}", s.v);
    let mut n = Names { all: vec!["a".to_string(), "b".to_string()] };
    for name in &mut n {
        name.push('!');
    }
    println!("{:?}", n.all);
}

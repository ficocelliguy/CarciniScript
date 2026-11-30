// Bindings that hold a `&mut` are written through without `mut`: the by-value `self` of an
// `impl IntoIterator for &'a mut S`, and the `&mut`s a tuple pattern binds from an `if` /
// `match` whose branches are tuples of them.
#[derive(Debug)]
struct P {
    n: i32,
}
struct S {
    v: Vec<P>,
}
impl S {
    fn items_mut(&mut self) -> std::slice::IterMut<'_, P> {
        self.v.iter_mut()
    }
}
impl<'a> IntoIterator for &'a mut S {
    type Item = &'a mut P;
    type IntoIter = std::slice::IterMut<'a, P>;
    fn into_iter(self) -> Self::IntoIter {
        self.items_mut()
    }
}

fn main() {
    let mut s = S { v: vec![P { n: 1 }, P { n: 2 }] };
    for p in &mut s {
        p.n += 10;
    }
    println!("{:?}", s.v);

    let mut ita = vec![1, 2].into_iter();
    let mut itb = vec![5, 6].into_iter();
    let (mut a, mut b) = (0, 0);
    for k in 0..5 {
        let (it, aorb) = if k % 2 == 0 { (&mut ita, &mut a) } else { (&mut itb, &mut b) };
        match it.next() {
            Some(v) => *aorb += v,
            None => break,
        }
    }
    let mut left = vec![P { n: 0 }];
    let mut right = vec![P { n: 0 }];
    for k in 0..3 {
        let (side, other) = match k % 2 {
            0 => (&mut left, &mut right),
            _ => (&mut right, &mut left),
        };
        side.push(P { n: k });
        other[0].n += 1;
    }
    println!("{} {} {:?} {:?}", a, b, left, right);
}

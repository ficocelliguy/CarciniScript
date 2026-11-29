// A `Vec<&mut i32>` parameter of a trait method holds slots: called on the type, through
// `T: Tr`, through `dyn Tr` and by path, in an impl and in a default method.
trait Tr {
    fn take(&self, v: Vec<&mut i32>);
    fn twice(&self, v: Vec<&mut i32>) {
        for r in v {
            *r *= 2;
        }
    }
}

struct S(i32);
impl Tr for S {
    fn take(&self, v: Vec<&mut i32>) {
        for r in v {
            *r += self.0;
        }
    }
}

fn via<T: Tr>(t: &T, a: &mut i32, b: &mut i32) {
    t.take(vec![a, b]);
}

fn main() {
    let (mut a, mut b) = (1, 2);
    S(5).take(vec![&mut a, &mut b]);
    println!("{} {}", a, b);
    let d: &dyn Tr = &S(10);
    d.take(vec![&mut a]);
    println!("{} {}", a, b);
    via(&S(100), &mut a, &mut b);
    println!("{} {}", a, b);
    S(0).twice(vec![&mut a, &mut b]);
    println!("{} {}", a, b);
    let mut w = vec![1, 2, 3];
    S(1).take(w.iter_mut().collect());
    println!("{:?}", w);
}

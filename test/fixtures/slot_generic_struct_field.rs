// A `&mut` to a number, string or bool in a generic struct's field (`g: T`), built by a literal
// in a local: writes through it reach the place, and the binding needn't be `mut`.
#[derive(Debug)]
struct G<T> {
    g: T,
    n: u8,
}

#[derive(Debug)]
struct Two<A, B> {
    a: A,
    b: B,
}

fn main() {
    let mut y = 1;
    {
        let g = G { g: (1u8, &mut y), n: 7 };
        *g.g.1 += 10;
        println!("{:?} {}", g, g.n);
        let t = g.g;
        *t.1 += 100;
    }
    println!("{}", y);

    let mut w = 3;
    {
        let gw = G { g: &mut w, n: 0 };
        *gw.g += 4;
        println!("{:?}", gw);
    }
    println!("{}", w);

    let mut s = String::from("a");
    let mut on = false;
    {
        let two = Two { a: &mut s, b: (0, &mut on) };
        two.a.push('b');
        *two.b.1 = true;
        println!("{:?} {}", two, two.b.0);
    }
    println!("{} {}", s, on);
}

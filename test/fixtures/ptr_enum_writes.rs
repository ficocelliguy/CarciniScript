// Writes through a raw pointer to an enum change the variant in place: every other pointer and
// the box see the new variant (and its methods).
#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Dot,
    Circle(f64),
    Rect { w: u32, h: u32 },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Dot => 0.0,
            Shape::Circle(r) => 3.0 * r * r,
            Shape::Rect { w, h } => (*w * *h) as f64,
        }
    }
}

struct Holder {
    shape: Shape,
    tag: u8,
}

fn main() {
    let p = Box::into_raw(Box::new(Shape::Dot));
    let q = p as *const Shape;
    unsafe {
        *p = Shape::Circle(2.0);
        println!("{:?} {}", *q, (*q).area());
        *p = Shape::Rect { w: 3, h: 4 };
        println!("{:?} {}", &*q, (*q).area());
        let back = Box::from_raw(p);
        println!("{:?} {}", back, back.area());
    }

    let mut h = Holder { shape: Shape::Circle(1.0), tag: 7 };
    let ph = &mut h as *mut Holder;
    let ps = &mut h.shape as *mut Shape;
    unsafe {
        *ps = Shape::Dot;
        (*ph).tag += 1;
        println!("{:?} {}", (*ph).shape, (*ph).tag);
        (*ph).shape = Shape::Rect { w: 1, h: 2 };
        println!("{:?}", *ps);
        let old = ps.read();
        ps.write(Shape::Circle(0.5));
        println!("{:?} {:?} {}", old, h.shape, old == Shape::Rect { w: 1, h: 2 });
    }

    let mut shapes = vec![Shape::Dot, Shape::Circle(1.5)];
    let first = &mut shapes[0] as *mut Shape;
    unsafe {
        *first = Shape::Rect { w: 5, h: 5 };
        println!("{} {:?}", (*first).area(), shapes);
        if let Some(s) = first.as_mut() {
            *s = Shape::Dot;
        }
        println!("{:?} {:?}", first.as_ref(), shapes[0]);
    }
}

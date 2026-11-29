// `std::cell::UnsafeCell`: interior mutability through `get()`'s raw pointer, read and written
// through `*`, reborrowed as `&mut T` (returned, bound, passed on), for numbers, strings, Vecs
// and structs; `get_mut`, `into_inner` and `{:?}`.
use std::cell::UnsafeCell;

struct Stack {
    items: UnsafeCell<Vec<i32>>,
    top: UnsafeCell<usize>,
    name: UnsafeCell<String>,
}

impl Stack {
    fn push(&self, v: i32) {
        unsafe {
            (*self.items.get()).push(v);
            *self.top.get() += 1;
        }
    }
    fn items_mut(&self) -> &mut Vec<i32> {
        unsafe { &mut *self.items.get() }
    }
    fn top_mut(&self) -> &mut usize {
        unsafe { &mut *self.top.get() }
    }
    fn rename(&self, s: &str) {
        unsafe {
            *self.name.get() = s.to_string();
        }
    }
    fn top(&self) -> usize {
        unsafe { *self.top.get() }
    }
}

fn bump(x: &mut i32) {
    *x += 100;
}

struct P {
    x: i32,
}

fn main() {
    let s = Stack {
        items: UnsafeCell::new(vec![]),
        top: UnsafeCell::new(0),
        name: UnsafeCell::new(String::new()),
    };
    s.push(1);
    s.push(2);
    s.items_mut().push(9);
    *s.top_mut() += 10;
    s.rename("st");
    let p = s.top.get();
    unsafe {
        *p *= 2;
    }
    let q = s.items.get();
    unsafe {
        (&mut *q).reverse();
        *s.items.get() = vec![(&*q)[0], (&*q)[2]];
    }
    println!("{:?} {} {}", unsafe { &*s.items.get() }, s.top(), s.name.into_inner());

    let c = UnsafeCell::new(1);
    let r = unsafe { &mut *c.get() };
    *r += 1;
    bump(unsafe { &mut *c.get() });
    let ps = UnsafeCell::new(P { x: 1 });
    let px = unsafe { &mut *ps.get() };
    px.x += 5;
    unsafe {
        (*ps.get()).x *= 2;
    }
    println!("{} {}", unsafe { *c.get() }, ps.into_inner().x);

    let mut m = UnsafeCell::new(String::from("hi"));
    m.get_mut().push('!');
    let mut n = UnsafeCell::new(1u8);
    *n.get_mut() += 1;
    println!("{} {} {:?}", m.into_inner(), n.into_inner(), UnsafeCell::new(5));
}

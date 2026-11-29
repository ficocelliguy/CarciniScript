// `&mut *self.p` returned from a method, `&mut *p` from a function, and a pointer field passed
// to a `*mut T` parameter.
struct S {
    p: *mut i32,
    s: *mut String,
}

impl S {
    fn p_mut(&self) -> &mut i32 {
        unsafe { &mut *self.p }
    }
    fn s_mut(&mut self) -> &mut String {
        unsafe { &mut *(self.s) }
    }
}

fn deref<'a>(p: *mut i32) -> &'a mut i32 {
    unsafe { &mut *p }
}

fn bump(p: *mut i32) {
    unsafe { *p += 1 }
}

fn main() {
    let mut v = 3;
    let mut t = String::from("a");
    let mut s = S { p: &mut v, s: &mut t };
    *s.p_mut() *= 7;
    s.s_mut().push('b');
    let r = s.p_mut();
    *r += 1;
    println!("{}", *s.p_mut());
    let q = deref(s.p);
    *q += 100;
    bump(s.p);
    let mut w = 5;
    *deref(&mut w) -= 1;
    println!("{} {} {}", v, t, w);
}

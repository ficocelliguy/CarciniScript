// `read_volatile` / `read_unaligned` are `read`, and `write_volatile` / `write_unaligned` are
// `write`, as functions and as methods: libm's `force_eval!`, locals, and buffer pointers.
use std::ptr;

macro_rules! force_eval {
    ($e:expr) => {
        unsafe { ::core::ptr::read_volatile(&$e) }
    };
}

fn scale(x: f64) -> f64 {
    let y = x * 2.0;
    force_eval!(y + 1.0);
    let z: f64 = force_eval!(y);
    z
}

fn main() {
    println!("{}", scale(1.5));

    let mut a = 7i32;
    let p = &mut a as *mut i32;
    unsafe {
        println!("{}", ptr::read_volatile(p));
        println!("{}", p.read_volatile());
        println!("{}", ptr::read_unaligned(p));
        println!("{}", p.read_unaligned());
        ptr::write_volatile(p, 9);
        println!("{}", a);
        p.write_unaligned(11);
        println!("{}", *p);
        ptr::write_unaligned(p, 12);
        p.write_volatile(p.read_volatile() + 1);
    }
    println!("{}", a);

    let mut v = vec![1u8, 2, 3, 4];
    let q = v.as_mut_ptr();
    unsafe {
        q.add(2).write_volatile(30);
        let b = q.add(1).read_unaligned();
        ptr::write_unaligned(q.add(3), b + 38);
        println!("{}", ptr::read_volatile(q.add(3)));
    }
    println!("{:?}", v);

    let s = String::from("hi");
    let sp = &s as *const String;
    let t = unsafe { sp.read_volatile() };
    println!("{t}");
    std::mem::forget(t);

    // Casts to the same pointee are the pointer itself.
    let mut n = 3u32;
    let pn = &mut n as *mut u32;
    let cp = pn.cast_const();
    let mp = cp.cast_mut();
    let same = mp.cast::<u32>();
    unsafe {
        same.write(same.read() + 1);
        println!("{} {}", *cp, n == 4);
    }
    let w = vec![5i64, 6, 7];
    let wp = w.as_ptr().cast::<i64>();
    println!("{}", unsafe { *wp.add(2) });
}

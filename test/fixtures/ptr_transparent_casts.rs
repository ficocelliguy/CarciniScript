// Casts between pointers to a transparent wrapper and to what it wraps: anyhow's formatting
// buffer of `MaybeUninit<u8>`, a `#[repr(transparent)]` newtype buffer walked as `*const u32`,
// `UnsafeCell<i32>` as `*mut i32`, and `String::as_ptr` read back with `from_raw_parts`.
use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::ptr;
use std::slice;
use std::str;

struct Buf {
    bytes: [MaybeUninit<u8>; 40],
    written: usize,
}

impl Buf {
    fn new() -> Self {
        Buf { bytes: [MaybeUninit::uninit(); 40], written: 0 }
    }

    fn push_str(&mut self, s: &str) {
        let n = self.written;
        unsafe {
            ptr::copy_nonoverlapping(s.as_ptr(), self.bytes.as_mut_ptr().add(n).cast::<u8>(), s.len());
        }
        self.written += s.len();
    }

    fn as_str(&self) -> &str {
        unsafe {
            let bytes = slice::from_raw_parts(self.bytes.as_ptr().cast::<u8>(), self.written);
            str::from_utf8_unchecked(bytes)
        }
    }
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
struct Wrapper(u32);

#[repr(transparent)]
#[derive(Debug)]
struct Meters {
    value: f64,
}

fn total(p: *const u32, n: usize) -> u32 {
    let mut t = 0;
    for i in 0..n {
        t += unsafe { *p.add(i) };
    }
    t
}

fn main() {
    let mut b = Buf::new();
    b.push_str("hello");
    b.push_str(", ");
    b.push_str("world");
    println!("{:?} {}", b.as_str(), b.written);

    let mut ws = vec![Wrapper(1), Wrapper(20), Wrapper(300)];
    println!("{}", total(ws.as_ptr().cast::<u32>(), ws.len()));
    unsafe {
        let p = ws.as_mut_ptr() as *mut u32;
        *p.add(1) += 5;
        p.add(2).write(7);
        let back = p.add(1).cast::<Wrapper>();
        println!("{:?}", *back);
    }
    println!("{:?}", ws);

    let mut m = Meters { value: 1.5 };
    let pm = &mut m as *mut Meters as *mut f64;
    unsafe { *pm *= 4.0 };
    println!("{:?}", m);

    let cell = UnsafeCell::new(10i32);
    let raw = &cell as *const UnsafeCell<i32> as *mut i32;
    unsafe {
        *raw += 1;
        *cell.get() *= 3;
    }
    println!("{}", cell.into_inner());

    let s = String::from("héllo");
    let p = s.as_ptr();
    let tail = unsafe { str::from_utf8_unchecked(slice::from_raw_parts(p.add(3), 3)) };
    println!("{} {}", unsafe { *p }, tail);
}

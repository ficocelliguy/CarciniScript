// `addr_of!` / `addr_of_mut!` and `&raw const` / `&raw mut`: raw pointers to locals, fields and
// elements without a reference in between, read and written through.
use std::ptr::{self, addr_of, addr_of_mut};

struct Counter {
    count: u32,
    name: String,
}

fn main() {
    let x = 5i32;
    let px = addr_of!(x);
    println!("{}", unsafe { *px });

    let mut y = 1i64;
    let py = addr_of_mut!(y);
    unsafe {
        *py += 10;
        py.write(py.read() * 2);
    }
    println!("{y}");

    let mut s = Counter { count: 3, name: String::from("c") };
    let pc = addr_of_mut!(s.count);
    unsafe {
        *pc += 4;
        *pc *= 2;
    }
    let pn = ptr::addr_of!(s.name);
    println!("{} {}", s.count, unsafe { &*pn });

    let mut v = vec![10, 20, 30, 40];
    let pe = &raw mut v[2];
    unsafe {
        *pe += 3;
        *pe.add(1) = 41;
        println!("{}", *pe.sub(1));
    }
    println!("{:?}", v);

    let r = &raw const y;
    let mut z = 0u8;
    let pz = &raw mut z;
    unsafe {
        *pz = 200;
        println!("{} {}", *r, *pz);
    }
    println!("{z}");
}

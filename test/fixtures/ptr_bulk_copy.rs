// `ptr::copy` (overlapping, memmove), `copy_nonoverlapping`, the `copy_to` / `copy_from`
// methods, and `write_bytes` zeroing, over numbers and structs.
use std::ptr;

#[derive(Debug, Clone, Copy, PartialEq)]
struct P {
    x: i32,
    y: i32,
}

fn main() {
    // Shift right by two within one buffer: the regions overlap.
    let mut v = vec![1, 2, 3, 4, 5, 6, 7, 8];
    unsafe {
        let p = v.as_mut_ptr();
        ptr::copy(p, p.add(2), 5);
    }
    println!("{:?}", v);
    // And left by one.
    unsafe {
        let p = v.as_mut_ptr();
        ptr::copy(p.add(1), p, 7);
    }
    println!("{:?}", v);

    let src = [10u8, 20, 30, 40];
    let mut dst = [0u8; 6];
    unsafe {
        ptr::copy_nonoverlapping(src.as_ptr(), dst.as_mut_ptr().add(1), src.len());
    }
    println!("{:?}", dst);
    unsafe {
        src.as_ptr().add(2).copy_to(dst.as_mut_ptr(), 2);
        dst.as_mut_ptr().add(4).copy_from(src.as_ptr(), 2);
    }
    println!("{:?}", dst);

    let mut pts = vec![P { x: 1, y: 2 }, P { x: 3, y: 4 }, P { x: 5, y: 6 }];
    let mut out = vec![P { x: 0, y: 0 }; 3];
    unsafe {
        ptr::copy_nonoverlapping(pts.as_ptr(), out.as_mut_ptr(), 3);
    }
    // The copies are separate values.
    pts[0].x = 100;
    out[1].y = -4;
    println!("{:?}", pts);
    println!("{:?}", out);
    unsafe {
        let p = pts.as_mut_ptr();
        ptr::copy(p, p.add(1), 2);
    }
    pts[2].x += 1;
    println!("{:?}", pts);

    let mut words = vec![0u32; 5];
    for (i, w) in words.iter_mut().enumerate() {
        *w = (i as u32 + 1) * 11;
    }
    unsafe {
        ptr::write_bytes(words.as_mut_ptr().add(1), 0, 3);
    }
    println!("{:?}", words);
    let mut bytes = [1u8; 6];
    unsafe {
        bytes.as_mut_ptr().add(2).write_bytes(0xAB, 3);
    }
    println!("{:?}", bytes);
    unsafe {
        ptr::write_bytes(pts.as_mut_ptr(), 0, 2);
    }
    println!("{:?}", pts);
    let mut fl = [1.5f64, 2.5, 3.5];
    unsafe { ptr::write_bytes(fl.as_mut_ptr(), 0, fl.len()) };
    println!("{:?}", fl);
}

// Raw pointers into Vecs of structs: walked with `add` / `p < end`, measured with `offset_from`,
// written through, read (a `Copy` read is a copy), replaced and swapped.
use std::ptr;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Item {
    name: String,
    qty: u32,
}

fn sum_x(start: *const Point, n: usize) -> i32 {
    let mut s = 0;
    let end = unsafe { start.add(n) };
    let mut p = start;
    while p < end {
        unsafe {
            s += (*p).x;
            p = p.add(1);
        }
    }
    s
}

fn main() {
    let mut pts = vec![Point { x: 1, y: 2 }, Point { x: 3, y: 4 }, Point { x: 5, y: 6 }];
    println!("{}", sum_x(pts.as_ptr(), pts.len()));

    let base = pts.as_mut_ptr();
    unsafe {
        let last = base.add(2);
        println!("{} {}", last.offset_from(base), base.offset_from(last));
        (*last).x += 10;
        (*base.add(1)).y *= 3;
        let mid = last.sub(1);
        println!("{:?}", *mid);
    }
    println!("{:?}", pts);

    // A `Copy` read is a copy: changing it leaves the buffer alone.
    unsafe {
        let mut copy = base.read();
        copy.x = 100;
        println!("{:?} {:?}", copy, pts[0]);
    }

    // `read` then `write`: the value read survives the write.
    let mut items = vec![
        Item { name: String::from("apple"), qty: 3 },
        Item { name: String::from("pear"), qty: 1 },
    ];
    let ip = items.as_mut_ptr();
    unsafe {
        let t = ip.read();
        ip.write(Item { name: String::from("plum"), qty: 9 });
        println!("{} {} / {} {}", t.name, t.qty, (*ip).name, (*ip).qty);
        std::mem::forget(t);
        let old = ip.add(1).replace(Item { name: String::from("fig"), qty: 2 });
        println!("{:?}", old);
        ip.swap(ip.add(1));
    }
    println!("{:?}", items);

    unsafe {
        ptr::swap(base, base.add(2));
    }
    println!("{:?}", pts);
    let q = base.wrapping_add(1);
    unsafe {
        println!("{} {}", (*q).x, q == base.add(1));
    }
}

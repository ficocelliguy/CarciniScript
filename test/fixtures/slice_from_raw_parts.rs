// `slice::from_raw_parts(_mut)`: views of part of a buffer from a pointer and a length; writes
// through a mutable one reach the buffer.
use std::slice;

#[derive(Debug)]
struct Item {
    id: u32,
}

fn sum(p: *const i64, n: usize) -> i64 {
    let s = unsafe { slice::from_raw_parts(p, n) };
    s.iter().sum()
}

fn main() {
    let v: Vec<i64> = (1..=10).collect();
    println!("{}", sum(v.as_ptr(), v.len()));
    println!("{}", sum(unsafe { v.as_ptr().add(3) }, 4));
    let mid = unsafe { slice::from_raw_parts(v.as_ptr().add(2), 3) };
    println!("{:?} {} {:?}", mid, mid.len(), mid.first());

    let mut a = [0u16; 8];
    unsafe {
        let s = slice::from_raw_parts_mut(a.as_mut_ptr().add(4), 3);
        for (i, x) in s.iter_mut().enumerate() {
            *x = (i as u16 + 1) * 100;
        }
        s[0] += 1;
        s.reverse();
    }
    println!("{:?}", a);

    let mut items = vec![Item { id: 1 }, Item { id: 2 }, Item { id: 3 }];
    let tail = unsafe { slice::from_raw_parts_mut(items.as_mut_ptr().add(1), 2) };
    tail[1].id = 30;
    tail[0].id += 10;
    println!("{:?}", items);

    let empty: &[i64] = unsafe { slice::from_raw_parts(v.as_ptr(), 0) };
    println!("{:?} {}", empty, empty.is_empty());
}

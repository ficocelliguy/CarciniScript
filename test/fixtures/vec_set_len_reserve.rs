// Filling a Vec's spare capacity through a pointer, then `set_len`; and taking a Vec apart into
// raw parts and back with `Vec::from_raw_parts`.
use std::mem::ManuallyDrop;

fn squares(n: usize) -> Vec<u64> {
    let mut v: Vec<u64> = Vec::with_capacity(n);
    unsafe {
        let p = v.as_mut_ptr();
        for i in 0..n {
            p.add(i).write((i * i) as u64);
        }
        v.set_len(n);
    }
    v
}

fn main() {
    let v = squares(6);
    println!("{:?} {}", v, v.len());

    let mut w = vec![1i32, 2, 3];
    w.reserve(3);
    unsafe {
        let end = w.as_mut_ptr().add(w.len());
        end.write(4);
        end.add(1).write(5);
        w.set_len(w.len() + 2);
    }
    println!("{:?}", w);
    unsafe { w.set_len(2) };
    println!("{:?} {}", w, w.len());

    let names = vec![String::from("x"), String::from("y"), String::from("z")];
    let mut names = ManuallyDrop::new(names);
    let (p, len, cap) = (names.as_mut_ptr(), names.len(), names.capacity());
    let rebuilt = unsafe { Vec::from_raw_parts(p, len, cap) };
    println!("{:?}", rebuilt);

    let mut nums = vec![7u8, 8, 9, 10];
    let p = nums.as_mut_ptr();
    let len = nums.len();
    let cap = nums.capacity();
    std::mem::forget(nums);
    let mut back = unsafe { Vec::from_raw_parts(p, len - 1, cap) };
    back.push(11);
    println!("{:?}", back);
}

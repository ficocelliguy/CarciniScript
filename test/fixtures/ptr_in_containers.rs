// Raw pointers held in containers: a `Vec<*mut i32>`, an `Option<*const Node>`, a
// `(*mut u8, usize)` pair, and closures taking `*mut T`.
use std::ptr;

struct Node {
    val: i32,
    next: Option<*const Node>,
}

fn total(ptrs: &[*mut i32]) -> i32 {
    let mut s = 0;
    for &p in ptrs {
        s += unsafe { *p };
    }
    s
}

fn main() {
    let mut a = 1;
    let mut b = 2;
    let mut c = 3;
    let mut ptrs: Vec<*mut i32> = Vec::new();
    ptrs.push(&mut a as *mut i32);
    ptrs.push(&mut b);
    ptrs.push(ptr::addr_of_mut!(c));
    for p in &ptrs {
        unsafe {
            **p *= 10;
        }
    }
    unsafe {
        *ptrs[1] += 1;
    }
    println!("{} {} {} {}", a, b, c, total(&ptrs));
    println!("{}", ptrs.iter().filter(|p| !p.is_null()).count());

    let last = Node { val: 3, next: None };
    let mid = Node { val: 2, next: Some(&last as *const Node) };
    let head = Node { val: 1, next: Some(&mid) };
    let mut cur: Option<*const Node> = Some(&head);
    let mut seen = Vec::new();
    while let Some(p) = cur {
        let n = unsafe { &*p };
        seen.push(n.val);
        cur = n.next;
    }
    println!("{:?}", seen);

    let mut buf = vec![5u8, 6, 7, 8];
    let pair: (*mut u8, usize) = (buf.as_mut_ptr(), buf.len());
    unsafe {
        for i in 0..pair.1 {
            *pair.0.add(i) += 1;
        }
        let (p, n) = pair;
        println!("{}", *p.add(n - 1));
    }
    println!("{:?}", buf);

    let bump = |p: *mut i64, by: i64| unsafe { *p += by };
    let mut n = 40i64;
    bump(&mut n, 2);
    bump(&mut n as *mut i64, 100);
    println!("{n}");

    let read_all = |ps: Vec<*const String>| -> String {
        ps.iter().map(|p| unsafe { (**p).clone() }).collect::<Vec<_>>().join("+")
    };
    let s1 = String::from("x");
    let s2 = String::from("y");
    println!("{}", read_all(vec![&s1, &s2 as *const String]));
}

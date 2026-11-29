// A tokio-style intrusive doubly linked list: nodes live in a Vec, links are raw pointers, and
// fields are reached with `addr_of_mut!((*this).field)` without making references.
use std::ptr::{self, addr_of, addr_of_mut};

struct Waiter {
    id: u32,
    woken: bool,
    prev: *mut Waiter,
    next: *mut Waiter,
}

struct List {
    head: *mut Waiter,
    tail: *mut Waiter,
}

impl List {
    fn push_back(&mut self, w: *mut Waiter) {
        unsafe {
            *addr_of_mut!((*w).prev) = self.tail;
            *addr_of_mut!((*w).next) = ptr::null_mut();
            if self.tail.is_null() {
                self.head = w;
            } else {
                let next = addr_of_mut!((*self.tail).next);
                next.write(w);
            }
            self.tail = w;
        }
    }

    fn remove(&mut self, w: *mut Waiter) {
        unsafe {
            let prev = *addr_of!((*w).prev);
            let next = (*w).next;
            if prev.is_null() {
                self.head = next;
            } else {
                (*prev).next = next;
            }
            if next.is_null() {
                self.tail = prev;
            } else {
                (*next).prev = prev;
            }
        }
    }

    fn ids(&self) -> Vec<u32> {
        let mut out = Vec::new();
        let mut p = self.head;
        while !p.is_null() {
            unsafe {
                out.push((*p).id);
                p = (*p).next;
            }
        }
        out
    }
}

fn main() {
    let mut nodes: Vec<Waiter> = (0..4)
        .map(|id| Waiter { id, woken: false, prev: ptr::null_mut(), next: ptr::null_mut() })
        .collect();
    let base = nodes.as_mut_ptr();
    let mut list = List { head: ptr::null_mut(), tail: ptr::null_mut() };
    for i in 0..4 {
        list.push_back(unsafe { base.add(i) });
    }
    println!("{:?}", list.ids());
    list.remove(unsafe { base.add(1) });
    list.remove(unsafe { base.add(3) });
    println!("{:?}", list.ids());
    list.push_back(unsafe { base.add(3) });
    println!("{:?}", list.ids());

    // Wake everyone through field pointers.
    let mut p = list.head;
    while !p.is_null() {
        unsafe {
            let flag = addr_of_mut!((*p).woken);
            *flag = true;
            p = (*p).next;
        }
    }
    let woken: Vec<u32> = nodes.iter().filter(|w| w.woken).map(|w| w.id).collect();
    println!("{:?}", woken);
    unsafe {
        let id2 = addr_of_mut!((*base.add(2)).id);
        *id2 += 20;
    }
    println!("{}", nodes[2].id);
}

// The canonical unsafe-Rust example: a generic doubly linked list over
// `Option<NonNull<Node<T>>>`, with nodes made by `Box::into_raw` and freed by `Box::from_raw`.
use std::fmt::Debug;
use std::ptr::NonNull;

struct Node<T> {
    val: T,
    prev: Option<NonNull<Node<T>>>,
    next: Option<NonNull<Node<T>>>,
}

struct List<T> {
    head: Option<NonNull<Node<T>>>,
    tail: Option<NonNull<Node<T>>>,
    len: usize,
}

impl<T: Debug> List<T> {
    fn new() -> Self {
        List { head: None, tail: None, len: 0 }
    }

    fn push_back(&mut self, val: T) {
        let node = Box::new(Node { val, prev: self.tail, next: None });
        let ptr = unsafe { NonNull::new_unchecked(Box::into_raw(node)) };
        match self.tail {
            Some(mut t) => unsafe { t.as_mut().next = Some(ptr) },
            None => self.head = Some(ptr),
        }
        self.tail = Some(ptr);
        self.len += 1;
    }

    fn push_front(&mut self, val: T) {
        let node = Box::new(Node { val, prev: None, next: self.head });
        let ptr = NonNull::new(Box::into_raw(node)).expect("box is never null");
        match self.head {
            Some(h) => unsafe { (*h.as_ptr()).prev = Some(ptr) },
            None => self.tail = Some(ptr),
        }
        self.head = Some(ptr);
        self.len += 1;
    }

    fn pop_front(&mut self) -> Option<T> {
        let head = self.head;
        head.map(|h| unsafe {
            let boxed = Box::from_raw(h.as_ptr());
            self.head = boxed.next;
            match self.head {
                Some(mut n) => n.as_mut().prev = None,
                None => self.tail = None,
            }
            self.len -= 1;
            boxed.val
        })
    }

    fn pop_back(&mut self) -> Option<T> {
        let tail = self.tail;
        tail.map(|t| unsafe {
            let boxed = Box::from_raw(t.as_ptr());
            self.tail = boxed.prev;
            match self.tail {
                Some(mut p) => p.as_mut().next = None,
                None => self.head = None,
            }
            self.len -= 1;
            boxed.val
        })
    }

    fn to_vec(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = self.head;
        while let Some(p) = cur {
            let node = unsafe { p.as_ref() };
            out.push(format!("{:?}", node.val));
            cur = node.next;
        }
        out
    }

    fn back_to_front(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = self.tail;
        while let Some(p) = cur {
            unsafe {
                out.push(format!("{:?}", (*p.as_ptr()).val));
                cur = (*p.as_ptr()).prev;
            }
        }
        out
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        let mut cur = self.head;
        while let Some(p) = cur {
            let boxed = unsafe { Box::from_raw(p.as_ptr()) };
            cur = boxed.next;
        }
    }
}

fn main() {
    let mut l: List<i32> = List::new();
    for i in 1..=3 {
        l.push_back(i * 10);
    }
    l.push_front(5);
    println!("{:?} {:?} len {}", l.to_vec(), l.back_to_front(), l.len);
    println!("{:?} {:?}", l.pop_front(), l.pop_back());
    println!("{:?} len {}", l.to_vec(), l.len);
    println!("{:?} {:?} {:?}", l.pop_back(), l.pop_back(), l.pop_back());
    println!("{} {}", l.head.is_none(), l.tail.is_none());

    let mut words: List<String> = List::new();
    words.push_back(String::from("b"));
    words.push_front(String::from("a"));
    words.push_back(String::from("c"));
    if let Some(mut h) = words.head {
        unsafe { h.as_mut().val.push('!') };
    }
    println!("{:?}", words.to_vec());
    println!("{:?}", words.pop_front());
    println!("{:?}", words.back_to_front());
}

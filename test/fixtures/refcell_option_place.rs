use std::cell::RefCell;
#[derive(Default, Debug)]
struct Cache { n: u32 }
thread_local! { static C: RefCell<Option<Cache>> = RefCell::new(None); }
fn main() {
    let c: RefCell<Option<u32>> = RefCell::new(Some(3));
    let t = c.borrow_mut().take();
    println!("{:?} {:?}", t, c.borrow());
    let d: RefCell<Option<Cache>> = RefCell::new(None);
    d.borrow_mut().get_or_insert_with(Cache::default).n += 5;
    println!("{:?}", d.borrow());
    let r = d.borrow_mut().replace(Cache { n: 1 });
    println!("{:?} {:?}", r, d.borrow());
    C.with(|c| { c.borrow_mut().get_or_insert_with(Cache::default).n = 7; });
    C.with(|c| println!("{:?}", c.borrow_mut().take()));
    let e: RefCell<Option<u32>> = RefCell::new(None);
    let x = *e.borrow_mut().get_or_insert(9);
    println!("{} {:?}", x, e.borrow());
    *e.borrow_mut() = None;
    println!("{:?}", e.borrow_mut().insert(4));
    guard_order();
}
fn guard_order() {
    let c: RefCell<Option<u32>> = RefCell::new(Some(1));
    let t = c.borrow_mut().take();
    println!("{:?}", t);
}

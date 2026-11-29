// `std::mem::MaybeUninit`: slots that start empty (`uninit`, `uninit_array`, arrays of
// `const { MaybeUninit::uninit() }`), `new`, `zeroed`, `write`, and `assume_init` / `_ref` /
// `_mut` / `_read` / `_drop`; what a slot holds isn't dropped unless asked.
use std::mem::MaybeUninit;

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn squares() -> [u32; 4] {
    let mut out = [0; 4];
    let mut slots: [MaybeUninit<u32>; 4] = [const { MaybeUninit::uninit() }; 4];
    for (i, s) in slots.iter_mut().enumerate() {
        s.write((i * i) as u32);
    }
    for (o, s) in out.iter_mut().zip(slots.iter()) {
        *o = unsafe { s.assume_init() };
    }
    out
}

fn main() {
    let mut x = MaybeUninit::<i32>::uninit();
    x.write(7);
    let v = unsafe { x.assume_init() };
    println!("{}", v);

    let mut arr: [MaybeUninit<String>; 3] = [const { MaybeUninit::uninit() }; 3];
    for (i, slot) in arr.iter_mut().enumerate() {
        slot.write(format!("s{}", i));
    }
    let strs: Vec<String> = arr.iter().map(|s| unsafe { s.assume_init_ref().clone() }).collect();
    println!("{:?} {:?}", strs, squares());

    let y = MaybeUninit::new(3u8);
    println!("{}", unsafe { y.assume_init_read() });
    let mut z: MaybeUninit<Vec<i32>> = MaybeUninit::uninit();
    z.write(vec![1]);
    unsafe {
        z.assume_init_mut().push(2);
    }
    println!("{:?}", unsafe { z.assume_init() });
    let w: MaybeUninit<u64> = MaybeUninit::zeroed();
    let t = MaybeUninit::<(u8, bool)>::zeroed();
    println!("{} {:?}", unsafe { w.assume_init() }, unsafe { t.assume_init() });

    {
        let _kept = MaybeUninit::new(Noisy(1));
        let mut gone = MaybeUninit::new(Noisy(2));
        unsafe {
            gone.assume_init_drop();
        }
        let owned = unsafe { MaybeUninit::new(Noisy(3)).assume_init() };
        println!("owned {}", owned.0);
    }
    println!("end");
}

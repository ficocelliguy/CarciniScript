// `std::mem::ManuallyDrop`: the value behind `Deref` / `DerefMut`, never dropped on its own
// (alone, or as a field of a struct that is dropped); `ManuallyDrop::drop` / `into_inner` /
// `take`; `{:?}`; and `mem::forget`.
use std::mem::{self, ManuallyDrop};

#[derive(Debug)]
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Noisy {
    fn name(&self) -> &str {
        self.0
    }
}

struct Holder {
    kept: ManuallyDrop<Noisy>,
    plain: Noisy,
}

fn main() {
    let a = ManuallyDrop::new(Noisy("a"));
    println!("len {} {}", a.0.len(), a.name());
    let mut b = ManuallyDrop::new(Noisy("b"));
    b.0 = "b2";
    println!("{:?}", b);
    unsafe {
        ManuallyDrop::drop(&mut b);
    }
    let c = ManuallyDrop::new(Noisy("c"));
    let c2 = ManuallyDrop::into_inner(c);
    println!("got {}", c2.0);
    let mut d = ManuallyDrop::new(Noisy("d"));
    let d2 = unsafe { ManuallyDrop::take(&mut d) };
    drop(d2);
    mem::forget(Noisy("e"));
    {
        let h = Holder {
            kept: ManuallyDrop::new(Noisy("kept")),
            plain: Noisy("plain"),
        };
        println!("{} {}", h.kept.name(), h.plain.name());
    }
    let v = vec![ManuallyDrop::new(Noisy("in vec"))];
    println!("{}", v.len());
    drop(v);
    let _f = Noisy("f");
    println!("end");
}

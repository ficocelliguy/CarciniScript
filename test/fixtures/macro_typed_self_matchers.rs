// A `macro_rules!` matcher that takes `self` and an optional type (`self $(: $t:ty)*`), given
// typed `self` parameters (`self: &Self`), as petgraph's `delegate_impl!` does.
macro_rules! forward {
    ($target:ident; $(fn $name:ident(self $(: $st:ty)* $(, $arg:ident : $at:ty)*) -> $ret:ty;)+) => {
        $(
            fn $name(self $(: $st)* $(, $arg: $at)*) -> $ret {
                self.$target.$name($($arg),*)
            }
        )+
    };
}

struct Inner(u32);

impl Inner {
    fn get(&self) -> u32 {
        self.0
    }
    fn add(&self, n: u32) -> u32 {
        self.0 + n
    }
    fn take(self) -> u32 {
        self.0 * 2
    }
}

struct Outer {
    inner: Inner,
}

impl Outer {
    forward! { inner;
        fn get(self: &Self) -> u32;
        fn add(self: &Self, n: u32) -> u32;
        fn take(self) -> u32;
    }
}

trait Named {
    fn name(self: &Self) -> String;
}

macro_rules! named {
    ($t:ident, $s:expr) => {
        impl Named for $t {
            fn name(self: &Self) -> String {
                $s.to_string()
            }
        }
    };
}

named!(Inner, "inner");

fn main() {
    let o = Outer { inner: Inner(5) };
    println!("{} {}", o.get(), o.add(3));
    println!("{}", o.inner.name());
    println!("{}", o.take());
}

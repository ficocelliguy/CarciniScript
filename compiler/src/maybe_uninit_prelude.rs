// (maybe uninit prelude)
// `std::mem::MaybeUninit`, compiled in when a program names it: a slot that starts empty
// (`undefined`) and holds the value once written. The runtime never drops what it holds (the
// class is marked `$noDrop`), as Rust doesn't. `MaybeUninit::zeroed()` is rewritten before
// type checking to `MaybeUninit::new(mem::zeroed())`, the type's zero built at the call.

/// `std::mem::MaybeUninit<T>`: a `T` that may not be there yet.
#[derive(Clone, Copy)]
pub struct MaybeUninit<T> {
    value: T,
}

impl<T> MaybeUninit<T> {
    pub const fn new(value: T) -> MaybeUninit<T> {
        MaybeUninit { value }
    }

    pub const fn uninit() -> MaybeUninit<T> {
        MaybeUninit { value: std::mem::__uninit() }
    }

    pub fn uninit_array<const N: usize>() -> [MaybeUninit<T>; N] {
        [const { MaybeUninit::uninit() }; N]
    }

    /// (Doesn't drop what was there before: Rust's `write` doesn't either.)
    pub fn write(&mut self, value: T) -> &mut T {
        self.value = value;
        &mut self.value
    }

    pub unsafe fn assume_init(self) -> T {
        self.value
    }

    pub unsafe fn assume_init_ref(&self) -> &T {
        &self.value
    }

    pub unsafe fn assume_init_mut(&mut self) -> &mut T {
        &mut self.value
    }

    pub unsafe fn assume_init_read(&self) -> T {
        unsafe { std::ptr::read(&self.value) }
    }

    pub unsafe fn assume_init_drop(&mut self) {
        std::mem::drop(unsafe { std::ptr::read(&self.value) });
    }
}

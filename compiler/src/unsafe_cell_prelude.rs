// (unsafe cell prelude)
// `std::cell::UnsafeCell`, compiled in when a program names it: a box around the value. Its
// `get()` is the type checker's (a raw pointer to `value`: a cell over the field for a number,
// string, bool or Option, the value itself for anything else), so it isn't declared here.

/// `std::cell::UnsafeCell<T>`: `T`, reachable through `get()` from a shared reference.
#[derive(Default)]
pub struct UnsafeCell<T> {
    value: T,
}

impl<T> UnsafeCell<T> {
    pub const fn new(value: T) -> UnsafeCell<T> {
        UnsafeCell { value }
    }

    pub fn into_inner(self) -> T {
        self.value
    }

    pub fn get_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T> From<T> for UnsafeCell<T> {
    fn from(value: T) -> UnsafeCell<T> {
        UnsafeCell { value }
    }
}

impl<T> std::fmt::Debug for UnsafeCell<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("UnsafeCell").finish_non_exhaustive()
    }
}

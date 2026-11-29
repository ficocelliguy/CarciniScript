// (manually drop prelude)
// `std::mem::ManuallyDrop`, compiled in when a program names it: the value itself behind
// `Deref` / `DerefMut`, which the runtime never drops on its own (the class is marked
// `$noDrop`). `ManuallyDrop::drop` / `take` / `into_inner` drop it or hand it back.

/// `std::mem::ManuallyDrop<T>`: `T`, never dropped unless asked.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ManuallyDrop<T> {
    value: T,
}

impl<T> ManuallyDrop<T> {
    pub const fn new(value: T) -> ManuallyDrop<T> {
        ManuallyDrop { value }
    }

    pub const fn into_inner(slot: ManuallyDrop<T>) -> T {
        slot.value
    }

    /// (The value is left in the slot, which must not be used again: Rust's rule too.)
    pub unsafe fn take(slot: &mut ManuallyDrop<T>) -> T {
        unsafe { std::ptr::read(&slot.value) }
    }

    pub unsafe fn drop(slot: &mut ManuallyDrop<T>) {
        std::mem::drop(unsafe { std::ptr::read(&slot.value) });
    }
}

impl<T> std::ops::Deref for ManuallyDrop<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> std::ops::DerefMut for ManuallyDrop<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for ManuallyDrop<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("ManuallyDrop").field("value", &self.value).finish()
    }
}

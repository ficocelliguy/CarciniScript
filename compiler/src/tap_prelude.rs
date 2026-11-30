// (tap prelude)
// The bundled `tap` crate (1.0): `.tap(..)` / `.tap_mut(..)` to look at or change a value in the
// middle of an expression, `.pipe(f)` to call a function on it postfix, `.conv::<T>()` for
// `Into` with the target named (not `.try_conv`), and `tap_some` / `tap_none` / `tap_ok` / `tap_err` on `Option` and `Result`. The `_dbg` forms run only in a debug build, as
// tap's do (`cfg!(debug_assertions)`).

pub trait Tap
where
    Self: Sized,
{
    fn tap(self, func: impl FnOnce(&Self)) -> Self {
        func(&self);
        self
    }
    fn tap_mut(self, func: impl FnOnce(&mut Self)) -> Self {
        // (A local, not `mut self`: `self` may be a number.)
        let mut s = self;
        func(&mut s);
        s
    }
    fn tap_dbg(self, func: impl FnOnce(&Self)) -> Self {
        if cfg!(debug_assertions) {
            func(&self);
        }
        self
    }
    fn tap_mut_dbg(self, func: impl FnOnce(&mut Self)) -> Self {
        let mut s = self;
        if cfg!(debug_assertions) {
            func(&mut s);
        }
        s
    }
}

impl<T> Tap for T where T: Sized {}

pub trait Pipe {
    fn pipe<R>(self, func: impl FnOnce(Self) -> R) -> R
    where
        Self: Sized,
        R: Sized,
    {
        func(self)
    }
    fn pipe_ref<'a, R>(&'a self, func: impl FnOnce(&'a Self) -> R) -> R
    where
        R: 'a + Sized,
    {
        func(self)
    }
    fn pipe_ref_mut<'a, R>(&'a mut self, func: impl FnOnce(&'a mut Self) -> R) -> R
    where
        R: 'a + Sized,
    {
        func(self)
    }
}

impl<T> Pipe for T where T: ?Sized {}

pub trait Conv
where
    Self: Sized,
{
    fn conv<T>(self) -> T
    where
        Self: Into<T>,
        T: Sized,
    {
        self.into()
    }
}

impl<T> Conv for T {}

pub trait TapOptional
where
    Self: Sized,
{
    type Val: ?Sized;
    fn tap_some(self, func: impl FnOnce(&Self::Val)) -> Self;
    fn tap_some_mut(self, func: impl FnOnce(&mut Self::Val)) -> Self;
    fn tap_none(self, func: impl FnOnce()) -> Self;
    fn tap_some_dbg(self, func: impl FnOnce(&Self::Val)) -> Self {
        if cfg!(debug_assertions) {
            return self.tap_some(func);
        }
        self
    }
    fn tap_some_mut_dbg(self, func: impl FnOnce(&mut Self::Val)) -> Self {
        if cfg!(debug_assertions) {
            return self.tap_some_mut(func);
        }
        self
    }
    fn tap_none_dbg(self, func: impl FnOnce()) -> Self {
        if cfg!(debug_assertions) {
            return self.tap_none(func);
        }
        self
    }
}

impl<T> TapOptional for Option<T> {
    type Val = T;
    fn tap_some(self, func: impl FnOnce(&T)) -> Self {
        if let Some(ref val) = self {
            func(val);
        }
        self
    }
    fn tap_some_mut(self, func: impl FnOnce(&mut T)) -> Self {
        match self {
            Some(mut val) => {
                func(&mut val);
                Some(val)
            }
            None => None,
        }
    }
    fn tap_none(self, func: impl FnOnce()) -> Self {
        if self.is_none() {
            func();
        }
        self
    }
}

pub trait TapFallible
where
    Self: Sized,
{
    type Ok: ?Sized;
    type Err: ?Sized;
    fn tap_ok(self, func: impl FnOnce(&Self::Ok)) -> Self;
    fn tap_ok_mut(self, func: impl FnOnce(&mut Self::Ok)) -> Self;
    fn tap_err(self, func: impl FnOnce(&Self::Err)) -> Self;
    fn tap_err_mut(self, func: impl FnOnce(&mut Self::Err)) -> Self;
    fn tap_ok_dbg(self, func: impl FnOnce(&Self::Ok)) -> Self {
        if cfg!(debug_assertions) {
            return self.tap_ok(func);
        }
        self
    }
    fn tap_ok_mut_dbg(self, func: impl FnOnce(&mut Self::Ok)) -> Self {
        if cfg!(debug_assertions) {
            return self.tap_ok_mut(func);
        }
        self
    }
    fn tap_err_dbg(self, func: impl FnOnce(&Self::Err)) -> Self {
        if cfg!(debug_assertions) {
            return self.tap_err(func);
        }
        self
    }
    fn tap_err_mut_dbg(self, func: impl FnOnce(&mut Self::Err)) -> Self {
        if cfg!(debug_assertions) {
            return self.tap_err_mut(func);
        }
        self
    }
}

impl<T, E> TapFallible for Result<T, E> {
    type Ok = T;
    type Err = E;
    fn tap_ok(self, func: impl FnOnce(&T)) -> Self {
        if let Ok(ref val) = self {
            func(val);
        }
        self
    }
    fn tap_ok_mut(self, func: impl FnOnce(&mut T)) -> Self {
        match self {
            Ok(mut val) => {
                func(&mut val);
                Ok(val)
            }
            Err(e) => Err(e),
        }
    }
    fn tap_err(self, func: impl FnOnce(&E)) -> Self {
        if let Err(ref val) = self {
            func(val);
        }
        self
    }
    fn tap_err_mut(self, func: impl FnOnce(&mut E)) -> Self {
        match self {
            Ok(val) => Ok(val),
            Err(mut e) => {
                func(&mut e);
                Err(e)
            }
        }
    }
}

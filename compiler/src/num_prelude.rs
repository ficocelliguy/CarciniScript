// (num prelude)
// The bundled `num` / `num-traits` / `num-integer`: the `Integer` methods (`gcd`, `lcm`,
// `div_floor`, `mod_floor`, `is_even`, ..) and `gcd` / `lcm` functions, `Zero` / `One`,
// `Signed`, `Bounded`, `ToPrimitive` / `FromPrimitive`, and `pow` / `abs` / `clamp`, for the
// integer and float types up to 64 bits (and as bounds on your generic functions).

/// `num::Integer`.
pub trait NumInteger: Sized {
    fn gcd(&self, other: &Self) -> Self;
    fn lcm(&self, other: &Self) -> Self;
    fn div_floor(&self, other: &Self) -> Self;
    fn mod_floor(&self, other: &Self) -> Self;
    fn is_even(&self) -> bool;
    fn is_odd(&self) -> bool;
    fn is_multiple_of(&self, other: &Self) -> bool;
    fn div_rem(&self, other: &Self) -> (Self, Self);
}

/// `num::Zero`.
pub trait NumZero: Sized {
    fn zero() -> Self;
    fn is_zero(&self) -> bool;
}

/// `num::One`.
pub trait NumOne: Sized {
    fn one() -> Self;
    fn is_one(&self) -> bool;
}

/// `num::Signed`.
pub trait NumSigned: Sized {
    fn abs(&self) -> Self;
    fn signum(&self) -> Self;
    fn is_positive(&self) -> bool;
    fn is_negative(&self) -> bool;
    fn abs_sub(&self, other: &Self) -> Self;
}

/// `num::Bounded`.
pub trait NumBounded: Sized {
    fn min_value() -> Self;
    fn max_value() -> Self;
}

/// `num::ToPrimitive`.
pub trait NumToPrimitive {
    fn to_i64(&self) -> Option<i64>;
    fn to_u64(&self) -> Option<u64>;
    fn to_i32(&self) -> Option<i32>;
    fn to_u32(&self) -> Option<u32>;
    fn to_usize(&self) -> Option<usize>;
    fn to_isize(&self) -> Option<isize>;
    fn to_u8(&self) -> Option<u8>;
    fn to_i8(&self) -> Option<i8>;
    fn to_u16(&self) -> Option<u16>;
    fn to_i16(&self) -> Option<i16>;
    fn to_f64(&self) -> Option<f64>;
    fn to_f32(&self) -> Option<f32>;
}

/// `num::FromPrimitive`.
pub trait NumFromPrimitive: Sized {
    fn from_i64(n: i64) -> Option<Self>;
    fn from_u64(n: u64) -> Option<Self>;
    fn from_f64(n: f64) -> Option<Self>;
    fn from_usize(n: usize) -> Option<Self>;
    fn from_i32(n: i32) -> Option<Self>;
    fn from_u32(n: u32) -> Option<Self>;
}

impl NumInteger for i8 {
    fn gcd(&self, other: &i8) -> i8 {
        let mut a = *self;
        let mut b = *other;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let x = a;
        x.abs()
    }
    fn lcm(&self, other: &i8) -> i8 {
        if *self == 0 && *other == 0 {
            return 0;
        }
        let g = self.gcd(other);
        let x = *self * (*other / g);
        x.abs()
    }
    fn div_floor(&self, other: &i8) -> i8 {
        let d = *self / *other;
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            d - 1
        } else {
            d
        }
    }
    fn mod_floor(&self, other: &i8) -> i8 {
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            r + *other
        } else {
            r
        }
    }
    fn is_even(&self) -> bool {
        *self % 2 == 0
    }
    fn is_odd(&self) -> bool {
        *self % 2 != 0
    }
    fn is_multiple_of(&self, other: &i8) -> bool {
        if *other == 0 {
            return *self == 0;
        }
        *self % *other == 0
    }
    fn div_rem(&self, other: &i8) -> (i8, i8) {
        (*self / *other, *self % *other)
    }
}

impl NumInteger for i16 {
    fn gcd(&self, other: &i16) -> i16 {
        let mut a = *self;
        let mut b = *other;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let x = a;
        x.abs()
    }
    fn lcm(&self, other: &i16) -> i16 {
        if *self == 0 && *other == 0 {
            return 0;
        }
        let g = self.gcd(other);
        let x = *self * (*other / g);
        x.abs()
    }
    fn div_floor(&self, other: &i16) -> i16 {
        let d = *self / *other;
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            d - 1
        } else {
            d
        }
    }
    fn mod_floor(&self, other: &i16) -> i16 {
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            r + *other
        } else {
            r
        }
    }
    fn is_even(&self) -> bool {
        *self % 2 == 0
    }
    fn is_odd(&self) -> bool {
        *self % 2 != 0
    }
    fn is_multiple_of(&self, other: &i16) -> bool {
        if *other == 0 {
            return *self == 0;
        }
        *self % *other == 0
    }
    fn div_rem(&self, other: &i16) -> (i16, i16) {
        (*self / *other, *self % *other)
    }
}

impl NumInteger for i32 {
    fn gcd(&self, other: &i32) -> i32 {
        let mut a = *self;
        let mut b = *other;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let x = a;
        x.abs()
    }
    fn lcm(&self, other: &i32) -> i32 {
        if *self == 0 && *other == 0 {
            return 0;
        }
        let g = self.gcd(other);
        let x = *self * (*other / g);
        x.abs()
    }
    fn div_floor(&self, other: &i32) -> i32 {
        let d = *self / *other;
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            d - 1
        } else {
            d
        }
    }
    fn mod_floor(&self, other: &i32) -> i32 {
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            r + *other
        } else {
            r
        }
    }
    fn is_even(&self) -> bool {
        *self % 2 == 0
    }
    fn is_odd(&self) -> bool {
        *self % 2 != 0
    }
    fn is_multiple_of(&self, other: &i32) -> bool {
        if *other == 0 {
            return *self == 0;
        }
        *self % *other == 0
    }
    fn div_rem(&self, other: &i32) -> (i32, i32) {
        (*self / *other, *self % *other)
    }
}

impl NumInteger for i64 {
    fn gcd(&self, other: &i64) -> i64 {
        let mut a = *self;
        let mut b = *other;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let x = a;
        x.abs()
    }
    fn lcm(&self, other: &i64) -> i64 {
        if *self == 0 && *other == 0 {
            return 0;
        }
        let g = self.gcd(other);
        let x = *self * (*other / g);
        x.abs()
    }
    fn div_floor(&self, other: &i64) -> i64 {
        let d = *self / *other;
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            d - 1
        } else {
            d
        }
    }
    fn mod_floor(&self, other: &i64) -> i64 {
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            r + *other
        } else {
            r
        }
    }
    fn is_even(&self) -> bool {
        *self % 2 == 0
    }
    fn is_odd(&self) -> bool {
        *self % 2 != 0
    }
    fn is_multiple_of(&self, other: &i64) -> bool {
        if *other == 0 {
            return *self == 0;
        }
        *self % *other == 0
    }
    fn div_rem(&self, other: &i64) -> (i64, i64) {
        (*self / *other, *self % *other)
    }
}

impl NumInteger for isize {
    fn gcd(&self, other: &isize) -> isize {
        let mut a = *self;
        let mut b = *other;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let x = a;
        x.abs()
    }
    fn lcm(&self, other: &isize) -> isize {
        if *self == 0 && *other == 0 {
            return 0;
        }
        let g = self.gcd(other);
        let x = *self * (*other / g);
        x.abs()
    }
    fn div_floor(&self, other: &isize) -> isize {
        let d = *self / *other;
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            d - 1
        } else {
            d
        }
    }
    fn mod_floor(&self, other: &isize) -> isize {
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            r + *other
        } else {
            r
        }
    }
    fn is_even(&self) -> bool {
        *self % 2 == 0
    }
    fn is_odd(&self) -> bool {
        *self % 2 != 0
    }
    fn is_multiple_of(&self, other: &isize) -> bool {
        if *other == 0 {
            return *self == 0;
        }
        *self % *other == 0
    }
    fn div_rem(&self, other: &isize) -> (isize, isize) {
        (*self / *other, *self % *other)
    }
}

impl NumInteger for u8 {
    fn gcd(&self, other: &u8) -> u8 {
        let mut a = *self;
        let mut b = *other;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let x = a;
        x
    }
    fn lcm(&self, other: &u8) -> u8 {
        if *self == 0 && *other == 0 {
            return 0;
        }
        let g = self.gcd(other);
        let x = *self * (*other / g);
        x
    }
    fn div_floor(&self, other: &u8) -> u8 {
        let d = *self / *other;
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            d - 1
        } else {
            d
        }
    }
    fn mod_floor(&self, other: &u8) -> u8 {
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            r + *other
        } else {
            r
        }
    }
    fn is_even(&self) -> bool {
        *self % 2 == 0
    }
    fn is_odd(&self) -> bool {
        *self % 2 != 0
    }
    fn is_multiple_of(&self, other: &u8) -> bool {
        if *other == 0 {
            return *self == 0;
        }
        *self % *other == 0
    }
    fn div_rem(&self, other: &u8) -> (u8, u8) {
        (*self / *other, *self % *other)
    }
}

impl NumInteger for u16 {
    fn gcd(&self, other: &u16) -> u16 {
        let mut a = *self;
        let mut b = *other;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let x = a;
        x
    }
    fn lcm(&self, other: &u16) -> u16 {
        if *self == 0 && *other == 0 {
            return 0;
        }
        let g = self.gcd(other);
        let x = *self * (*other / g);
        x
    }
    fn div_floor(&self, other: &u16) -> u16 {
        let d = *self / *other;
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            d - 1
        } else {
            d
        }
    }
    fn mod_floor(&self, other: &u16) -> u16 {
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            r + *other
        } else {
            r
        }
    }
    fn is_even(&self) -> bool {
        *self % 2 == 0
    }
    fn is_odd(&self) -> bool {
        *self % 2 != 0
    }
    fn is_multiple_of(&self, other: &u16) -> bool {
        if *other == 0 {
            return *self == 0;
        }
        *self % *other == 0
    }
    fn div_rem(&self, other: &u16) -> (u16, u16) {
        (*self / *other, *self % *other)
    }
}

impl NumInteger for u32 {
    fn gcd(&self, other: &u32) -> u32 {
        let mut a = *self;
        let mut b = *other;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let x = a;
        x
    }
    fn lcm(&self, other: &u32) -> u32 {
        if *self == 0 && *other == 0 {
            return 0;
        }
        let g = self.gcd(other);
        let x = *self * (*other / g);
        x
    }
    fn div_floor(&self, other: &u32) -> u32 {
        let d = *self / *other;
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            d - 1
        } else {
            d
        }
    }
    fn mod_floor(&self, other: &u32) -> u32 {
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            r + *other
        } else {
            r
        }
    }
    fn is_even(&self) -> bool {
        *self % 2 == 0
    }
    fn is_odd(&self) -> bool {
        *self % 2 != 0
    }
    fn is_multiple_of(&self, other: &u32) -> bool {
        if *other == 0 {
            return *self == 0;
        }
        *self % *other == 0
    }
    fn div_rem(&self, other: &u32) -> (u32, u32) {
        (*self / *other, *self % *other)
    }
}

impl NumInteger for u64 {
    fn gcd(&self, other: &u64) -> u64 {
        let mut a = *self;
        let mut b = *other;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let x = a;
        x
    }
    fn lcm(&self, other: &u64) -> u64 {
        if *self == 0 && *other == 0 {
            return 0;
        }
        let g = self.gcd(other);
        let x = *self * (*other / g);
        x
    }
    fn div_floor(&self, other: &u64) -> u64 {
        let d = *self / *other;
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            d - 1
        } else {
            d
        }
    }
    fn mod_floor(&self, other: &u64) -> u64 {
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            r + *other
        } else {
            r
        }
    }
    fn is_even(&self) -> bool {
        *self % 2 == 0
    }
    fn is_odd(&self) -> bool {
        *self % 2 != 0
    }
    fn is_multiple_of(&self, other: &u64) -> bool {
        if *other == 0 {
            return *self == 0;
        }
        *self % *other == 0
    }
    fn div_rem(&self, other: &u64) -> (u64, u64) {
        (*self / *other, *self % *other)
    }
}

impl NumInteger for usize {
    fn gcd(&self, other: &usize) -> usize {
        let mut a = *self;
        let mut b = *other;
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let x = a;
        x
    }
    fn lcm(&self, other: &usize) -> usize {
        if *self == 0 && *other == 0 {
            return 0;
        }
        let g = self.gcd(other);
        let x = *self * (*other / g);
        x
    }
    fn div_floor(&self, other: &usize) -> usize {
        let d = *self / *other;
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            d - 1
        } else {
            d
        }
    }
    fn mod_floor(&self, other: &usize) -> usize {
        let r = *self % *other;
        if r != 0 && ((r < 0) != (*other < 0)) {
            r + *other
        } else {
            r
        }
    }
    fn is_even(&self) -> bool {
        *self % 2 == 0
    }
    fn is_odd(&self) -> bool {
        *self % 2 != 0
    }
    fn is_multiple_of(&self, other: &usize) -> bool {
        if *other == 0 {
            return *self == 0;
        }
        *self % *other == 0
    }
    fn div_rem(&self, other: &usize) -> (usize, usize) {
        (*self / *other, *self % *other)
    }
}

impl NumZero for i8 {
    fn zero() -> i8 {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl NumOne for i8 {
    fn one() -> i8 {
        1
    }
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl NumBounded for i8 {
    fn min_value() -> i8 {
        i8::MIN
    }
    fn max_value() -> i8 {
        i8::MAX
    }
}

impl NumToPrimitive for i8 {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for i8 {
    fn from_i64(n: i64) -> Option<i8> {
        i8::try_from(n).ok()
    }
    fn from_u64(n: u64) -> Option<i8> {
        i8::try_from(n).ok()
    }
    fn from_f64(n: f64) -> Option<i8> {
        if n.is_nan() || n < i8::MIN as f64 || n >= (i8::MAX as f64) + 1.0 {
            None
        } else {
            Some(n as i8)
        }
    }
    fn from_usize(n: usize) -> Option<i8> {
        i8::try_from(n).ok()
    }
    fn from_i32(n: i32) -> Option<i8> {
        i8::try_from(n).ok()
    }
    fn from_u32(n: u32) -> Option<i8> {
        i8::try_from(n).ok()
    }
}

impl NumZero for i16 {
    fn zero() -> i16 {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl NumOne for i16 {
    fn one() -> i16 {
        1
    }
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl NumBounded for i16 {
    fn min_value() -> i16 {
        i16::MIN
    }
    fn max_value() -> i16 {
        i16::MAX
    }
}

impl NumToPrimitive for i16 {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for i16 {
    fn from_i64(n: i64) -> Option<i16> {
        i16::try_from(n).ok()
    }
    fn from_u64(n: u64) -> Option<i16> {
        i16::try_from(n).ok()
    }
    fn from_f64(n: f64) -> Option<i16> {
        if n.is_nan() || n < i16::MIN as f64 || n >= (i16::MAX as f64) + 1.0 {
            None
        } else {
            Some(n as i16)
        }
    }
    fn from_usize(n: usize) -> Option<i16> {
        i16::try_from(n).ok()
    }
    fn from_i32(n: i32) -> Option<i16> {
        i16::try_from(n).ok()
    }
    fn from_u32(n: u32) -> Option<i16> {
        i16::try_from(n).ok()
    }
}

impl NumZero for i32 {
    fn zero() -> i32 {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl NumOne for i32 {
    fn one() -> i32 {
        1
    }
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl NumBounded for i32 {
    fn min_value() -> i32 {
        i32::MIN
    }
    fn max_value() -> i32 {
        i32::MAX
    }
}

impl NumToPrimitive for i32 {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for i32 {
    fn from_i64(n: i64) -> Option<i32> {
        i32::try_from(n).ok()
    }
    fn from_u64(n: u64) -> Option<i32> {
        i32::try_from(n).ok()
    }
    fn from_f64(n: f64) -> Option<i32> {
        if n.is_nan() || n < i32::MIN as f64 || n >= (i32::MAX as f64) + 1.0 {
            None
        } else {
            Some(n as i32)
        }
    }
    fn from_usize(n: usize) -> Option<i32> {
        i32::try_from(n).ok()
    }
    fn from_i32(n: i32) -> Option<i32> {
        i32::try_from(n).ok()
    }
    fn from_u32(n: u32) -> Option<i32> {
        i32::try_from(n).ok()
    }
}

impl NumZero for i64 {
    fn zero() -> i64 {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl NumOne for i64 {
    fn one() -> i64 {
        1
    }
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl NumBounded for i64 {
    fn min_value() -> i64 {
        i64::MIN
    }
    fn max_value() -> i64 {
        i64::MAX
    }
}

impl NumToPrimitive for i64 {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for i64 {
    fn from_i64(n: i64) -> Option<i64> {
        i64::try_from(n).ok()
    }
    fn from_u64(n: u64) -> Option<i64> {
        i64::try_from(n).ok()
    }
    fn from_f64(n: f64) -> Option<i64> {
        if n.is_nan() || n < i64::MIN as f64 || n >= (i64::MAX as f64) + 1.0 {
            None
        } else {
            Some(n as i64)
        }
    }
    fn from_usize(n: usize) -> Option<i64> {
        i64::try_from(n).ok()
    }
    fn from_i32(n: i32) -> Option<i64> {
        i64::try_from(n).ok()
    }
    fn from_u32(n: u32) -> Option<i64> {
        i64::try_from(n).ok()
    }
}

impl NumZero for isize {
    fn zero() -> isize {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl NumOne for isize {
    fn one() -> isize {
        1
    }
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl NumBounded for isize {
    fn min_value() -> isize {
        isize::MIN
    }
    fn max_value() -> isize {
        isize::MAX
    }
}

impl NumToPrimitive for isize {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for isize {
    fn from_i64(n: i64) -> Option<isize> {
        isize::try_from(n).ok()
    }
    fn from_u64(n: u64) -> Option<isize> {
        isize::try_from(n).ok()
    }
    fn from_f64(n: f64) -> Option<isize> {
        if n.is_nan() || n < isize::MIN as f64 || n >= (isize::MAX as f64) + 1.0 {
            None
        } else {
            Some(n as isize)
        }
    }
    fn from_usize(n: usize) -> Option<isize> {
        isize::try_from(n).ok()
    }
    fn from_i32(n: i32) -> Option<isize> {
        isize::try_from(n).ok()
    }
    fn from_u32(n: u32) -> Option<isize> {
        isize::try_from(n).ok()
    }
}

impl NumZero for u8 {
    fn zero() -> u8 {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl NumOne for u8 {
    fn one() -> u8 {
        1
    }
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl NumBounded for u8 {
    fn min_value() -> u8 {
        u8::MIN
    }
    fn max_value() -> u8 {
        u8::MAX
    }
}

impl NumToPrimitive for u8 {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for u8 {
    fn from_i64(n: i64) -> Option<u8> {
        u8::try_from(n).ok()
    }
    fn from_u64(n: u64) -> Option<u8> {
        u8::try_from(n).ok()
    }
    fn from_f64(n: f64) -> Option<u8> {
        if n.is_nan() || n < u8::MIN as f64 || n >= (u8::MAX as f64) + 1.0 {
            None
        } else {
            Some(n as u8)
        }
    }
    fn from_usize(n: usize) -> Option<u8> {
        u8::try_from(n).ok()
    }
    fn from_i32(n: i32) -> Option<u8> {
        u8::try_from(n).ok()
    }
    fn from_u32(n: u32) -> Option<u8> {
        u8::try_from(n).ok()
    }
}

impl NumZero for u16 {
    fn zero() -> u16 {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl NumOne for u16 {
    fn one() -> u16 {
        1
    }
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl NumBounded for u16 {
    fn min_value() -> u16 {
        u16::MIN
    }
    fn max_value() -> u16 {
        u16::MAX
    }
}

impl NumToPrimitive for u16 {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for u16 {
    fn from_i64(n: i64) -> Option<u16> {
        u16::try_from(n).ok()
    }
    fn from_u64(n: u64) -> Option<u16> {
        u16::try_from(n).ok()
    }
    fn from_f64(n: f64) -> Option<u16> {
        if n.is_nan() || n < u16::MIN as f64 || n >= (u16::MAX as f64) + 1.0 {
            None
        } else {
            Some(n as u16)
        }
    }
    fn from_usize(n: usize) -> Option<u16> {
        u16::try_from(n).ok()
    }
    fn from_i32(n: i32) -> Option<u16> {
        u16::try_from(n).ok()
    }
    fn from_u32(n: u32) -> Option<u16> {
        u16::try_from(n).ok()
    }
}

impl NumZero for u32 {
    fn zero() -> u32 {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl NumOne for u32 {
    fn one() -> u32 {
        1
    }
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl NumBounded for u32 {
    fn min_value() -> u32 {
        u32::MIN
    }
    fn max_value() -> u32 {
        u32::MAX
    }
}

impl NumToPrimitive for u32 {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for u32 {
    fn from_i64(n: i64) -> Option<u32> {
        u32::try_from(n).ok()
    }
    fn from_u64(n: u64) -> Option<u32> {
        u32::try_from(n).ok()
    }
    fn from_f64(n: f64) -> Option<u32> {
        if n.is_nan() || n < u32::MIN as f64 || n >= (u32::MAX as f64) + 1.0 {
            None
        } else {
            Some(n as u32)
        }
    }
    fn from_usize(n: usize) -> Option<u32> {
        u32::try_from(n).ok()
    }
    fn from_i32(n: i32) -> Option<u32> {
        u32::try_from(n).ok()
    }
    fn from_u32(n: u32) -> Option<u32> {
        u32::try_from(n).ok()
    }
}

impl NumZero for u64 {
    fn zero() -> u64 {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl NumOne for u64 {
    fn one() -> u64 {
        1
    }
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl NumBounded for u64 {
    fn min_value() -> u64 {
        u64::MIN
    }
    fn max_value() -> u64 {
        u64::MAX
    }
}

impl NumToPrimitive for u64 {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for u64 {
    fn from_i64(n: i64) -> Option<u64> {
        u64::try_from(n).ok()
    }
    fn from_u64(n: u64) -> Option<u64> {
        u64::try_from(n).ok()
    }
    fn from_f64(n: f64) -> Option<u64> {
        if n.is_nan() || n < u64::MIN as f64 || n >= (u64::MAX as f64) + 1.0 {
            None
        } else {
            Some(n as u64)
        }
    }
    fn from_usize(n: usize) -> Option<u64> {
        u64::try_from(n).ok()
    }
    fn from_i32(n: i32) -> Option<u64> {
        u64::try_from(n).ok()
    }
    fn from_u32(n: u32) -> Option<u64> {
        u64::try_from(n).ok()
    }
}

impl NumZero for usize {
    fn zero() -> usize {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl NumOne for usize {
    fn one() -> usize {
        1
    }
    fn is_one(&self) -> bool {
        *self == 1
    }
}

impl NumBounded for usize {
    fn min_value() -> usize {
        usize::MIN
    }
    fn max_value() -> usize {
        usize::MAX
    }
}

impl NumToPrimitive for usize {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for usize {
    fn from_i64(n: i64) -> Option<usize> {
        usize::try_from(n).ok()
    }
    fn from_u64(n: u64) -> Option<usize> {
        usize::try_from(n).ok()
    }
    fn from_f64(n: f64) -> Option<usize> {
        if n.is_nan() || n < usize::MIN as f64 || n >= (usize::MAX as f64) + 1.0 {
            None
        } else {
            Some(n as usize)
        }
    }
    fn from_usize(n: usize) -> Option<usize> {
        usize::try_from(n).ok()
    }
    fn from_i32(n: i32) -> Option<usize> {
        usize::try_from(n).ok()
    }
    fn from_u32(n: u32) -> Option<usize> {
        usize::try_from(n).ok()
    }
}

impl NumZero for f32 {
    fn zero() -> f32 {
        0.0
    }
    fn is_zero(&self) -> bool {
        *self == 0.0
    }
}

impl NumOne for f32 {
    fn one() -> f32 {
        1.0
    }
    fn is_one(&self) -> bool {
        *self == 1.0
    }
}

impl NumBounded for f32 {
    fn min_value() -> f32 {
        -3.40282347e38
    }
    fn max_value() -> f32 {
        3.40282347e38
    }
}

impl NumToPrimitive for f32 {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for f32 {
    fn from_i64(n: i64) -> Option<f32> {
        Some(n as f32)
    }
    fn from_u64(n: u64) -> Option<f32> {
        Some(n as f32)
    }
    fn from_f64(n: f64) -> Option<f32> {
        Some(n as f32)
    }
    fn from_usize(n: usize) -> Option<f32> {
        Some(n as f32)
    }
    fn from_i32(n: i32) -> Option<f32> {
        Some(n as f32)
    }
    fn from_u32(n: u32) -> Option<f32> {
        Some(n as f32)
    }
}

impl NumZero for f64 {
    fn zero() -> f64 {
        0.0
    }
    fn is_zero(&self) -> bool {
        *self == 0.0
    }
}

impl NumOne for f64 {
    fn one() -> f64 {
        1.0
    }
    fn is_one(&self) -> bool {
        *self == 1.0
    }
}

impl NumBounded for f64 {
    fn min_value() -> f64 {
        f64::MIN
    }
    fn max_value() -> f64 {
        f64::MAX
    }
}

impl NumToPrimitive for f64 {
    fn to_i64(&self) -> Option<i64> {
        i64::try_from(*self as i128).ok()
    }
    fn to_u64(&self) -> Option<u64> {
        u64::try_from(*self as i128).ok()
    }
    fn to_i32(&self) -> Option<i32> {
        i32::try_from(*self as i128).ok()
    }
    fn to_u32(&self) -> Option<u32> {
        u32::try_from(*self as i128).ok()
    }
    fn to_usize(&self) -> Option<usize> {
        usize::try_from(*self as i128).ok()
    }
    fn to_isize(&self) -> Option<isize> {
        isize::try_from(*self as i128).ok()
    }
    fn to_u8(&self) -> Option<u8> {
        u8::try_from(*self as i128).ok()
    }
    fn to_i8(&self) -> Option<i8> {
        i8::try_from(*self as i128).ok()
    }
    fn to_u16(&self) -> Option<u16> {
        u16::try_from(*self as i128).ok()
    }
    fn to_i16(&self) -> Option<i16> {
        i16::try_from(*self as i128).ok()
    }
    fn to_f64(&self) -> Option<f64> {
        Some(*self as f64)
    }
    fn to_f32(&self) -> Option<f32> {
        Some(*self as f32)
    }
}

impl NumFromPrimitive for f64 {
    fn from_i64(n: i64) -> Option<f64> {
        Some(n as f64)
    }
    fn from_u64(n: u64) -> Option<f64> {
        Some(n as f64)
    }
    fn from_f64(n: f64) -> Option<f64> {
        Some(n as f64)
    }
    fn from_usize(n: usize) -> Option<f64> {
        Some(n as f64)
    }
    fn from_i32(n: i32) -> Option<f64> {
        Some(n as f64)
    }
    fn from_u32(n: u32) -> Option<f64> {
        Some(n as f64)
    }
}

impl NumSigned for i8 {
    fn abs(&self) -> i8 {
        if *self < 0 { -*self } else { *self }
    }
    fn signum(&self) -> i8 {
        if *self > 0 { 1 } else if *self < 0 { -1 } else { 0 }
    }
    fn is_positive(&self) -> bool {
        *self > 0
    }
    fn is_negative(&self) -> bool {
        *self < 0
    }
    fn abs_sub(&self, other: &i8) -> i8 {
        if *self <= *other { 0 } else { *self - *other }
    }
}

impl NumSigned for i16 {
    fn abs(&self) -> i16 {
        if *self < 0 { -*self } else { *self }
    }
    fn signum(&self) -> i16 {
        if *self > 0 { 1 } else if *self < 0 { -1 } else { 0 }
    }
    fn is_positive(&self) -> bool {
        *self > 0
    }
    fn is_negative(&self) -> bool {
        *self < 0
    }
    fn abs_sub(&self, other: &i16) -> i16 {
        if *self <= *other { 0 } else { *self - *other }
    }
}

impl NumSigned for i32 {
    fn abs(&self) -> i32 {
        if *self < 0 { -*self } else { *self }
    }
    fn signum(&self) -> i32 {
        if *self > 0 { 1 } else if *self < 0 { -1 } else { 0 }
    }
    fn is_positive(&self) -> bool {
        *self > 0
    }
    fn is_negative(&self) -> bool {
        *self < 0
    }
    fn abs_sub(&self, other: &i32) -> i32 {
        if *self <= *other { 0 } else { *self - *other }
    }
}

impl NumSigned for i64 {
    fn abs(&self) -> i64 {
        if *self < 0 { -*self } else { *self }
    }
    fn signum(&self) -> i64 {
        if *self > 0 { 1 } else if *self < 0 { -1 } else { 0 }
    }
    fn is_positive(&self) -> bool {
        *self > 0
    }
    fn is_negative(&self) -> bool {
        *self < 0
    }
    fn abs_sub(&self, other: &i64) -> i64 {
        if *self <= *other { 0 } else { *self - *other }
    }
}

impl NumSigned for isize {
    fn abs(&self) -> isize {
        if *self < 0 { -*self } else { *self }
    }
    fn signum(&self) -> isize {
        if *self > 0 { 1 } else if *self < 0 { -1 } else { 0 }
    }
    fn is_positive(&self) -> bool {
        *self > 0
    }
    fn is_negative(&self) -> bool {
        *self < 0
    }
    fn abs_sub(&self, other: &isize) -> isize {
        if *self <= *other { 0 } else { *self - *other }
    }
}

impl NumSigned for f32 {
    fn abs(&self) -> f32 {
        if *self < 0.0 { -*self } else { *self }
    }
    fn signum(&self) -> f32 {
        self.signum()
    }
    fn is_positive(&self) -> bool {
        *self > 0.0
    }
    fn is_negative(&self) -> bool {
        *self < 0.0
    }
    fn abs_sub(&self, other: &f32) -> f32 {
        if *self <= *other { 0.0 } else { *self - *other }
    }
}

impl NumSigned for f64 {
    fn abs(&self) -> f64 {
        if *self < 0.0 { -*self } else { *self }
    }
    fn signum(&self) -> f64 {
        self.signum()
    }
    fn is_positive(&self) -> bool {
        *self > 0.0
    }
    fn is_negative(&self) -> bool {
        *self < 0.0
    }
    fn abs_sub(&self, other: &f64) -> f64 {
        if *self <= *other { 0.0 } else { *self - *other }
    }
}

/// `num::integer::gcd(a, b)`.
pub fn __num_gcd<T: NumInteger>(a: T, b: T) -> T {
    a.gcd(&b)
}

/// `num::integer::lcm(a, b)`.
pub fn __num_lcm<T: NumInteger>(a: T, b: T) -> T {
    a.lcm(&b)
}

/// `num::zero()`.
pub fn __num_zero<T: NumZero>() -> T {
    T::zero()
}

/// `num::one()`.
pub fn __num_one<T: NumOne>() -> T {
    T::one()
}

/// `num::abs(x)`.
pub fn __num_abs<T: NumSigned>(x: T) -> T {
    x.abs()
}

/// `num::signum(x)`.
pub fn __num_signum<T: NumSigned>(x: T) -> T {
    x.signum()
}

/// `num::pow(base, exp)`: by squaring.
pub fn __num_pow<T: Clone + NumOne + std::ops::Mul<Output = T>>(base: T, exp: usize) -> T {
    let mut result = T::one();
    let mut b = base;
    let mut e = exp;
    while e > 0 {
        if e % 2 == 1 {
            result = result * b.clone();
        }
        e /= 2;
        if e > 0 {
            b = b.clone() * b.clone();
        }
    }
    result
}

/// `num::clamp(x, lo, hi)`.
pub fn __num_clamp<T: PartialOrd>(x: T, lo: T, hi: T) -> T {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

// ---- num-bigint: `BigUint` / `BigInt` over a JS BigInt (`κσ.$bn`). The value is in `__v`
// (typed `u128` in both, so the derives compare, hash and clone it as a BigInt; never cast or
// computed on in Rust, which would wrap it to 128 bits: only `js::__bn_*` makes one).

/// `num::bigint::Sign`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NumBigSign {
    Minus,
    NoSign,
    Plus,
}

impl std::ops::Neg for NumBigSign {
    type Output = NumBigSign;
    fn neg(self) -> NumBigSign {
        match self {
            NumBigSign::Minus => NumBigSign::Plus,
            NumBigSign::NoSign => NumBigSign::NoSign,
            NumBigSign::Plus => NumBigSign::Minus,
        }
    }
}

/// `num::bigint::ParseBigIntError`.
#[derive(Clone, PartialEq, Eq)]
pub struct NumParseBigIntError {
    __empty: bool,
}

impl std::fmt::Debug for NumParseBigIntError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.__empty {
            f.write_str("ParseBigIntError { kind: Empty }")
        } else {
            f.write_str("ParseBigIntError { kind: InvalidDigit }")
        }
    }
}

impl std::fmt::Display for NumParseBigIntError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.__empty {
            f.write_str("cannot parse integer from empty string")
        } else {
            f.write_str("invalid digit found in string")
        }
    }
}

impl std::error::Error for NumParseBigIntError {}

/// `num::Num` (for `from_str_radix`).
pub trait NumNum: Sized {
    type FromStrRadixErr;
    fn from_str_radix(s: &str, radix: u32) -> Result<Self, Self::FromStrRadixErr>;
}

/// `num::bigint::ToBigUint`.
pub trait NumToBigUint {
    fn to_biguint(&self) -> Option<NumBigUint>;
}

/// `num::bigint::ToBigInt`.
pub trait NumToBigInt {
    fn to_bigint(&self) -> Option<NumBigInt>;
}

/// `num::BigUint`: an unsigned integer of any size.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct NumBigUint {
    __v: u128,
}

/// `num::BigInt`: a signed integer of any size.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct NumBigInt {
    __v: u128,
}

/// (What a `BigUint` operator takes on the right: a `BigUint` or an unsigned primitive.)
pub trait NumBigUintOperand {}
impl NumBigUintOperand for NumBigUint {}
impl NumBigUintOperand for &NumBigUint {}

/// (What a `BigInt` operator takes on the right: a `BigInt` or a primitive integer.)
pub trait NumBigIntOperand {}
impl NumBigIntOperand for NumBigInt {}
impl NumBigIntOperand for &NumBigInt {}

/// (A shift amount.)
pub trait NumBigShift {}

impl NumBigShift for u8 {}
impl NumBigShift for u16 {}
impl NumBigShift for u32 {}
impl NumBigShift for u64 {}
impl NumBigShift for u128 {}
impl NumBigShift for usize {}
impl NumBigShift for i8 {}
impl NumBigShift for i16 {}
impl NumBigShift for i32 {}
impl NumBigShift for i64 {}
impl NumBigShift for i128 {}
impl NumBigShift for isize {}
impl NumBigUintOperand for u8 {}
impl NumBigUintOperand for u16 {}
impl NumBigUintOperand for u32 {}
impl NumBigUintOperand for u64 {}
impl NumBigUintOperand for u128 {}
impl NumBigUintOperand for usize {}
impl NumBigIntOperand for u8 {}
impl NumBigIntOperand for u16 {}
impl NumBigIntOperand for u32 {}
impl NumBigIntOperand for u64 {}
impl NumBigIntOperand for u128 {}
impl NumBigIntOperand for usize {}
impl NumBigIntOperand for i8 {}
impl NumBigIntOperand for i16 {}
impl NumBigIntOperand for i32 {}
impl NumBigIntOperand for i64 {}
impl NumBigIntOperand for i128 {}
impl NumBigIntOperand for isize {}

impl<T: NumBigUintOperand> std::ops::Add<T> for NumBigUint {
    type Output = NumBigUint;
    fn add(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::Add<T> for &NumBigUint {
    type Output = NumBigUint;
    fn add(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::AddAssign<T> for NumBigUint {
    fn add_assign(&mut self, o: T) {
        self.__v = js::__bn_op("+", self.__v, o, false);
    }
}
impl<T: NumBigUintOperand> std::ops::Sub<T> for NumBigUint {
    type Output = NumBigUint;
    fn sub(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::Sub<T> for &NumBigUint {
    type Output = NumBigUint;
    fn sub(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::SubAssign<T> for NumBigUint {
    fn sub_assign(&mut self, o: T) {
        self.__v = js::__bn_op("-", self.__v, o, false);
    }
}
impl<T: NumBigUintOperand> std::ops::Mul<T> for NumBigUint {
    type Output = NumBigUint;
    fn mul(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::Mul<T> for &NumBigUint {
    type Output = NumBigUint;
    fn mul(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::MulAssign<T> for NumBigUint {
    fn mul_assign(&mut self, o: T) {
        self.__v = js::__bn_op("*", self.__v, o, false);
    }
}
impl<T: NumBigUintOperand> std::ops::Div<T> for NumBigUint {
    type Output = NumBigUint;
    fn div(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::Div<T> for &NumBigUint {
    type Output = NumBigUint;
    fn div(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::DivAssign<T> for NumBigUint {
    fn div_assign(&mut self, o: T) {
        self.__v = js::__bn_op("/", self.__v, o, false);
    }
}
impl<T: NumBigUintOperand> std::ops::Rem<T> for NumBigUint {
    type Output = NumBigUint;
    fn rem(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::Rem<T> for &NumBigUint {
    type Output = NumBigUint;
    fn rem(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::RemAssign<T> for NumBigUint {
    fn rem_assign(&mut self, o: T) {
        self.__v = js::__bn_op("%", self.__v, o, false);
    }
}
impl<T: NumBigUintOperand> std::ops::BitAnd<T> for NumBigUint {
    type Output = NumBigUint;
    fn bitand(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("&", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::BitAnd<T> for &NumBigUint {
    type Output = NumBigUint;
    fn bitand(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("&", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::BitAndAssign<T> for NumBigUint {
    fn bitand_assign(&mut self, o: T) {
        self.__v = js::__bn_op("&", self.__v, o, false);
    }
}
impl<T: NumBigUintOperand> std::ops::BitOr<T> for NumBigUint {
    type Output = NumBigUint;
    fn bitor(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("|", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::BitOr<T> for &NumBigUint {
    type Output = NumBigUint;
    fn bitor(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("|", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::BitOrAssign<T> for NumBigUint {
    fn bitor_assign(&mut self, o: T) {
        self.__v = js::__bn_op("|", self.__v, o, false);
    }
}
impl<T: NumBigUintOperand> std::ops::BitXor<T> for NumBigUint {
    type Output = NumBigUint;
    fn bitxor(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("^", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::BitXor<T> for &NumBigUint {
    type Output = NumBigUint;
    fn bitxor(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("^", self.__v, o, false) }
    }
}
impl<T: NumBigUintOperand> std::ops::BitXorAssign<T> for NumBigUint {
    fn bitxor_assign(&mut self, o: T) {
        self.__v = js::__bn_op("^", self.__v, o, false);
    }
}
impl<T: NumBigShift> std::ops::Shl<T> for NumBigUint {
    type Output = NumBigUint;
    fn shl(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("<<", self.__v, o, false) }
    }
}
impl<T: NumBigShift> std::ops::Shl<T> for &NumBigUint {
    type Output = NumBigUint;
    fn shl(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("<<", self.__v, o, false) }
    }
}
impl<T: NumBigShift> std::ops::ShlAssign<T> for NumBigUint {
    fn shl_assign(&mut self, o: T) {
        self.__v = js::__bn_op("<<", self.__v, o, false);
    }
}
impl<T: NumBigShift> std::ops::Shr<T> for NumBigUint {
    type Output = NumBigUint;
    fn shr(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op(">>", self.__v, o, false) }
    }
}
impl<T: NumBigShift> std::ops::Shr<T> for &NumBigUint {
    type Output = NumBigUint;
    fn shr(self, o: T) -> NumBigUint {
        NumBigUint { __v: js::__bn_op(">>", self.__v, o, false) }
    }
}
impl<T: NumBigShift> std::ops::ShrAssign<T> for NumBigUint {
    fn shr_assign(&mut self, o: T) {
        self.__v = js::__bn_op(">>", self.__v, o, false);
    }
}
impl From<u8> for NumBigUint {
    fn from(n: u8) -> NumBigUint {
        NumBigUint { __v: js::__bn_of(n) }
    }
}
impl From<u16> for NumBigUint {
    fn from(n: u16) -> NumBigUint {
        NumBigUint { __v: js::__bn_of(n) }
    }
}
impl From<u32> for NumBigUint {
    fn from(n: u32) -> NumBigUint {
        NumBigUint { __v: js::__bn_of(n) }
    }
}
impl From<u64> for NumBigUint {
    fn from(n: u64) -> NumBigUint {
        NumBigUint { __v: js::__bn_of(n) }
    }
}
impl From<u128> for NumBigUint {
    fn from(n: u128) -> NumBigUint {
        NumBigUint { __v: js::__bn_of(n) }
    }
}
impl From<usize> for NumBigUint {
    fn from(n: usize) -> NumBigUint {
        NumBigUint { __v: js::__bn_of(n) }
    }
}
// `2u32 * n` / `10 - &n`: a primitive on the left.
impl std::ops::Add<NumBigUint> for u8 {
    type Output = NumBigUint;
    fn add(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Add<&NumBigUint> for u8 {
    type Output = NumBigUint;
    fn add(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Sub<NumBigUint> for u8 {
    type Output = NumBigUint;
    fn sub(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Sub<&NumBigUint> for u8 {
    type Output = NumBigUint;
    fn sub(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Mul<NumBigUint> for u8 {
    type Output = NumBigUint;
    fn mul(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Mul<&NumBigUint> for u8 {
    type Output = NumBigUint;
    fn mul(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Div<NumBigUint> for u8 {
    type Output = NumBigUint;
    fn div(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Div<&NumBigUint> for u8 {
    type Output = NumBigUint;
    fn div(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Rem<NumBigUint> for u8 {
    type Output = NumBigUint;
    fn rem(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Rem<&NumBigUint> for u8 {
    type Output = NumBigUint;
    fn rem(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Add<NumBigUint> for u16 {
    type Output = NumBigUint;
    fn add(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Add<&NumBigUint> for u16 {
    type Output = NumBigUint;
    fn add(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Sub<NumBigUint> for u16 {
    type Output = NumBigUint;
    fn sub(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Sub<&NumBigUint> for u16 {
    type Output = NumBigUint;
    fn sub(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Mul<NumBigUint> for u16 {
    type Output = NumBigUint;
    fn mul(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Mul<&NumBigUint> for u16 {
    type Output = NumBigUint;
    fn mul(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Div<NumBigUint> for u16 {
    type Output = NumBigUint;
    fn div(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Div<&NumBigUint> for u16 {
    type Output = NumBigUint;
    fn div(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Rem<NumBigUint> for u16 {
    type Output = NumBigUint;
    fn rem(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Rem<&NumBigUint> for u16 {
    type Output = NumBigUint;
    fn rem(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Add<NumBigUint> for u32 {
    type Output = NumBigUint;
    fn add(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Add<&NumBigUint> for u32 {
    type Output = NumBigUint;
    fn add(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Sub<NumBigUint> for u32 {
    type Output = NumBigUint;
    fn sub(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Sub<&NumBigUint> for u32 {
    type Output = NumBigUint;
    fn sub(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Mul<NumBigUint> for u32 {
    type Output = NumBigUint;
    fn mul(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Mul<&NumBigUint> for u32 {
    type Output = NumBigUint;
    fn mul(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Div<NumBigUint> for u32 {
    type Output = NumBigUint;
    fn div(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Div<&NumBigUint> for u32 {
    type Output = NumBigUint;
    fn div(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Rem<NumBigUint> for u32 {
    type Output = NumBigUint;
    fn rem(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Rem<&NumBigUint> for u32 {
    type Output = NumBigUint;
    fn rem(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Add<NumBigUint> for u64 {
    type Output = NumBigUint;
    fn add(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Add<&NumBigUint> for u64 {
    type Output = NumBigUint;
    fn add(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Sub<NumBigUint> for u64 {
    type Output = NumBigUint;
    fn sub(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Sub<&NumBigUint> for u64 {
    type Output = NumBigUint;
    fn sub(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Mul<NumBigUint> for u64 {
    type Output = NumBigUint;
    fn mul(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Mul<&NumBigUint> for u64 {
    type Output = NumBigUint;
    fn mul(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Div<NumBigUint> for u64 {
    type Output = NumBigUint;
    fn div(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Div<&NumBigUint> for u64 {
    type Output = NumBigUint;
    fn div(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Rem<NumBigUint> for u64 {
    type Output = NumBigUint;
    fn rem(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Rem<&NumBigUint> for u64 {
    type Output = NumBigUint;
    fn rem(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Add<NumBigUint> for u128 {
    type Output = NumBigUint;
    fn add(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Add<&NumBigUint> for u128 {
    type Output = NumBigUint;
    fn add(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Sub<NumBigUint> for u128 {
    type Output = NumBigUint;
    fn sub(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Sub<&NumBigUint> for u128 {
    type Output = NumBigUint;
    fn sub(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Mul<NumBigUint> for u128 {
    type Output = NumBigUint;
    fn mul(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Mul<&NumBigUint> for u128 {
    type Output = NumBigUint;
    fn mul(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Div<NumBigUint> for u128 {
    type Output = NumBigUint;
    fn div(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Div<&NumBigUint> for u128 {
    type Output = NumBigUint;
    fn div(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Rem<NumBigUint> for u128 {
    type Output = NumBigUint;
    fn rem(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Rem<&NumBigUint> for u128 {
    type Output = NumBigUint;
    fn rem(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Add<NumBigUint> for usize {
    type Output = NumBigUint;
    fn add(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Add<&NumBigUint> for usize {
    type Output = NumBigUint;
    fn add(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("+", self, o, false) }
    }
}
impl std::ops::Sub<NumBigUint> for usize {
    type Output = NumBigUint;
    fn sub(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Sub<&NumBigUint> for usize {
    type Output = NumBigUint;
    fn sub(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("-", self, o, false) }
    }
}
impl std::ops::Mul<NumBigUint> for usize {
    type Output = NumBigUint;
    fn mul(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Mul<&NumBigUint> for usize {
    type Output = NumBigUint;
    fn mul(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("*", self, o, false) }
    }
}
impl std::ops::Div<NumBigUint> for usize {
    type Output = NumBigUint;
    fn div(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Div<&NumBigUint> for usize {
    type Output = NumBigUint;
    fn div(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("/", self, o, false) }
    }
}
impl std::ops::Rem<NumBigUint> for usize {
    type Output = NumBigUint;
    fn rem(self, o: NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Rem<&NumBigUint> for usize {
    type Output = NumBigUint;
    fn rem(self, o: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_op("%", self, o, false) }
    }
}
impl std::ops::Add<NumBigInt> for u8 {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for u8 {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for u8 {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for u8 {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for u8 {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for u8 {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for u8 {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for u8 {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for u8 {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for u8 {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for u16 {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for u16 {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for u16 {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for u16 {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for u16 {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for u16 {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for u16 {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for u16 {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for u16 {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for u16 {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for u32 {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for u32 {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for u32 {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for u32 {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for u32 {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for u32 {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for u32 {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for u32 {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for u32 {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for u32 {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for u64 {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for u64 {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for u64 {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for u64 {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for u64 {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for u64 {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for u64 {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for u64 {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for u64 {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for u64 {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for u128 {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for u128 {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for u128 {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for u128 {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for u128 {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for u128 {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for u128 {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for u128 {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for u128 {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for u128 {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for usize {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for usize {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for usize {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for usize {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for usize {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for usize {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for usize {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for usize {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for usize {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for usize {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for i8 {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for i8 {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for i8 {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for i8 {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for i8 {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for i8 {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for i8 {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for i8 {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for i8 {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for i8 {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for i16 {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for i16 {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for i16 {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for i16 {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for i16 {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for i16 {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for i16 {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for i16 {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for i16 {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for i16 {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for i32 {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for i32 {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for i32 {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for i32 {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for i32 {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for i32 {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for i32 {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for i32 {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for i32 {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for i32 {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for i64 {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for i64 {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for i64 {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for i64 {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for i64 {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for i64 {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for i64 {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for i64 {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for i64 {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for i64 {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for i128 {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for i128 {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for i128 {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for i128 {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for i128 {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for i128 {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for i128 {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for i128 {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for i128 {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for i128 {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Add<NumBigInt> for isize {
    type Output = NumBigInt;
    fn add(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Add<&NumBigInt> for isize {
    type Output = NumBigInt;
    fn add(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self, o, true) }
    }
}
impl std::ops::Sub<NumBigInt> for isize {
    type Output = NumBigInt;
    fn sub(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Sub<&NumBigInt> for isize {
    type Output = NumBigInt;
    fn sub(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self, o, true) }
    }
}
impl std::ops::Mul<NumBigInt> for isize {
    type Output = NumBigInt;
    fn mul(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Mul<&NumBigInt> for isize {
    type Output = NumBigInt;
    fn mul(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self, o, true) }
    }
}
impl std::ops::Div<NumBigInt> for isize {
    type Output = NumBigInt;
    fn div(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Div<&NumBigInt> for isize {
    type Output = NumBigInt;
    fn div(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self, o, true) }
    }
}
impl std::ops::Rem<NumBigInt> for isize {
    type Output = NumBigInt;
    fn rem(self, o: NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::ops::Rem<&NumBigInt> for isize {
    type Output = NumBigInt;
    fn rem(self, o: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self, o, true) }
    }
}
impl std::fmt::Display for NumBigUint {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 10, "", false);
        Ok(())
    }
}
impl std::fmt::Debug for NumBigUint {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 10, "", false);
        Ok(())
    }
}
impl std::fmt::LowerHex for NumBigUint {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 16, "0x", false);
        Ok(())
    }
}
impl std::fmt::UpperHex for NumBigUint {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 16, "0x", true);
        Ok(())
    }
}
impl std::fmt::Binary for NumBigUint {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 2, "0b", false);
        Ok(())
    }
}
impl std::fmt::Octal for NumBigUint {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 8, "0o", false);
        Ok(())
    }
}
impl std::str::FromStr for NumBigUint {
    type Err = NumParseBigIntError;
    fn from_str(s: &str) -> Result<NumBigUint, NumParseBigIntError> {
        NumBigUint::from_str_radix(s, 10)
    }
}

impl NumNum for NumBigUint {
    type FromStrRadixErr = NumParseBigIntError;
    fn from_str_radix(s: &str, radix: u32) -> Result<NumBigUint, NumParseBigIntError> {
        match js::__bn_parse(s, radix, false) {
            Some(v) => Ok(NumBigUint { __v: v }),
            None => Err(NumParseBigIntError { __empty: js::__bn_parse_empty(s, false) }),
        }
    }
}

impl NumZero for NumBigUint {
    fn zero() -> NumBigUint {
        NumBigUint { __v: 0 }
    }
    fn is_zero(&self) -> bool {
        self.__v == 0
    }
}

impl NumOne for NumBigUint {
    fn one() -> NumBigUint {
        NumBigUint { __v: 1 }
    }
    fn is_one(&self) -> bool {
        self.__v == 1
    }
}

impl NumInteger for NumBigUint {
    fn gcd(&self, other: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_fn("gcd", self.__v, other.__v, false) }
    }
    fn lcm(&self, other: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_fn("lcm", self.__v, other.__v, false) }
    }
    fn div_floor(&self, other: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_fn("div_floor", self.__v, other.__v, false) }
    }
    fn mod_floor(&self, other: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_fn("mod_floor", self.__v, other.__v, false) }
    }
    fn is_even(&self) -> bool {
        !js::__bn_bit(self.__v, 0)
    }
    fn is_odd(&self) -> bool {
        js::__bn_bit(self.__v, 0)
    }
    fn is_multiple_of(&self, other: &NumBigUint) -> bool {
        if other.__v == 0 {
            self.__v == 0
        } else {
            js::__bn_op("%", self.__v, other.__v, false) == 0
        }
    }
    fn div_rem(&self, other: &NumBigUint) -> (NumBigUint, NumBigUint) {
        (
            NumBigUint { __v: js::__bn_op("/", self.__v, other.__v, false) },
            NumBigUint { __v: js::__bn_op("%", self.__v, other.__v, false) },
        )
    }
}

impl NumToPrimitive for NumBigUint {
    fn to_i64(&self) -> Option<i64> {
        js::__bn_to_i64(self.__v, -9223372036854775808, 9223372036854775807).map(|x| x as i64)
    }
    fn to_u64(&self) -> Option<u64> {
        js::__bn_to_u64(self.__v, 0, 18446744073709551615).map(|x| x as u64)
    }
    fn to_i32(&self) -> Option<i32> {
        js::__bn_to(self.__v, -2147483648, 2147483647).map(|x| x as i32)
    }
    fn to_u32(&self) -> Option<u32> {
        js::__bn_to(self.__v, 0, 4294967295).map(|x| x as u32)
    }
    fn to_usize(&self) -> Option<usize> {
        js::__bn_to_u64(self.__v, 0, 18446744073709551615).map(|x| x as usize)
    }
    fn to_isize(&self) -> Option<isize> {
        js::__bn_to_i64(self.__v, -9223372036854775808, 9223372036854775807).map(|x| x as isize)
    }
    fn to_u8(&self) -> Option<u8> {
        js::__bn_to(self.__v, 0, 255).map(|x| x as u8)
    }
    fn to_i8(&self) -> Option<i8> {
        js::__bn_to(self.__v, -128, 127).map(|x| x as i8)
    }
    fn to_u16(&self) -> Option<u16> {
        js::__bn_to(self.__v, 0, 65535).map(|x| x as u16)
    }
    fn to_i16(&self) -> Option<i16> {
        js::__bn_to(self.__v, -32768, 32767).map(|x| x as i16)
    }
    fn to_f64(&self) -> Option<f64> {
        Some(js::__bn_to_f64(self.__v))
    }
    fn to_f32(&self) -> Option<f32> {
        Some(js::__bn_to_f64(self.__v) as f32)
    }
}

impl std::iter::Sum for NumBigUint {
    fn sum<I: Iterator<Item = NumBigUint>>(iter: I) -> NumBigUint {
        let mut acc = NumBigUint { __v: 0 };
        for x in iter {
            acc.__v = js::__bn_op("+", acc.__v, x.__v, false);
        }
        acc
    }
}

impl<'a> std::iter::Sum<&'a NumBigUint> for NumBigUint {
    fn sum<I: Iterator<Item = &'a NumBigUint>>(iter: I) -> NumBigUint {
        let mut acc = NumBigUint { __v: 0 };
        for x in iter {
            acc.__v = js::__bn_op("+", acc.__v, x.__v, false);
        }
        acc
    }
}

impl std::iter::Product for NumBigUint {
    fn product<I: Iterator<Item = NumBigUint>>(iter: I) -> NumBigUint {
        let mut acc = NumBigUint { __v: 1 };
        for x in iter {
            acc.__v = js::__bn_op("*", acc.__v, x.__v, false);
        }
        acc
    }
}

impl<'a> std::iter::Product<&'a NumBigUint> for NumBigUint {
    fn product<I: Iterator<Item = &'a NumBigUint>>(iter: I) -> NumBigUint {
        let mut acc = NumBigUint { __v: 1 };
        for x in iter {
            acc.__v = js::__bn_op("*", acc.__v, x.__v, false);
        }
        acc
    }
}

impl NumBigUint {
    /// `to_str_radix`: the digits in `radix` (2..=36), lowercase.
    pub fn to_str_radix(&self, radix: u32) -> String {
        js::__bn_str(self.__v, radix)
    }
    pub fn pow(&self, exponent: u32) -> NumBigUint {
        NumBigUint { __v: js::__bn_fn("pow", self.__v, exponent, false) }
    }
    pub fn modpow(&self, exponent: &NumBigUint, modulus: &NumBigUint) -> NumBigUint {
        NumBigUint { __v: js::__bn_modpow(self.__v, exponent.__v, modulus.__v, false) }
    }
    /// The integer square root, rounded down.
    pub fn sqrt(&self) -> NumBigUint {
        NumBigUint { __v: js::__bn_fn("sqrt", self.__v, 0u32, false) }
    }
    pub fn cbrt(&self) -> NumBigUint {
        NumBigUint { __v: js::__bn_fn("cbrt", self.__v, 0u32, false) }
    }
    pub fn nth_root(&self, n: u32) -> NumBigUint {
        NumBigUint { __v: js::__bn_fn("nth_root", self.__v, n, false) }
    }
    /// How many bits the magnitude takes (0 for zero).
    pub fn bits(&self) -> u64 {
        js::__bn_num("bits", self.__v)
    }
    pub fn trailing_zeros(&self) -> Option<u64> {
        js::__bn_num_opt("trailing_zeros", self.__v)
    }
    pub fn bit(&self, bit: u64) -> bool {
        js::__bn_bit(self.__v, bit)
    }
    pub fn set_bit(&mut self, bit: u64, value: bool) {
        self.__v = js::__bn_set_bit(self.__v, bit, value);
    }
}

impl<T: NumBigIntOperand> std::ops::Add<T> for NumBigInt {
    type Output = NumBigInt;
    fn add(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::Add<T> for &NumBigInt {
    type Output = NumBigInt;
    fn add(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("+", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::AddAssign<T> for NumBigInt {
    fn add_assign(&mut self, o: T) {
        self.__v = js::__bn_op("+", self.__v, o, true);
    }
}
impl<T: NumBigIntOperand> std::ops::Sub<T> for NumBigInt {
    type Output = NumBigInt;
    fn sub(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::Sub<T> for &NumBigInt {
    type Output = NumBigInt;
    fn sub(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("-", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::SubAssign<T> for NumBigInt {
    fn sub_assign(&mut self, o: T) {
        self.__v = js::__bn_op("-", self.__v, o, true);
    }
}
impl<T: NumBigIntOperand> std::ops::Mul<T> for NumBigInt {
    type Output = NumBigInt;
    fn mul(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::Mul<T> for &NumBigInt {
    type Output = NumBigInt;
    fn mul(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("*", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::MulAssign<T> for NumBigInt {
    fn mul_assign(&mut self, o: T) {
        self.__v = js::__bn_op("*", self.__v, o, true);
    }
}
impl<T: NumBigIntOperand> std::ops::Div<T> for NumBigInt {
    type Output = NumBigInt;
    fn div(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::Div<T> for &NumBigInt {
    type Output = NumBigInt;
    fn div(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("/", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::DivAssign<T> for NumBigInt {
    fn div_assign(&mut self, o: T) {
        self.__v = js::__bn_op("/", self.__v, o, true);
    }
}
impl<T: NumBigIntOperand> std::ops::Rem<T> for NumBigInt {
    type Output = NumBigInt;
    fn rem(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::Rem<T> for &NumBigInt {
    type Output = NumBigInt;
    fn rem(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("%", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::RemAssign<T> for NumBigInt {
    fn rem_assign(&mut self, o: T) {
        self.__v = js::__bn_op("%", self.__v, o, true);
    }
}
impl<T: NumBigIntOperand> std::ops::BitAnd<T> for NumBigInt {
    type Output = NumBigInt;
    fn bitand(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("&", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::BitAnd<T> for &NumBigInt {
    type Output = NumBigInt;
    fn bitand(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("&", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::BitAndAssign<T> for NumBigInt {
    fn bitand_assign(&mut self, o: T) {
        self.__v = js::__bn_op("&", self.__v, o, true);
    }
}
impl<T: NumBigIntOperand> std::ops::BitOr<T> for NumBigInt {
    type Output = NumBigInt;
    fn bitor(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("|", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::BitOr<T> for &NumBigInt {
    type Output = NumBigInt;
    fn bitor(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("|", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::BitOrAssign<T> for NumBigInt {
    fn bitor_assign(&mut self, o: T) {
        self.__v = js::__bn_op("|", self.__v, o, true);
    }
}
impl<T: NumBigIntOperand> std::ops::BitXor<T> for NumBigInt {
    type Output = NumBigInt;
    fn bitxor(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("^", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::BitXor<T> for &NumBigInt {
    type Output = NumBigInt;
    fn bitxor(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("^", self.__v, o, true) }
    }
}
impl<T: NumBigIntOperand> std::ops::BitXorAssign<T> for NumBigInt {
    fn bitxor_assign(&mut self, o: T) {
        self.__v = js::__bn_op("^", self.__v, o, true);
    }
}
impl<T: NumBigShift> std::ops::Shl<T> for NumBigInt {
    type Output = NumBigInt;
    fn shl(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("<<", self.__v, o, true) }
    }
}
impl<T: NumBigShift> std::ops::Shl<T> for &NumBigInt {
    type Output = NumBigInt;
    fn shl(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("<<", self.__v, o, true) }
    }
}
impl<T: NumBigShift> std::ops::ShlAssign<T> for NumBigInt {
    fn shl_assign(&mut self, o: T) {
        self.__v = js::__bn_op("<<", self.__v, o, true);
    }
}
impl<T: NumBigShift> std::ops::Shr<T> for NumBigInt {
    type Output = NumBigInt;
    fn shr(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op(">>", self.__v, o, true) }
    }
}
impl<T: NumBigShift> std::ops::Shr<T> for &NumBigInt {
    type Output = NumBigInt;
    fn shr(self, o: T) -> NumBigInt {
        NumBigInt { __v: js::__bn_op(">>", self.__v, o, true) }
    }
}
impl<T: NumBigShift> std::ops::ShrAssign<T> for NumBigInt {
    fn shr_assign(&mut self, o: T) {
        self.__v = js::__bn_op(">>", self.__v, o, true);
    }
}
impl From<u8> for NumBigInt {
    fn from(n: u8) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<u16> for NumBigInt {
    fn from(n: u16) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<u32> for NumBigInt {
    fn from(n: u32) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<u64> for NumBigInt {
    fn from(n: u64) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<u128> for NumBigInt {
    fn from(n: u128) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<usize> for NumBigInt {
    fn from(n: usize) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<i8> for NumBigInt {
    fn from(n: i8) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<i16> for NumBigInt {
    fn from(n: i16) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<i32> for NumBigInt {
    fn from(n: i32) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<i64> for NumBigInt {
    fn from(n: i64) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<i128> for NumBigInt {
    fn from(n: i128) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl From<isize> for NumBigInt {
    fn from(n: isize) -> NumBigInt {
        NumBigInt { __v: js::__bn_of(n) }
    }
}
impl std::fmt::Display for NumBigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 10, "", false);
        Ok(())
    }
}
impl std::fmt::Debug for NumBigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 10, "", false);
        Ok(())
    }
}
impl std::fmt::LowerHex for NumBigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 16, "0x", false);
        Ok(())
    }
}
impl std::fmt::UpperHex for NumBigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 16, "0x", true);
        Ok(())
    }
}
impl std::fmt::Binary for NumBigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 2, "0b", false);
        Ok(())
    }
}
impl std::fmt::Octal for NumBigInt {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        js::__bn_fmt(f, self.__v, 8, "0o", false);
        Ok(())
    }
}
impl std::str::FromStr for NumBigInt {
    type Err = NumParseBigIntError;
    fn from_str(s: &str) -> Result<NumBigInt, NumParseBigIntError> {
        NumBigInt::from_str_radix(s, 10)
    }
}

impl NumNum for NumBigInt {
    type FromStrRadixErr = NumParseBigIntError;
    fn from_str_radix(s: &str, radix: u32) -> Result<NumBigInt, NumParseBigIntError> {
        match js::__bn_parse(s, radix, true) {
            Some(v) => Ok(NumBigInt { __v: v }),
            None => Err(NumParseBigIntError { __empty: js::__bn_parse_empty(s, true) }),
        }
    }
}

impl NumZero for NumBigInt {
    fn zero() -> NumBigInt {
        NumBigInt { __v: 0 }
    }
    fn is_zero(&self) -> bool {
        self.__v == 0
    }
}

impl NumOne for NumBigInt {
    fn one() -> NumBigInt {
        NumBigInt { __v: 1 }
    }
    fn is_one(&self) -> bool {
        self.__v == 1
    }
}

impl NumInteger for NumBigInt {
    fn gcd(&self, other: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_fn("gcd", self.__v, other.__v, true) }
    }
    fn lcm(&self, other: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_fn("lcm", self.__v, other.__v, true) }
    }
    fn div_floor(&self, other: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_fn("div_floor", self.__v, other.__v, true) }
    }
    fn mod_floor(&self, other: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_fn("mod_floor", self.__v, other.__v, true) }
    }
    fn is_even(&self) -> bool {
        !js::__bn_bit(self.__v, 0)
    }
    fn is_odd(&self) -> bool {
        js::__bn_bit(self.__v, 0)
    }
    fn is_multiple_of(&self, other: &NumBigInt) -> bool {
        if other.__v == 0 {
            self.__v == 0
        } else {
            js::__bn_op("%", self.__v, other.__v, true) == 0
        }
    }
    fn div_rem(&self, other: &NumBigInt) -> (NumBigInt, NumBigInt) {
        (
            NumBigInt { __v: js::__bn_op("/", self.__v, other.__v, true) },
            NumBigInt { __v: js::__bn_op("%", self.__v, other.__v, true) },
        )
    }
}

impl NumToPrimitive for NumBigInt {
    fn to_i64(&self) -> Option<i64> {
        js::__bn_to_i64(self.__v, -9223372036854775808, 9223372036854775807).map(|x| x as i64)
    }
    fn to_u64(&self) -> Option<u64> {
        js::__bn_to_u64(self.__v, 0, 18446744073709551615).map(|x| x as u64)
    }
    fn to_i32(&self) -> Option<i32> {
        js::__bn_to(self.__v, -2147483648, 2147483647).map(|x| x as i32)
    }
    fn to_u32(&self) -> Option<u32> {
        js::__bn_to(self.__v, 0, 4294967295).map(|x| x as u32)
    }
    fn to_usize(&self) -> Option<usize> {
        js::__bn_to_u64(self.__v, 0, 18446744073709551615).map(|x| x as usize)
    }
    fn to_isize(&self) -> Option<isize> {
        js::__bn_to_i64(self.__v, -9223372036854775808, 9223372036854775807).map(|x| x as isize)
    }
    fn to_u8(&self) -> Option<u8> {
        js::__bn_to(self.__v, 0, 255).map(|x| x as u8)
    }
    fn to_i8(&self) -> Option<i8> {
        js::__bn_to(self.__v, -128, 127).map(|x| x as i8)
    }
    fn to_u16(&self) -> Option<u16> {
        js::__bn_to(self.__v, 0, 65535).map(|x| x as u16)
    }
    fn to_i16(&self) -> Option<i16> {
        js::__bn_to(self.__v, -32768, 32767).map(|x| x as i16)
    }
    fn to_f64(&self) -> Option<f64> {
        Some(js::__bn_to_f64(self.__v))
    }
    fn to_f32(&self) -> Option<f32> {
        Some(js::__bn_to_f64(self.__v) as f32)
    }
}

impl std::iter::Sum for NumBigInt {
    fn sum<I: Iterator<Item = NumBigInt>>(iter: I) -> NumBigInt {
        let mut acc = NumBigInt { __v: 0 };
        for x in iter {
            acc.__v = js::__bn_op("+", acc.__v, x.__v, true);
        }
        acc
    }
}

impl<'a> std::iter::Sum<&'a NumBigInt> for NumBigInt {
    fn sum<I: Iterator<Item = &'a NumBigInt>>(iter: I) -> NumBigInt {
        let mut acc = NumBigInt { __v: 0 };
        for x in iter {
            acc.__v = js::__bn_op("+", acc.__v, x.__v, true);
        }
        acc
    }
}

impl std::iter::Product for NumBigInt {
    fn product<I: Iterator<Item = NumBigInt>>(iter: I) -> NumBigInt {
        let mut acc = NumBigInt { __v: 1 };
        for x in iter {
            acc.__v = js::__bn_op("*", acc.__v, x.__v, true);
        }
        acc
    }
}

impl<'a> std::iter::Product<&'a NumBigInt> for NumBigInt {
    fn product<I: Iterator<Item = &'a NumBigInt>>(iter: I) -> NumBigInt {
        let mut acc = NumBigInt { __v: 1 };
        for x in iter {
            acc.__v = js::__bn_op("*", acc.__v, x.__v, true);
        }
        acc
    }
}

impl NumBigInt {
    /// `to_str_radix`: the digits in `radix` (2..=36), lowercase.
    pub fn to_str_radix(&self, radix: u32) -> String {
        js::__bn_str(self.__v, radix)
    }
    pub fn pow(&self, exponent: u32) -> NumBigInt {
        NumBigInt { __v: js::__bn_fn("pow", self.__v, exponent, true) }
    }
    pub fn modpow(&self, exponent: &NumBigInt, modulus: &NumBigInt) -> NumBigInt {
        NumBigInt { __v: js::__bn_modpow(self.__v, exponent.__v, modulus.__v, true) }
    }
    /// The integer square root, rounded down.
    pub fn sqrt(&self) -> NumBigInt {
        NumBigInt { __v: js::__bn_fn("sqrt", self.__v, 0u32, true) }
    }
    pub fn cbrt(&self) -> NumBigInt {
        NumBigInt { __v: js::__bn_fn("cbrt", self.__v, 0u32, true) }
    }
    pub fn nth_root(&self, n: u32) -> NumBigInt {
        NumBigInt { __v: js::__bn_fn("nth_root", self.__v, n, true) }
    }
    /// How many bits the magnitude takes (0 for zero).
    pub fn bits(&self) -> u64 {
        js::__bn_num("bits", self.__v)
    }
    pub fn trailing_zeros(&self) -> Option<u64> {
        js::__bn_num_opt("trailing_zeros", self.__v)
    }
    pub fn bit(&self, bit: u64) -> bool {
        js::__bn_bit(self.__v, bit)
    }
    pub fn set_bit(&mut self, bit: u64, value: bool) {
        self.__v = js::__bn_set_bit(self.__v, bit, value);
    }
}

impl NumBigUint {
    pub fn count_ones(&self) -> u64 {
        js::__bn_num("count_ones", self.__v)
    }
}

impl NumBigInt {
    pub fn sign(&self) -> NumBigSign {
        if self.__v < 0 {
            NumBigSign::Minus
        } else if self.__v == 0 {
            NumBigSign::NoSign
        } else {
            NumBigSign::Plus
        }
    }
    pub fn from_biguint(sign: NumBigSign, n: NumBigUint) -> NumBigInt {
        match sign {
            NumBigSign::Minus => NumBigInt { __v: js::__bn_op("neg", n.__v, 0u32, true) },
            NumBigSign::NoSign => NumBigInt { __v: 0 },
            NumBigSign::Plus => NumBigInt { __v: n.__v },
        }
    }
    pub fn into_parts(self) -> (NumBigSign, NumBigUint) {
        (self.sign(), self.unsigned_abs())
    }
    pub fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(self.__v).map(|v| NumBigUint { __v: v })
    }
    pub fn unsigned_abs(&self) -> NumBigUint {
        NumBigUint { __v: js::__bn_fn("abs", self.__v, 0u32, true) }
    }
    pub fn magnitude(&self) -> NumBigUint {
        self.unsigned_abs()
    }
}

impl From<NumBigUint> for NumBigInt {
    fn from(n: NumBigUint) -> NumBigInt {
        NumBigInt { __v: n.__v }
    }
}

impl std::ops::Neg for NumBigInt {
    type Output = NumBigInt;
    fn neg(self) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("neg", self.__v, 0u32, true) }
    }
}

impl std::ops::Neg for &NumBigInt {
    type Output = NumBigInt;
    fn neg(self) -> NumBigInt {
        NumBigInt { __v: js::__bn_op("neg", self.__v, 0u32, true) }
    }
}

impl NumSigned for NumBigInt {
    fn abs(&self) -> NumBigInt {
        NumBigInt { __v: js::__bn_fn("abs", self.__v, 0u32, true) }
    }
    fn signum(&self) -> NumBigInt {
        NumBigInt { __v: js::__bn_fn("signum", self.__v, 0u32, true) }
    }
    fn is_positive(&self) -> bool {
        self.__v > 0
    }
    fn is_negative(&self) -> bool {
        self.__v < 0
    }
    fn abs_sub(&self, other: &NumBigInt) -> NumBigInt {
        if self.__v <= other.__v {
            NumBigInt { __v: 0 }
        } else {
            NumBigInt { __v: js::__bn_op("-", self.__v, other.__v, true) }
        }
    }
}

impl NumToBigUint for NumBigUint {
    fn to_biguint(&self) -> Option<NumBigUint> {
        Some(self.clone())
    }
}

impl NumToBigInt for NumBigUint {
    fn to_bigint(&self) -> Option<NumBigInt> {
        Some(NumBigInt { __v: self.__v })
    }
}

impl NumToBigInt for NumBigInt {
    fn to_bigint(&self) -> Option<NumBigInt> {
        Some(self.clone())
    }
}

impl NumToBigUint for u8 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for u8 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for u16 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for u16 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for u32 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for u32 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for u64 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for u64 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for u128 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for u128 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for usize {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for usize {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for i8 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for i8 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for i16 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for i16 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for i32 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for i32 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for i64 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for i64 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for i128 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for i128 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for isize {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for isize {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for f32 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for f32 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}
impl NumToBigUint for f64 {
    fn to_biguint(&self) -> Option<NumBigUint> {
        js::__bn_to_unsigned(*self).map(|v| NumBigUint { __v: v })
    }
}
impl NumToBigInt for f64 {
    fn to_bigint(&self) -> Option<NumBigInt> {
        js::__bn_to_signed(*self).map(|v| NumBigInt { __v: v })
    }
}

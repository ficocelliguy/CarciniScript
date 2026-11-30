// `impl fmt::UpperHex` / `LowerHex` / `Octal` / `Binary` / `LowerExp` for your types, `{:X}` and
// friends through a type parameter bounded by them, `fmt::UpperHex::fmt(&x, f)` delegation with
// the caller's spec, and `Formatter::align()`.
use std::fmt;

#[derive(Clone, Copy)]
struct Flags(u32);

impl fmt::UpperHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::UpperHex::fmt(&self.0, f)
    }
}
impl fmt::LowerHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "flags:{:x}", self.0)
    }
}
impl fmt::Octal for Flags {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Octal::fmt(&self.0, f)
    }
}
impl fmt::Binary for Flags {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::Binary::fmt(&self.0, f)
    }
}
impl fmt::Debug for Flags {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Flags({:#x})", self.0)
    }
}

struct Meters(f64);
impl fmt::LowerExp for Meters {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::LowerExp::fmt(&self.0, f)?;
        write!(f, " m")
    }
}

struct Small(i8);
impl fmt::UpperHex for Small {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        fmt::UpperHex::fmt(&self.0, f)
    }
}

fn case<T: fmt::Debug + fmt::UpperHex + fmt::LowerHex + fmt::Octal + fmt::Binary>(value: T) {
    println!("{:?} {:X} {:x} {:o} {:b}", value, value, value, value, value);
    println!("[{:>8X}] [{:#06x}] [{:<6o}]", value, value, value);
}

struct Cell(&'static str);
impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let side = match f.align() {
            Some(fmt::Alignment::Left) => "left",
            Some(fmt::Alignment::Right) => "right",
            Some(fmt::Alignment::Center) => "center",
            None => "none",
        };
        write!(f, "{}:{}", self.0, side)
    }
}

fn main() {
    case(26u8);
    case(300u32);
    case(Flags(0xbeef));
    println!("{:X} {:#010X} {:b}", Flags(255), Flags(255), Flags(5));
    println!("{:e} {:.2e}", Meters(1234.5), Meters(0.00321));
    println!("{:X} {:#X}", Small(-1), Small(-128));
    println!("{} {:<4} {:>4} {:^4}", Cell("a"), Cell("b"), Cell("c"), Cell("d"));
}

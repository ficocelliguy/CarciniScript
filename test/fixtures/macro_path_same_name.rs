// A path-qualified macro call (`types::make!`) picks the macro of that module, even inside a
// same-named macro of another module (which would otherwise expand itself forever).
mod types {
    macro_rules! make {
        ($n:ident) => {
            #[derive(Debug)]
            pub struct $n;
        };
    }
    pub(crate) use make;
}

macro_rules! make {
    ($n:ident) => {
        types::make!($n);
        impl $n {
            fn hi(&self) -> u8 {
                1
            }
        }
    };
}

make!(A);
make!(B);

fn main() {
    println!("{} {} {:?}", A.hi(), B.hi(), A);
}

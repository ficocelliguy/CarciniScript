#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: i32,
}

pub mod shapes {
    pub struct Circle {
        pub r: i32,
    }
}

#[derive(Debug)]
pub enum Kind {
    Big,
    Small,
}

pub const ORIGIN: i32 = 7;

pub fn area(r: i32) -> i32 {
    3 * r * r
}

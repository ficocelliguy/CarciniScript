#[derive(Debug)]
pub enum Error {
    Neg,
}

pub struct Square {
    pub side: u32,
}

pub fn area(x: i32) -> i32 {
    x * x
}

pub fn check(x: i32) -> Result<i32, Error> {
    if x < 0 { Err(Error::Neg) } else { Ok(area(x)) }
}

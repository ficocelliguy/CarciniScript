pub mod shapes {
    pub struct Circle {
        pub r: i32,
    }

    pub fn unit() -> Circle {
        Circle { r: 1 }
    }
}

pub mod a {
    pub mod b {
        #[derive(Debug)]
        pub struct X(pub u8);
    }
}

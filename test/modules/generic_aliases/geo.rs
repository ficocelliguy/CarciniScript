#[derive(Debug)]
pub struct Point<T> {
    pub x: T,
    pub y: T,
}

pub type Pair<T> = (T, T);
pub type Points<T> = Vec<Point<T>>;

pub fn norm1(p: &Points<i32>) -> i32 {
    p.iter().map(|q| q.x.abs() + q.y.abs()).sum()
}

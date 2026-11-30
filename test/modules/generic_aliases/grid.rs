use std::collections::HashMap;

pub type Row<T> = Vec<T>;
pub type Grid<T> = Vec<Row<T>>;
pub type Named<T> = HashMap<String, Grid<T>>;

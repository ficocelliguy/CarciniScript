#![allow(dead_code)]
use mac::Shapes;

#[derive(Shapes)]
struct Config {
    #[default(8080)]
    port: u16,
    #[default("localhost")]
    host: Option<String>,
    #[default(2 * 3 + 1)]
    tags: Vec<Option<u8>>,
    #[default(Vec::new())]
    pairs: std::vec::Vec<(u8, &'static str)>,
    #[default(DEFAULT_GRID)]
    grid: [[u8; 3]; 2],
    #[default(String::from("x").len())]
    name: &'static mut [char],
    #[default(-1)]
    raw: std::collections::HashMap<String, Box<dyn Fn(u8) -> u8>>,
    #[default(Some(1).unwrap_or(2))]
    unit: (),
}

fn main() {
    for s in Config::shapes() {
        println!("{s}");
    }
}

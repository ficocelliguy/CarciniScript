// Functions taking arrays, called with `try_into()` results from `main.rs`.
pub fn word(b: [u8; 4]) -> u32 {
    u32::from_le_bytes(b)
}

pub fn pair(p: Option<[u8; 2]>) -> usize {
    p.map_or(0, |a| a.len())
}

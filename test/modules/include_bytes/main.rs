// `include_bytes!` in a file with no `include_str!`: the file next to the script as a byte array.
static TABLE: &[u8] = include_bytes!("table.txt");

fn checksum(b: &[u8]) -> u32 {
    b.iter().map(|&x| x as u32).sum()
}

fn main() {
    println!("{} {}", TABLE.len(), checksum(TABLE));
    let lines: Vec<&[u8]> = TABLE.split(|&b| b == b'\n').filter(|l| !l.is_empty()).collect();
    println!("{:?}", lines);
    println!("{}", include_bytes!("table.txt")[0] as char);
}

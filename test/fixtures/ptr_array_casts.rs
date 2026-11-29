// Array decay (`*mut [T; N]` to `*mut T`) and reading a fixed-size chunk out of a buffer with
// `cast::<[T; N]>().read()`, as aho-corasick does.
fn chunk3(bytes: &[u8], at: usize) -> [u8; 3] {
    unsafe { bytes.as_ptr().add(at).cast::<[u8; 3]>().read() }
}

fn main() {
    let mut arr = [1i32, 2, 3, 4];
    let pa = &mut arr as *mut [i32; 4];
    let first = pa as *mut i32;
    unsafe {
        *first = 10;
        *first.add(3) += 30;
        println!("{:?}", *pa);
    }
    println!("{:?}", arr);

    let grid = [[1u8, 2], [3, 4]];
    let row = &grid[1] as *const [u8; 2];
    let cell = row.cast::<u8>();
    println!("{} {}", unsafe { *cell }, unsafe { *cell.add(1) });

    let data = b"abcdefgh".to_vec();
    println!("{:?} {:?}", chunk3(&data, 0), chunk3(&data, 5));
    let words = vec![100u16, 200, 300, 400, 500];
    let pair = unsafe { words.as_ptr().add(1).cast::<[u16; 2]>().read() };
    println!("{:?}", pair);
    let mut out = vec![0u16; 4];
    unsafe {
        out.as_mut_ptr().add(1).cast::<[u16; 2]>().write([7, 8]);
    }
    println!("{:?}", out);
}

// `usize::wrapping_sub` / `wrapping_add_signed` below zero wrap to near 2^64, so the grid idiom
// `let nr = r.wrapping_sub(1); if nr < h { .. }` skips the edge, and `v.get(i)` is `None`.
fn neighbor_sum(grid: &[Vec<i32>], r: usize, c: usize) -> i32 {
    let (h, w) = (grid.len(), grid[0].len());
    let mut sum = 0;
    for (dr, dc) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
        let nr = r.wrapping_add_signed(dr);
        let nc = c.wrapping_add_signed(dc);
        if nr < h && nc < w {
            sum += grid[nr][nc];
        }
    }
    sum
}

fn main() {
    let grid = vec![vec![1, 2, 3], vec![4, 5, 6]];
    let mut total = 0;
    for r in 0..grid.len() {
        for c in 0..grid[0].len() {
            total += neighbor_sum(&grid, r, c);
            let up = r.wrapping_sub(1);
            if up < grid.len() {
                total += 100 * grid[up][c];
            }
            if let Some(row) = grid.get(c.wrapping_sub(1)) {
                total += 1000 * row[0];
            }
        }
    }
    println!("{total}");
    let i = 0usize;
    println!("{} {}", i.wrapping_sub(1) > 1 << 40, 0u64.wrapping_sub(1) > u32::MAX as u64);
    println!("{:?}", [7, 8, 9].get(i.wrapping_sub(1)));
    println!("{}", 5usize.wrapping_sub(3).wrapping_add(1));
    println!("{}", 0usize.wrapping_neg());
}

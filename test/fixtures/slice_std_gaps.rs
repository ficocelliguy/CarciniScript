// Slice methods from the std-gaps survey: chunk_by, rchunks(_exact), splitn / rsplitn with a
// predicate, select_nth_unstable(_by/_by_key), split_first_chunk / as_chunks, get_disjoint_mut,
// extract_if.
#[derive(Debug)]
struct P { n: i32 }
fn main() {
    let v = vec![1, 1, 2, 3, 3, 3, 4];
    let g: Vec<Vec<i32>> = v.chunk_by(|a, b| a == b).map(|c| c.to_vec()).collect();
    println!("{:?}", g);
    let w = [1, 2, 3, 4, 5];
    let r: Vec<&[i32]> = w.rchunks(2).collect();
    println!("{:?}", r);
    let re: Vec<&[i32]> = w.rchunks_exact(2).collect();
    println!("{:?} {:?}", re, w.rchunks_exact(2).remainder());
    let mut s = vec![5, 1, 4, 2, 3];
    let (_, m, _) = s.select_nth_unstable(2);
    println!("{}", m);
    println!("{}", s[2]);
    let mut t = vec![9, 7, 8, 1];
    t.select_nth_unstable_by(1, |a, b| b.cmp(a));
    println!("{}", t[1]);
    t.select_nth_unstable_by_key(0, |x| *x);
    println!("{}", t[0]);
    let a = [1u8, 2, 3, 4, 5];
    if let Some((h, rest)) = a.split_first_chunk::<2>() {
        println!("{:?} {:?}", h, rest);
    }
    if let Some((rest, tl)) = a.split_last_chunk::<2>() {
        println!("{:?} {:?}", rest, tl);
    }
    let (ch, rem) = a.as_chunks::<2>();
    println!("{:?} {:?}", ch, rem);
    let mut d = vec![P { n: 10 }, P { n: 20 }, P { n: 30 }];
    if let Ok([x, y]) = d.get_disjoint_mut([0, 2]) {
        x.n += y.n;
        std::mem::swap(x, y);
    }
    println!("{:?}", d);
    println!("{:?} {:?}", d.get_disjoint_mut([0, 0]).err(), d.get_disjoint_mut([1, 3]).err());
    if let Err(e) = d.get_disjoint_mut([2, 2]) { println!("{}", e); }
    let mut e = vec![1, 2, 3, 4, 5, 6];
    let evens: Vec<i32> = e.extract_if(.., |x| *x % 2 == 0).collect();
    println!("{:?} {:?}", evens, e);
    let p = [1, 0, 2, 0, 3];
    let sp: Vec<&[i32]> = p.splitn(2, |x| *x == 0).collect();
    println!("{:?}", sp);
    let rsp: Vec<&[i32]> = p.rsplitn(2, |x| *x == 0).collect();
    println!("{:?}", rsp);
}

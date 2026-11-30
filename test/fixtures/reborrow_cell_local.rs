// A reborrow `let r2 = &mut *r;` of a `&mut` local to a number or string shares its cell.
fn main() {
    let mut s = String::from("x");
    let rs: &mut String = &mut s;
    let rr = &mut *rs;
    rr.push('y');
    println!("{}", s);
    let mut n = 1;
    let r = &mut n;
    {
        let r2 = &mut *r;
        *r2 += 4;
    }
    *r *= 3;
    println!("{}", n);
}

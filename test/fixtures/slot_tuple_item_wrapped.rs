// Whole items of a `Vec<(usize, &mut i32)>` collected from `iter_mut()`, put in a `vec!`, an array, a
// tuple or a struct's `&'a mut (usize, &'b mut i32)` field, written through and printed.
fn main() {
    let mut w = vec![1, 2, 3];
    let mut rs: Vec<(usize, &mut i32)> = w.iter_mut().enumerate().collect();
    {
        let mut v = vec![&mut rs[1]];
        *v[0].1 += 10;
        println!("{:?}", v);
    }
    {
        let mut v = vec![&mut rs[2]];
        for t in v.iter_mut() {
            *t.1 *= 3;
            t.0 += 100;
        }
        *v[0].1 += 1;
        println!("{} {:?}", v.len(), v);
    }
    {
        let t = (&mut rs[1], 2);
        *t.0 .1 += 1000;
        t.0 .0 = 9;
        println!("{:?} {}", t.0, t.1);
    }
    {
        let a = [&mut rs[0]];
        *a[0].1 -= 1;
        println!("{:?}", a);
    }
    {
        let v = vec![&mut rs[0]];
        for t in v {
            *t.1 += 50;
        }
    }
    println!("{:?}", rs);
    println!("{:?}", w);
    in_structs();
}

#[derive(Debug)]
struct H<'a, 'b> {
    t: &'a mut (usize, &'b mut i32),
}
struct P<'a, 'b>(&'a mut (usize, &'b mut i32), u8);

fn in_structs() {
    let mut w = vec![1, 2, 3];
    let mut rs: Vec<(usize, &mut i32)> = w.iter_mut().enumerate().collect();
    let h = H { t: &mut rs[1] };
    *h.t.1 += 5;
    h.t.0 = 4;
    println!("{:?}", h);
    println!("{:?}", rs);
    let p = P(&mut rs[2], 1);
    *p.0 .1 -= 30;
    println!("{:?} {}", p.0, p.1);
    println!("{:?}", w);
}

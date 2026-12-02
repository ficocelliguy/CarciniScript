// Option::xor, take_if (its closure writing through &mut), and get_or_insert_with on a temporary.
fn main() {
    let a: Option<i32> = Some(1);
    let b: Option<i32> = None;
    println!("{:?} {:?} {:?}", a.xor(b), a.xor(Some(2)), b.xor(None));
    let mut c = Some(4);
    let t = c.take_if(|x| *x % 2 == 0);
    println!("{:?} {:?}", t, c);
    let mut e = Some(3);
    println!("{:?} {:?}", e.take_if(|x| *x > 5), e);
    let n = *Some(2).get_or_insert_with(|| 9);
    let m = *None.get_or_insert_with(|| 9);
    println!("{} {}", n, m);
    // A closure writing through its `&mut`: the write reaches the option, taken or not.
    let mut f = Some(5);
    let t = f.take_if(|x| {
        *x += 1;
        *x > 10
    });
    println!("{:?} {:?}", t, f);
    let t = f.take_if(|x| {
        *x *= 2;
        *x > 10
    });
    println!("{:?} {:?}", t, f);
    let mut h = H { o: Some(String::from("ab")), v: vec![Some(true), None] };
    let t = h.o.take_if(|s| {
        s.push('c');
        s.len() > 5
    });
    println!("{:?} {:?}", t, h.o);
    let t = h.v[0].take_if(|b| {
        *b = !*b;
        true
    });
    println!("{:?} {:?}", t, h.v);
    println!("{:?}", h.v[1].take_if(|b| { *b = true; true }));
    bump(&mut f);
    println!("{:?}", f);
}

struct H {
    o: Option<String>,
    v: Vec<Option<bool>>,
}

fn bump(o: &mut Option<i32>) {
    let t = o.take_if(|x| {
        *x -= 100;
        false
    });
    println!("{:?}", t);
}

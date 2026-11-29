// A whole item of a `Vec<(usize, &mut T)>` collected from `iter_mut()` over numbers or strings,
// passed as `&mut` to your function or method: writes through both fields reach the item and the
// place it points at.
struct Counter {
    calls: u32,
}

impl Counter {
    fn bump(&mut self, t: &mut (usize, &mut i32)) {
        self.calls += 1;
        *t.1 += 100;
    }
    fn tag(t: &mut (usize, &mut String)) {
        t.1.push('#');
        t.0 += 10;
    }
}

fn bump(t: &mut (usize, &mut i32)) {
    *t.1 += 10;
    t.0 += 1;
}

fn twice(t: &mut (usize, &mut i32)) {
    bump(t);
    bump(t);
}

fn rename(t: &mut (usize, &mut String), s: &str) {
    t.1.clear();
    t.1.push_str(s);
}

fn main() {
    let mut xs = vec![1, 2, 3];
    {
        let mut rs: Vec<(usize, &mut i32)> = xs.iter_mut().enumerate().collect();
        bump(&mut rs[1]);
        bump(&mut rs[2]);
        twice(&mut rs[0]);
        let mut c = Counter { calls: 0 };
        c.bump(&mut rs[2]);
        println!("{} {} {} {}", rs[0].0, rs[1].0, rs[2].0, c.calls);
        *rs[1].1 += 1;
    }
    println!("{:?}", xs);

    let mut names = vec![String::from("a"), String::from("b")];
    {
        let mut ns: Vec<(usize, &mut String)> = names.iter_mut().enumerate().collect();
        rename(&mut ns[0], "zed");
        Counter::tag(&mut ns[1]);
        println!("{} {}", ns[1].0, ns[0].1);
    }
    println!("{:?}", names);
}

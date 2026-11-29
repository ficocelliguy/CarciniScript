// A whole item of a `Vec<(usize, &mut T)>` collected from `iter_mut()` over numbers or strings,
// wrapped in `Some` for an `Option<&mut (usize, &mut T)>` parameter: writes through both fields
// reach the item and the place it points at.
struct Counter {
    calls: u32,
}

impl Counter {
    fn bump(&mut self, o: Option<&mut (usize, &mut i32)>) {
        self.calls += 1;
        if let Some(t) = o {
            *t.1 += 100;
        }
    }
}

fn bump(o: Option<&mut (usize, &mut i32)>) {
    if let Some(t) = o {
        *t.1 += 10;
        t.0 += 1;
    }
}

fn tag(o: Option<&mut (usize, &mut String)>) -> bool {
    match o {
        Some(t) => {
            t.1.push('#');
            t.0 += 10;
            true
        }
        None => false,
    }
}

fn main() {
    let mut xs = vec![1, 2, 3];
    {
        let mut rs: Vec<(usize, &mut i32)> = xs.iter_mut().enumerate().collect();
        bump(Some(&mut rs[1]));
        bump(None);
        let mut c = Counter { calls: 0 };
        c.bump(Some(&mut rs[2]));
        c.bump(None);
        println!("{} {} {}", rs[1].0, rs[2].0, c.calls);
    }
    println!("{:?}", xs);

    let mut names = vec![String::from("a"), String::from("b")];
    {
        let mut ns: Vec<(usize, &mut String)> = names.iter_mut().enumerate().collect();
        println!("{} {}", tag(Some(&mut ns[1])), tag(None));
        println!("{}", ns[1].0);
    }
    println!("{:?}", names);
}

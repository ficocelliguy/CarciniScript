// `try_into()` from a slice to an array checks the length where it's pushed into a struct
// field's `Vec<[u8; 4]>`, where a `.map(|c| c.try_into())` closure's items are collected into
// a written collection of arrays, and where a const-generic function returns `[u8; N]`.
use std::convert::TryInto;

struct Out {
    words: Vec<[u8; 4]>,
    bad: usize,
}

impl Out {
    fn take(&mut self, s: &[u8]) {
        match s.try_into() {
            Ok(a) => self.words.push(a),
            Err(_) => self.bad += 1,
        }
    }
}

fn words(v: &[u8]) -> Vec<Result<[u8; 4], std::array::TryFromSliceError>> {
    v.chunks(4).map(|c| c.try_into()).collect()
}

fn take_n<const N: usize>(v: &[u8]) -> Result<[u8; N], String> {
    v.try_into().map_err(|_| format!("need {} bytes, got {}", N, v.len()))
}

fn main() {
    let v: Vec<u8> = (1..=10).collect();
    let mut o = Out { words: Vec::new(), bad: 0 };
    o.take(&v[..4]);
    o.take(&v[..3]);
    o.take(&v[4..8]);
    println!("{:?} {}", o.words, o.bad);

    let mut out = Out { words: Vec::new(), bad: 0 };
    if let Ok(a) = v[2..5].try_into() {
        out.words.push(a);
    }
    println!("{}", out.words.len());

    let oks: Vec<bool> = words(&v).iter().map(|r| r.is_ok()).collect();
    println!("{:?}", oks);
    let rs: Vec<Result<[u8; 4], _>> = v.chunks(3).map(|c| c.try_into()).collect();
    println!("{}", rs.iter().filter(|r| r.is_ok()).count());
    let all = v.chunks(5).map(|c| c.try_into()).collect::<Result<Vec<[u8; 5]>, _>>();
    println!("{:?}", all);
    let some = v.chunks(4).map(|c| c.try_into()).collect::<Result<Vec<[u8; 4]>, _>>();
    println!("{}", some.is_err());

    println!("{:?}", take_n::<4>(&v[..4]));
    println!("{:?}", take_n::<4>(&v[..2]));
    println!("{:?}", take_n::<2>(&v[..2]));
}

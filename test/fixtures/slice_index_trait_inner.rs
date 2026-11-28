// `R: SliceIndex<[Self::Inner], Output = [Self::Inner]>` in a trait's method (ascii's
// `AsAsciiStr::slice_ascii`): `self.get(range)` / `self.get_mut(range)` on a slice with such an
// `R`, default methods passing `..` / `i..=i`, and the trait for `[Ch]` beside `[u8]`, whose
// default methods reach each impl's own `slice_a`.
use std::slice::SliceIndex;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ch(u8);

#[derive(Debug, PartialEq)]
pub struct AStr {
    slice: Vec<Ch>,
}

impl AStr {
    pub fn first(&self) -> Option<Ch> {
        self.slice.first().copied()
    }
    pub fn len(&self) -> usize {
        self.slice.len()
    }
}

#[derive(Debug, PartialEq)]
pub struct Bad(usize);

pub trait AsAStr {
    type Inner;
    fn slice_a<R>(&self, range: R) -> Result<AStr, Bad>
    where
        R: SliceIndex<[Self::Inner], Output = [Self::Inner]>;
    fn as_a(&self) -> Result<AStr, Bad> {
        self.slice_a(..)
    }
    fn get_a(&self, index: usize) -> Option<Ch> {
        self.slice_a(index..=index).ok().and_then(|s| s.first())
    }
}

impl<'a, T> AsAStr for &'a T
where
    T: AsAStr + ?Sized,
{
    type Inner = <T as AsAStr>::Inner;
    fn slice_a<R>(&self, range: R) -> Result<AStr, Bad>
    where
        R: SliceIndex<[Self::Inner], Output = [Self::Inner]>,
    {
        <T as AsAStr>::slice_a(*self, range)
    }
}

impl AsAStr for [Ch] {
    type Inner = Ch;
    fn slice_a<R>(&self, range: R) -> Result<AStr, Bad>
    where
        R: SliceIndex<[Ch], Output = [Ch]>,
    {
        match self.get(range) {
            Some(s) => Ok(AStr { slice: s.to_vec() }),
            None => Err(Bad(self.len())),
        }
    }
}

impl AsAStr for [u8] {
    type Inner = u8;
    fn slice_a<R>(&self, range: R) -> Result<AStr, Bad>
    where
        R: SliceIndex<[u8], Output = [u8]>,
    {
        let len = self.len();
        let s = self.get(range).ok_or(Bad(len))?;
        match s.iter().position(|&b| b > 127) {
            Some(i) => Err(Bad(i)),
            None => Ok(AStr { slice: s.iter().map(|&b| Ch(b)).collect() }),
        }
    }
}

impl AsAStr for str {
    type Inner = u8;
    fn slice_a<R>(&self, range: R) -> Result<AStr, Bad>
    where
        R: SliceIndex<[u8], Output = [u8]>,
    {
        self.as_bytes().slice_a(range)
    }
}

pub trait Upper {
    type Inner;
    fn upper<R>(&mut self, range: R) -> Result<usize, Bad>
    where
        R: SliceIndex<[Self::Inner], Output = [Self::Inner]>;
}

impl Upper for [u8] {
    type Inner = u8;
    fn upper<R>(&mut self, range: R) -> Result<usize, Bad>
    where
        R: SliceIndex<[u8], Output = [u8]>,
    {
        let len = self.len();
        match self.get_mut(range) {
            Some(s) => {
                for b in s.iter_mut() {
                    *b = b.to_ascii_uppercase();
                }
                Ok(s.len())
            }
            None => Err(Bad(len)),
        }
    }
}

fn main() {
    let mut v = b"hello".to_vec();
    println!("{:?}", v.upper(1..3));
    println!("{:?}", v.upper(4..9));
    println!("{:?}", v[..].upper(..=0));
    println!("{:?}", String::from_utf8(v.clone()));
    println!("{:?}", "hello".slice_a(1..3));
    println!("{:?}", "hello".as_a().map(|s| s.len()));
    println!("{:?}", "hello".get_a(4));
    println!("{:?}", "hello".get_a(9));
    let b: &[u8] = &[104, 200, 105];
    println!("{:?}", b.as_a());
    println!("{:?}", b.slice_a(2..));
    let cs = [Ch(65), Ch(66)];
    println!("{:?}", cs[..].get_a(1));
    let r = &"xyz";
    println!("{:?}", r.get_a(0));
    println!("{:?}", (&cs[..]).slice_a(..1));
}

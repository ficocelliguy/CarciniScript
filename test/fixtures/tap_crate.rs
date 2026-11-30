// The bundled `tap`: `.tap` / `.tap_mut` mid-expression (on Vecs, Strings, structs and numbers),
// `.pipe` / `.pipe_ref` / `.pipe_ref_mut`, `.conv::<T>()`, `tap_some` / `tap_none` / `tap_ok` /
// `tap_err` and their `_mut` forms, and a `_dbg` form (nothing in a release build).
use tap::prelude::*;

#[derive(Debug, Clone)]
struct P { x: i32 }
fn double(x: i32) -> i32 { x * 2 }
fn main() {
    let v = vec![3, 1, 2].tap_mut(|v| v.sort()).tap(|v| println!("sorted {:?}", v));
    let n = 5.pipe(double).pipe(|x| x + 1);
    let s = String::from("hi").tap_mut(|s| s.push('!'));
    let p = P { x: 1 }.tap_mut(|p| p.x += 10);
    let len = v.pipe_ref(|v| v.len());
    let mut w = vec![1];
    w.pipe_ref_mut(|w| w.push(2));
    let big: u64 = 7u8.conv::<u64>();
    let f = 3i32.conv::<f64>();
    let t: Result<u8, _> = u8::try_from(300i32);
    let t2 = u8::try_from(30i32);
    let o = Some(4).tap_some(|x| println!("some {}", x)).tap_none(|| println!("none"));
    let o2: Option<i32> = None.tap_none(|| println!("was none"));
    let o3 = Some(1).tap_some_mut(|x| *x += 1);
    let r: Result<i32, String> = Err("bad".into());
    let r = r.tap_err(|e| println!("err {}", e)).tap_ok(|v| println!("ok {}", v));
    let r2: Result<i32, String> = Ok(2);
    let r2 = r2.tap_ok_mut(|v| *v *= 5);
    let d = 9.tap_dbg(|x| println!("dbg {}", x));
    println!("{:?} {} {} {:?} {} {:?} {} {} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {}", v, n, s, p, len, w, big, f, t.is_err(), t2, o, o2, o3, r, r2, d);
}

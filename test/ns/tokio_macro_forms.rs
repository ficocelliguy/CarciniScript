// tokio's macro forms beyond the plain ones: `join!` / `try_join!` with `biased;` and with no
// futures, `pin!` of several futures by name and `pin! { let x = fut; }`.
use std::future::Future;
use tokio::time::{sleep, Duration};

async fn slow(ms: u64, v: u32) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    v
}

async fn ok(v: u32) -> Result<u32, String> {
    Ok(v)
}

async fn run_pinned<F: Future<Output = u32>>(f: F) -> u32 {
    f.await
}

pub async fn main(ns: NS) {
    let (a, b) = tokio::join!(biased; slow(5, 1), slow(1, 2));
    ns.tprint(&format!("biased join {a} {b}"));
    let () = tokio::join!();
    let r: Result<(u32, u32), String> = tokio::try_join!(biased; ok(3), ok(4));
    ns.tprint(&format!("biased try_join {r:?}"));
    let e: Result<(), ()> = tokio::try_join!();
    ns.tprint(&format!("empty try_join {e:?}"));
    let one = slow(1, 10);
    let two = slow(2, 20);
    tokio::pin!(one, two);
    ns.tprint(&format!("pinned {} {}", (&mut one).await, (&mut two).await));
    tokio::pin! {
        let three = slow(1, 30);
        let four = slow(1, 40);
    }
    ns.tprint(&format!("pin let {} {}", (&mut three).await, run_pinned(four).await));
}

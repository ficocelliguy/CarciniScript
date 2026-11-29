// An arena of server records linked into a list sorted by money through `Option<NonNull<Rec>>`,
// with a window of the arena read through `slice::from_raw_parts`.
use std::ptr::NonNull;
use std::slice;

struct Rec {
    host: String,
    money: f64,
    next: Option<NonNull<Rec>>,
}

fn collect(ns: &NS, host: &str, parent: Option<&str>, out: &mut Vec<String>) {
    out.push(host.to_string());
    for next in ns.scan(host) {
        if Some(next.as_str()) != parent {
            collect(ns, &next, Some(host), out);
        }
    }
}

pub async fn main(ns: NS) {
    let mut hosts = Vec::new();
    collect(&ns, "home", None, &mut hosts);
    let mut arena: Vec<Rec> = Vec::with_capacity(hosts.len());
    for h in &hosts {
        arena.push(Rec { host: h.clone(), money: ns.get_server_max_money(h), next: None });
    }

    // Insert each record into the list, richest first.
    let mut head: Option<NonNull<Rec>> = None;
    let base = arena.as_mut_ptr();
    for i in 0..arena.len() {
        let rec = unsafe { NonNull::new_unchecked(base.add(i)) };
        let money = unsafe { rec.as_ref().money };
        let mut link: *mut Option<NonNull<Rec>> = &mut head;
        unsafe {
            while let Some(n) = *link {
                if (*n.as_ptr()).money < money {
                    break;
                }
                link = &mut (*n.as_ptr()).next;
            }
            (*rec.as_ptr()).next = *link;
            *link = Some(rec);
        }
    }

    let mut cur = head;
    let mut rank = 1;
    while let Some(n) = cur {
        let r = unsafe { n.as_ref() };
        if r.money > 0.0 {
            ns.tprint(format!("{:>2}. {:<18}{:>16.0}", rank, r.host, r.money));
            rank += 1;
        }
        cur = r.next;
    }

    let window = unsafe { slice::from_raw_parts(arena.as_ptr().add(1), 3.min(arena.len() - 1)) };
    let names: Vec<&str> = window.iter().map(|r| r.host.as_str()).collect();
    ns.tprint(format!("scanned after home: {}", names.join(", ")));
}

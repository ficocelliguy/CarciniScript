// The bundled num's `BigUint` / `BigInt` (num-bigint): the "Square Root" coding contract and the
// rest of the API a script reaches for.
use num::bigint::{BigInt, BigUint, Sign, ToBigInt, ToBigUint};
use num::traits::{One, Signed, ToPrimitive, Zero};
use num::{Integer, Num};
use std::collections::{BTreeSet, HashMap};

/// Bitburner's "Square Root" contract: the integer square root, rounded to nearest.
fn contract_sqrt(n: &BigUint) -> BigUint {
    let r = n.sqrt();
    // Round: r or r + 1, whichever square is closer.
    let lo = n - &r * &r;
    let next = &r + 1u32;
    let hi = &next * &next - n;
    if hi < lo { next } else { r }
}

/// The same by binary search, as a script might write it.
fn bisect_sqrt(n: &BigUint) -> BigUint {
    let mut lo = BigUint::zero();
    let mut hi = n.clone();
    while lo < hi {
        let mid: BigUint = (&lo + &hi + 1u32) / 2u32;
        if &mid * &mid <= *n {
            lo = mid;
        } else {
            hi = mid - 1u32;
        }
    }
    lo
}

fn main() {
    let n: BigUint = "123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890"
        .parse()
        .unwrap();
    println!("{}", n);
    println!("{}", n.sqrt());
    println!("{}", contract_sqrt(&n));
    println!("{}", bisect_sqrt(&n) == n.sqrt());
    println!("{} {}", n.bits(), n.to_string().len());

    // Arithmetic, owned and borrowed, with primitives.
    let a = BigUint::from(10u32).pow(30);
    let b: BigUint = "987654321987654321".parse().unwrap();
    println!("{}", &a + &b);
    println!("{}", &a - &b);
    println!("{}", &a * &b);
    println!("{} {}", &a / &b, &a % &b);
    println!("{}", a.clone() * 3u64 + 7u8);
    let mut c = b.clone();
    c += 1u32;
    c *= &b;
    c -= 5u64;
    c /= 7u32;
    c %= BigUint::from(1_000_000_007u64);
    println!("{}", c);
    println!("{} {}", &b << 70usize, &a >> 40u32);
    println!("{}", (&b & BigUint::from(0xffffu32)) | (BigUint::one() << 100u32));
    println!("{}", &b ^ &b);

    // Formatting.
    println!("[{:>25}] [{:<8}] [{:08}]", b, BigUint::from(42u8), BigUint::from(42u8));
    println!("{:x} {:#X} {:b} {:#o}", BigUint::from(255u32), BigUint::from(255u32), BigUint::from(5u32), BigUint::from(8u32));
    println!("{:?} {}", BigUint::from(7u32), b.to_str_radix(36));
    println!("{}", format!("{:+}", BigUint::from(3u32)));

    // Parsing.
    println!("{:?}", BigUint::from_str_radix("ff_ff", 16));
    println!("{:?}", "".parse::<BigUint>());
    println!("{:?}", "12x".parse::<BigUint>());
    println!("{:?}", "-5".parse::<BigUint>().is_err());
    match "abc".parse::<BigUint>() {
        Err(e) => println!("{}", e),
        Ok(_) => {}
    }
    println!("{:?}", "+77".parse::<BigUint>());

    // Traits and methods.
    println!("{} {} {}", BigUint::zero().is_zero(), BigUint::one().is_one(), BigUint::default());
    println!("{} {}", b.is_even(), b.is_odd());
    println!("{} {}", BigUint::from(12u32).gcd(&BigUint::from(18u32)), BigUint::from(4u32).lcm(&BigUint::from(6u32)));
    println!("{:?}", BigUint::from(17u32).div_rem(&BigUint::from(5u32)));
    println!("{}", BigUint::from(4u32).modpow(&BigUint::from(13u32), &BigUint::from(497u32)));
    println!("{} {}", a.cbrt(), a.nth_root(5));
    println!("{:?} {:?} {:?}", BigUint::from(987654321u64).to_u64(), a.to_u64(), BigUint::from(300u32).to_u8());
    println!("{:?} {:?}", BigUint::from(1000u32).to_f64(), a.to_u32());
    println!("{:?} {} {}", BigUint::from(40u32).trailing_zeros(), BigUint::from(7u32).count_ones(), b.bit(0));
    let mut s = BigUint::zero();
    s.set_bit(65, true);
    println!("{}", s);
    println!("{:?} {:?}", 5u32.to_biguint(), (-5i32).to_biguint());
    let v: Vec<BigUint> = (1u32..=25).map(BigUint::from).collect();
    let fact: BigUint = v.iter().product();
    let total: BigUint = v.iter().sum();
    println!("{} {}", fact, total);
    let owned: BigUint = v.clone().into_iter().sum();
    println!("{}", owned);
    let mut set = BTreeSet::new();
    set.insert(b.clone());
    set.insert(a.clone());
    set.insert(BigUint::from(3u32));
    println!("{:?}", set.iter().map(|x| x.to_string().len()).collect::<Vec<_>>());
    let mut seen: HashMap<BigUint, u32> = HashMap::new();
    *seen.entry(BigUint::from(10u32).pow(20)).or_insert(0) += 1;
    *seen.entry("100000000000000000000".parse().unwrap()).or_insert(0) += 1;
    println!("{:?}", seen.values().collect::<Vec<_>>());
    println!("{:?}", a.clone().max(b.clone()) == a);

    // Fibonacci past u128.
    let (mut x, mut y) = (BigUint::zero(), BigUint::one());
    for _ in 0..200 {
        let t = &x + &y;
        x = y;
        y = t;
    }
    println!("{}", x);

    // BigInt.
    let m = BigInt::from(-5) * BigInt::from(7);
    println!("{} {:?} {} {}", m, m.sign(), m.abs(), -&m);
    println!("{} {}", BigInt::from(-7) / BigInt::from(2), BigInt::from(-7) % BigInt::from(2));
    println!("{} {}", BigInt::from(-7).div_floor(&BigInt::from(2)), BigInt::from(-7).mod_floor(&BigInt::from(2)));
    println!("{}", BigInt::from(-3).modpow(&BigInt::from(3), &BigInt::from(5)));
    println!("{}", BigInt::from(-27).cbrt());
    println!("{:?}", "-123456789012345678901234567890".parse::<BigInt>());
    println!("[{:>8}] [{:08}] [{:+}]", BigInt::from(-42), BigInt::from(-42), BigInt::from(42));
    println!("{:?} {:?}", m.to_biguint(), BigInt::from(9).to_biguint());
    println!("{} {}", m.is_negative(), m.signum());
    let big = BigInt::from_biguint(Sign::Minus, a.clone());
    println!("{} {:?}", big, big.clone().into_parts().0);
    println!("{}", BigInt::from(b.clone()) - BigInt::from(a.clone()));
    println!("{:?} {:?}", 7i64.to_bigint(), b.to_bigint().map(|x| x.bits()));
    println!("{}", BigInt::from(-1) < BigInt::from(0));
    println!("{:?}", m.to_i32());
    let mut z = BigInt::zero();
    z -= 5i32;
    z *= -3i64;
    println!("{}", z);
    println!("{}", BigInt::from(-12).gcd(&BigInt::from(18)));
}

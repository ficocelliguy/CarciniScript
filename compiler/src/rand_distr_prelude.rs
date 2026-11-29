// (rand_distr prelude)
// The bundled `rand::distributions` and `rand_distr`: `Distribution` (for your own impls, and
// `impl Distribution<T> for Standard`), `Uniform`, `WeightedIndex`, `Bernoulli`, `Alphanumeric`,
// `Normal`, `LogNormal`, `Exp`, `Poisson`, `Binomial`, `Gamma`, `Beta`, `ChiSquared`,
// `StudentT`, `Triangular`, `Pareto`, `Cauchy`, `Weibull`, `Geometric`. `Standard`,
// `StandardNormal`, `Exp1`, `Open01` and `OpenClosed01` sample through the runtime (their
// output type is the caller's), as do `rng.sample(d)` and `rng.sample_iter(d)`.

/// `rand::distributions::Distribution<T>`.
pub trait RandDistribution<T> {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> T;
}

/// `rand::distributions::Standard` (`rand::distr::StandardUniform`).
#[derive(Clone, Copy, Debug)]
pub struct RandStandard;
/// `rand_distr::StandardNormal`.
#[derive(Clone, Copy, Debug)]
pub struct RandStandardNormal;
/// `rand_distr::Exp1`.
#[derive(Clone, Copy, Debug)]
pub struct RandExp1;
/// `rand::distributions::Open01`.
#[derive(Clone, Copy, Debug)]
pub struct RandOpen01;
/// `rand::distributions::OpenClosed01`.
#[derive(Clone, Copy, Debug)]
pub struct RandOpenClosed01;

/// The float types the distributions are generic over.
pub trait RandFloat: Copy + PartialOrd + std::fmt::Debug {
    fn __f(self) -> f64;
    fn __of(x: f64) -> Self;
}

impl RandFloat for f64 {
    fn __f(self) -> f64 {
        self
    }
    fn __of(x: f64) -> f64 {
        x
    }
}

impl RandFloat for f32 {
    fn __f(self) -> f64 {
        self as f64
    }
    fn __of(x: f64) -> f32 {
        x as f32
    }
}

/// An `OpenClosed01` draw at `F`'s precision: (0, 1].
fn __rand_open_closed_f<F: RandFloat, R: Rng + ?Sized>(rng: &mut R) -> f64 {
    if F::__of(0.1).__f() == 0.1 {
        rng.sample::<f64, _>(RandOpenClosed01)
    } else {
        rng.sample::<f32, _>(RandOpenClosed01) as f64
    }
}

fn __rand_std_normal<R: Rng + ?Sized>(rng: &mut R) -> f64 {
    // rand_distr's ziggurat, in the runtime.
    rng.sample::<f64, _>(RandStandardNormal)
}

/// `mean + std_dev * z` with each step rounded to `F`, as rand_distr's `from_zscore`.
fn __rand_zscore<F: RandFloat, R: Rng + ?Sized>(mean: F, std_dev: F, rng: &mut R) -> F {
    let z = F::__of(__rand_std_normal(rng));
    F::__of(mean.__f() + F::__of(std_dev.__f() * z.__f()).__f())
}

/// An `Open01` draw at `F`'s precision (rand 0.8: 52 bits for `f64`, 23 for `f32`).
fn __rand_open01_f<F: RandFloat, R: Rng + ?Sized>(rng: &mut R) -> f64 {
    if F::__of(0.1).__f() == 0.1 {
        rng.sample::<f64, _>(RandOpen01)
    } else {
        rng.sample::<f32, _>(RandOpen01) as f64
    }
}

/// A `StandardNormal` draw at `F` (rand_distr's `f32` one is the `f64` one rounded).
fn __rand_normal_f<F: RandFloat, R: Rng + ?Sized>(rng: &mut R) -> f64 {
    __rand_rf::<F>(__rand_std_normal(rng))
}

/// rand_distr's `GammaLargeShape` (Marsaglia and Tsang, with the squeeze), at `F`.
fn __rand_gamma_large<F: RandFloat, R: Rng + ?Sized>(shape: f64, scale: f64, rng: &mut R) -> f64 {
    let d = __rand_rf::<F>(shape - __rand_rf::<F>(1.0 / 3.0));
    let c = __rand_rf::<F>(1.0 / __rand_rf::<F>(__rand_rf::<F>(9.0 * d).sqrt()));
    let k = __rand_rf::<F>(0.0331);
    loop {
        let x = __rand_normal_f::<F, R>(rng);
        let v_cbrt = __rand_rf::<F>(1.0 + __rand_rf::<F>(c * x));
        if v_cbrt <= 0.0 {
            continue;
        }
        let v = __rand_rf::<F>(__rand_rf::<F>(v_cbrt * v_cbrt) * v_cbrt);
        let u = __rand_open01_f::<F, R>(rng);
        let x_sqr = __rand_rf::<F>(x * x);
        if u < __rand_rf::<F>(1.0 - __rand_rf::<F>(__rand_rf::<F>(k * x_sqr) * x_sqr)) {
            return __rand_rf::<F>(__rand_rf::<F>(d * v) * scale);
        }
        let rhs = __rand_rf::<F>(
            __rand_rf::<F>(0.5 * x_sqr)
                + __rand_rf::<F>(d * __rand_rf::<F>(__rand_rf::<F>(1.0 - v) + __rand_rf::<F>(v.ln()))),
        );
        if __rand_rf::<F>(u.ln()) < rhs {
            return __rand_rf::<F>(__rand_rf::<F>(d * v) * scale);
        }
    }
}

/// rand_distr's `Gamma`: `Exp(1 / scale)` for a shape of 1, the large-shape sampler boosted by
/// `u^(1/shape)` below 1. `shape` and `scale` are `F` values.
fn __rand_gamma<F: RandFloat, R: Rng + ?Sized>(shape: f64, scale: f64, rng: &mut R) -> f64 {
    if shape == 1.0 {
        // (`Exp::new(1 / scale)`, whose sample is `Exp1 * (1 / lambda)`.)
        let e = __rand_rf::<F>(rng.sample::<f64, _>(RandExp1));
        return __rand_rf::<F>(e * __rand_rf::<F>(1.0 / __rand_rf::<F>(1.0 / scale)));
    }
    if shape < 1.0 {
        let inv_shape = __rand_rf::<F>(1.0 / shape);
        let u = __rand_open01_f::<F, R>(rng);
        let g = __rand_gamma_large::<F, R>(__rand_rf::<F>(shape + 1.0), scale, rng);
        return __rand_rf::<F>(g * __rand_rf::<F>(u.powf(inv_shape)));
    }
    __rand_gamma_large::<F, R>(shape, scale, rng)
}

/// rand_distr's `ChiSquared`: a squared normal for k = 1, else `Gamma(k / 2, 2)`.
fn __rand_chi_squared<F: RandFloat, R: Rng + ?Sized>(k: f64, rng: &mut R) -> f64 {
    if k == 1.0 {
        let n = __rand_normal_f::<F, R>(rng);
        return __rand_rf::<F>(n * n);
    }
    __rand_gamma::<F, R>(__rand_rf::<F>(0.5 * k), 2.0, rng)
}

/// rand_distr's `Beta` (Cheng's BB and BC), at `F`.
fn __rand_beta<F: RandFloat, R: Rng + ?Sized>(a0: f64, b0: f64, rng: &mut R) -> f64 {
    let (mut a, mut b, mut switched) = if a0 < b0 { (a0, b0, false) } else { (b0, a0, true) };
    let ln4 = __rand_rf::<F>(__rand_rf::<F>(4.0).ln());
    let mut w;
    if a > 1.0 {
        // BB
        let alpha = __rand_rf::<F>(a + b);
        let beta = __rand_rf::<F>(__rand_rf::<F>(__rand_rf::<F>(alpha - 2.0) / __rand_rf::<F>(__rand_rf::<F>(__rand_rf::<F>(2.0 * a) * b) - alpha)).sqrt());
        let gamma = __rand_rf::<F>(a + __rand_rf::<F>(1.0 / beta));
        let ln5 = __rand_rf::<F>(__rand_rf::<F>(5.0).ln());
        loop {
            let u1 = __rand_open01_f::<F, R>(rng);
            let u2 = __rand_open01_f::<F, R>(rng);
            let v = __rand_rf::<F>(beta * __rand_rf::<F>(__rand_rf::<F>(u1 / __rand_rf::<F>(1.0 - u1)).ln()));
            w = __rand_rf::<F>(a * __rand_rf::<F>(v.exp()));
            let z = __rand_rf::<F>(__rand_rf::<F>(u1 * u1) * u2);
            let r = __rand_rf::<F>(__rand_rf::<F>(gamma * v) - ln4);
            let s = __rand_rf::<F>(__rand_rf::<F>(a + r) - w);
            if __rand_rf::<F>(__rand_rf::<F>(s + 1.0) + ln5) >= __rand_rf::<F>(5.0 * z) {
                break;
            }
            let t = __rand_rf::<F>(z.ln());
            if s >= t {
                break;
            }
            if !(__rand_rf::<F>(r + __rand_rf::<F>(alpha * __rand_rf::<F>(__rand_rf::<F>(alpha / __rand_rf::<F>(b + w)).ln()))) < t) {
                break;
            }
        }
    } else {
        // BC: `a` is the larger one here.
        let t = a;
        a = b;
        b = t;
        switched = !switched;
        let alpha = __rand_rf::<F>(a + b);
        let beta = __rand_rf::<F>(1.0 / b);
        let delta = __rand_rf::<F>(__rand_rf::<F>(1.0 + a) - b);
        let kappa1 = __rand_rf::<F>(
            __rand_rf::<F>(delta * __rand_rf::<F>(__rand_rf::<F>(1.0 / 18.0 / 4.0) + __rand_rf::<F>(__rand_rf::<F>(3.0 / 18.0 / 4.0) * b)))
                / __rand_rf::<F>(__rand_rf::<F>(a * beta) - __rand_rf::<F>(14.0 / 18.0)),
        );
        let kappa2 = __rand_rf::<F>(0.25 + __rand_rf::<F>(__rand_rf::<F>(0.5 + __rand_rf::<F>(0.25 / delta)) * b));
        loop {
            let z;
            let u1 = __rand_open01_f::<F, R>(rng);
            let u2 = __rand_open01_f::<F, R>(rng);
            if u1 < 0.5 {
                let y = __rand_rf::<F>(u1 * u2);
                z = __rand_rf::<F>(u1 * y);
                if __rand_rf::<F>(__rand_rf::<F>(__rand_rf::<F>(0.25 * u2) + z) - y) >= kappa1 {
                    continue;
                }
            } else {
                z = __rand_rf::<F>(__rand_rf::<F>(u1 * u1) * u2);
                if z <= 0.25 {
                    let v = __rand_rf::<F>(beta * __rand_rf::<F>(__rand_rf::<F>(u1 / __rand_rf::<F>(1.0 - u1)).ln()));
                    w = __rand_rf::<F>(a * __rand_rf::<F>(v.exp()));
                    break;
                }
                if z >= kappa2 {
                    continue;
                }
            }
            let v = __rand_rf::<F>(beta * __rand_rf::<F>(__rand_rf::<F>(u1 / __rand_rf::<F>(1.0 - u1)).ln()));
            w = __rand_rf::<F>(a * __rand_rf::<F>(v.exp()));
            if !(__rand_rf::<F>(__rand_rf::<F>(alpha * __rand_rf::<F>(__rand_rf::<F>(__rand_rf::<F>(alpha / __rand_rf::<F>(b + w)).ln()) + v)) - ln4) < __rand_rf::<F>(z.ln())) {
                break;
            }
        }
    }
    if !switched {
        if w == f64::INFINITY {
            return 1.0;
        }
        __rand_rf::<F>(w / __rand_rf::<F>(b + w))
    } else {
        __rand_rf::<F>(b / __rand_rf::<F>(b + w))
    }
}

/// `x` rounded to `F` (each step of an `F` computation rounds, as in rand_distr).
fn __rand_rf<F: RandFloat>(x: f64) -> f64 {
    F::__of(x).__f()
}

/// A `gen::<F>()` draw: 24 bits for `f32`, 53 for `f64`.
fn __rand_gen_f<F: RandFloat, R: Rng + ?Sized>(rng: &mut R) -> f64 {
    if F::__of(0.1).__f() == 0.1 {
        rng.r#gen::<f64>()
    } else {
        rng.r#gen::<f32>() as f64
    }
}

/// rand_distr's `log_gamma` (Lanczos, 6 terms), at `F`'s precision.
fn __rand_log_gamma<F: RandFloat>(x: f64) -> f64 {
    let coefficients = [
        76.18009172947146,
        -86.50532032941677,
        24.01409824083091,
        -1.231739572450155,
        0.1208650973866179e-2,
        -0.5395239384953e-5,
    ];
    let tmp = __rand_rf::<F>(x + __rand_rf::<F>(5.5));
    let log = __rand_rf::<F>(
        __rand_rf::<F>(__rand_rf::<F>(x + 0.5) * __rand_rf::<F>(tmp.ln())) - tmp,
    );
    let mut a = __rand_rf::<F>(1.000000000190015);
    let mut denom = x;
    for coeff in coefficients {
        denom = __rand_rf::<F>(denom + 1.0);
        a = __rand_rf::<F>(a + __rand_rf::<F>(__rand_rf::<F>(coeff) / denom));
    }
    let s = __rand_rf::<F>(__rand_rf::<F>(__rand_rf::<F>(2.5066282746310005) * a) / x);
    __rand_rf::<F>(log + __rand_rf::<F>(s.ln()))
}

/// rand_distr's Poisson (Numerical Recipes): Knuth's method under λ = 12, rejection against a
/// Cauchy above, every step at `F`'s precision.
fn __rand_poisson<F: RandFloat, R: Rng + ?Sized>(lambda: f64, rng: &mut R) -> f64 {
    if lambda < 12.0 {
        let exp_lambda = __rand_rf::<F>((-lambda).exp());
        let mut result = 0.0;
        let mut p = 1.0;
        while p > exp_lambda {
            p = __rand_rf::<F>(p * __rand_gen_f::<F, R>(rng));
            result += 1.0;
        }
        return result - 1.0;
    }
    let log_lambda = __rand_rf::<F>(lambda.ln());
    let sqrt_2lambda = __rand_rf::<F>(__rand_rf::<F>(2.0 * lambda).sqrt());
    let magic_val = __rand_rf::<F>(
        __rand_rf::<F>(lambda * log_lambda) - __rand_log_gamma::<F>(__rand_rf::<F>(1.0 + lambda)),
    );
    let pi = __rand_rf::<F>(std::f64::consts::PI);
    loop {
        let mut comp_dev;
        let mut result;
        loop {
            let x = __rand_gen_f::<F, R>(rng);
            comp_dev = __rand_rf::<F>(__rand_rf::<F>(pi * x).tan());
            result = __rand_rf::<F>(__rand_rf::<F>(sqrt_2lambda * comp_dev) + lambda);
            if result >= 0.0 {
                break;
            }
        }
        result = result.floor();
        let e = __rand_rf::<F>(
            __rand_rf::<F>(
                __rand_rf::<F>(result * log_lambda)
                    - __rand_log_gamma::<F>(__rand_rf::<F>(1.0 + result)),
            ) - magic_val,
        );
        let check = __rand_rf::<F>(
            __rand_rf::<F>(0.9 * __rand_rf::<F>(1.0 + __rand_rf::<F>(comp_dev * comp_dev)))
                * __rand_rf::<F>(e.exp()),
        );
        if __rand_gen_f::<F, R>(rng) <= check {
            return result;
        }
    }
}

/// rand_distr 0.4's Binomial: BINV (inversion) under `n * p` = 10, else Kachitvichyanukul and
/// Schmeiser's BTPE, word for word (`p` above 0.5 is flipped and the result taken from `n`).
fn __rand_binomial<R: Rng + ?Sized>(n0: u64, p0: f64, rng: &mut R) -> u64 {
    if p0 == 0.0 {
        return 0;
    }
    if p0 == 1.0 {
        return n0;
    }
    let p = if p0 <= 0.5 { p0 } else { 1.0 - p0 };
    let q = 1.0 - p;
    let result: u64;
    if (n0 as f64) * p < 10.0 && n0 <= 2147483647 {
        let s = p / q;
        let a = ((n0 + 1) as f64) * s;
        let mut r = q.powi(n0 as i32);
        let mut u: f64 = rng.r#gen();
        let mut x: u64 = 0;
        while u > r {
            u -= r;
            x += 1;
            r *= a / (x as f64) - s;
        }
        result = x;
    } else {
        let n = n0 as f64;
        let np = n * p;
        let npq = np * q;
        let f_m = np + p;
        let m = f_m as i64;
        let p1 = (2.195 * npq.sqrt() - 4.6 * q).floor() + 0.5;
        let x_m = (m as f64) + 0.5;
        let x_l = x_m - p1;
        let x_r = x_m + p1;
        let c = 0.134 + 20.5 / (15.3 + (m as f64));
        let p2 = p1 * (1.0 + 2.0 * c);
        let ll = (f_m - x_l) / (f_m - x_l * p);
        let lambda_l = ll * (1.0 + 0.5 * ll);
        let lr = (x_r - f_m) / (x_r * q);
        let lambda_r = lr * (1.0 + 0.5 * lr);
        let p3 = p2 + c / lambda_l;
        let p4 = p3 + c / lambda_r;
        let mut y: i64;
        loop {
            // (`Uniform::new(0, p4)` / `new(0, 1)`: 52-bit draws, as `gen_range`'s.)
            let u: f64 = rng.gen_range(0.0..p4);
            let mut v: f64 = rng.gen_range(0.0..1.0);
            if !(u > p1) {
                y = (x_m - p1 * v + u) as i64;
                break;
            }
            if !(u > p2) {
                let x = x_l + (u - p1) / c;
                v = v * c + 1.0 - (x - x_m).abs() / p1;
                if v > 1.0 {
                    continue;
                }
                y = x as i64;
            } else if !(u > p3) {
                y = (x_l + v.ln() / lambda_l) as i64;
                if y < 0 {
                    continue;
                }
                v *= (u - p2) * lambda_l;
            } else {
                y = (x_r - v.ln() / lambda_r) as i64;
                if y > 0 && (y as u64) > n0 {
                    continue;
                }
                v *= (u - p3) * lambda_r;
            }
            let k = (y - m).abs();
            if !(k > 20 && (k as f64) < 0.5 * npq - 1.0) {
                let s = p / q;
                let a = s * (n + 1.0);
                let mut f = 1.0;
                if m < y {
                    let mut i = m;
                    loop {
                        i += 1;
                        f *= a / (i as f64) - s;
                        if i == y {
                            break;
                        }
                    }
                } else if m > y {
                    let mut i = y;
                    loop {
                        i += 1;
                        f /= a / (i as f64) - s;
                        if i == m {
                            break;
                        }
                    }
                }
                if v > f {
                    continue;
                }
                break;
            }
            let k = k as f64;
            let rho = (k / npq) * ((k * (k / 3.0 + 0.625) + 1.0 / 6.0) / npq + 0.5);
            let t = -0.5 * k * k / npq;
            let alpha = v.ln();
            if alpha < t - rho {
                break;
            }
            if alpha > t + rho {
                continue;
            }
            let x1 = (y + 1) as f64;
            let f1 = (m + 1) as f64;
            let z = ((n as i64) + 1 - m) as f64;
            let w = ((n as i64) - y + 1) as f64;
            if alpha
                > x_m * (f1 / x1).ln()
                    + (n - (m as f64) + 0.5) * (z / w).ln()
                    + ((y - m) as f64) * (w * p / (x1 * q)).ln()
                    + __rand_stirling(f1)
                    + __rand_stirling(z)
                    - __rand_stirling(x1)
                    - __rand_stirling(w)
            {
                continue;
            }
            break;
        }
        result = y as u64;
    }
    if p != p0 { n0 - result } else { result }
}

fn __rand_stirling(a: f64) -> f64 {
    let a2 = a * a;
    (13860.0 - (462.0 - (132.0 - (99.0 - 140.0 / a2) / a2) / a2) / a2) / a / 166320.0
}

/// The number types `Uniform` samples.
pub trait RandSampleUniform: Copy + PartialOrd + std::fmt::Debug {
    fn __between<R: Rng + ?Sized>(lo: Self, hi: Self, incl: bool, rng: &mut R) -> Self;
    /// rand's sampler for `lo..hi` / `lo..=hi`, as its `{:?}` shows it.
    fn __sampler(lo: Self, hi: Self, incl: bool) -> __RandSamplerDbg;
    fn __zero() -> Self;
    fn __plus(self, other: Self) -> Self;
}

/// A value its `{:?}` shows as the text kept.
struct __RandRaw(String);
impl std::fmt::Debug for __RandRaw {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// `UniformInt { low, range, z }` / `UniformFloat { low, scale }`, as rand 0.8 shows them.
pub struct __RandSamplerDbg {
    int: bool,
    low: String,
    b: String,
    c: String,
}
impl std::fmt::Debug for __RandSamplerDbg {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.int {
            f.debug_struct("UniformInt")
                .field("low", &__RandRaw(self.low.clone()))
                .field("range", &__RandRaw(self.b.clone()))
                .field("z", &__RandRaw(self.c.clone()))
                .finish()
        } else {
            f.debug_struct("UniformFloat")
                .field("low", &__RandRaw(self.low.clone()))
                .field("scale", &__RandRaw(self.b.clone()))
                .finish()
        }
    }
}

/// rand 0.8's `UniformInt::new_inclusive(lo, hi)` fields: the range and the count of values a
/// `large`-bit draw rejects, both shown as the `bits`-bit type.
fn __rand_int_sampler(low: String, lo: i128, hi: i128, bits: u32, signed: bool, large: u32) -> __RandSamplerDbg {
    let m: i128 = 1i128 << bits;
    let range = (hi - lo + 1).rem_euclid(m);
    let z = if range > 0 { ((1i128 << large) - range) % range } else { 0 };
    let shown = |v: i128| if signed && v >= m / 2 { v - m } else { v };
    __RandSamplerDbg { int: true, low, b: format!("{}", shown(range)), c: format!("{}", shown(z)) }
}

impl RandSampleUniform for i8 {
    fn __between<R: Rng + ?Sized>(lo: i8, hi: i8, incl: bool, rng: &mut R) -> i8 {
        rng.__uniform_int(lo, if incl { hi } else { hi - 1 })
    }
    fn __sampler(lo: i8, hi: i8, incl: bool) -> __RandSamplerDbg {
        let h = if incl { hi as i128 } else { hi as i128 - 1 };
        __rand_int_sampler(format!("{:?}", lo), lo as i128, h, 8, true, 32)
    }
    fn __zero() -> i8 {
        0
    }
    fn __plus(self, other: i8) -> i8 {
        self + other
    }
}

impl RandSampleUniform for i16 {
    fn __between<R: Rng + ?Sized>(lo: i16, hi: i16, incl: bool, rng: &mut R) -> i16 {
        rng.__uniform_int(lo, if incl { hi } else { hi - 1 })
    }
    fn __sampler(lo: i16, hi: i16, incl: bool) -> __RandSamplerDbg {
        let h = if incl { hi as i128 } else { hi as i128 - 1 };
        __rand_int_sampler(format!("{:?}", lo), lo as i128, h, 16, true, 32)
    }
    fn __zero() -> i16 {
        0
    }
    fn __plus(self, other: i16) -> i16 {
        self + other
    }
}

impl RandSampleUniform for i32 {
    fn __between<R: Rng + ?Sized>(lo: i32, hi: i32, incl: bool, rng: &mut R) -> i32 {
        rng.__uniform_int(lo, if incl { hi } else { hi - 1 })
    }
    fn __sampler(lo: i32, hi: i32, incl: bool) -> __RandSamplerDbg {
        let h = if incl { hi as i128 } else { hi as i128 - 1 };
        __rand_int_sampler(format!("{:?}", lo), lo as i128, h, 32, true, 32)
    }
    fn __zero() -> i32 {
        0
    }
    fn __plus(self, other: i32) -> i32 {
        self + other
    }
}

impl RandSampleUniform for i64 {
    fn __between<R: Rng + ?Sized>(lo: i64, hi: i64, incl: bool, rng: &mut R) -> i64 {
        rng.__uniform_int(lo, if incl { hi } else { hi - 1 })
    }
    fn __sampler(lo: i64, hi: i64, incl: bool) -> __RandSamplerDbg {
        let h = if incl { hi as i128 } else { hi as i128 - 1 };
        __rand_int_sampler(format!("{:?}", lo), lo as i128, h, 64, true, 64)
    }
    fn __zero() -> i64 {
        0
    }
    fn __plus(self, other: i64) -> i64 {
        self + other
    }
}

impl RandSampleUniform for isize {
    fn __between<R: Rng + ?Sized>(lo: isize, hi: isize, incl: bool, rng: &mut R) -> isize {
        rng.__uniform_int(lo, if incl { hi } else { hi - 1 })
    }
    fn __sampler(lo: isize, hi: isize, incl: bool) -> __RandSamplerDbg {
        let h = if incl { hi as i128 } else { hi as i128 - 1 };
        __rand_int_sampler(format!("{:?}", lo), lo as i128, h, 64, true, 64)
    }
    fn __zero() -> isize {
        0
    }
    fn __plus(self, other: isize) -> isize {
        self + other
    }
}

impl RandSampleUniform for u8 {
    fn __between<R: Rng + ?Sized>(lo: u8, hi: u8, incl: bool, rng: &mut R) -> u8 {
        rng.__uniform_int(lo, if incl { hi } else { hi - 1 })
    }
    fn __sampler(lo: u8, hi: u8, incl: bool) -> __RandSamplerDbg {
        let h = if incl { hi as i128 } else { hi as i128 - 1 };
        __rand_int_sampler(format!("{:?}", lo), lo as i128, h, 8, false, 32)
    }
    fn __zero() -> u8 {
        0
    }
    fn __plus(self, other: u8) -> u8 {
        self + other
    }
}

impl RandSampleUniform for u16 {
    fn __between<R: Rng + ?Sized>(lo: u16, hi: u16, incl: bool, rng: &mut R) -> u16 {
        rng.__uniform_int(lo, if incl { hi } else { hi - 1 })
    }
    fn __sampler(lo: u16, hi: u16, incl: bool) -> __RandSamplerDbg {
        let h = if incl { hi as i128 } else { hi as i128 - 1 };
        __rand_int_sampler(format!("{:?}", lo), lo as i128, h, 16, false, 32)
    }
    fn __zero() -> u16 {
        0
    }
    fn __plus(self, other: u16) -> u16 {
        self + other
    }
}

impl RandSampleUniform for u32 {
    fn __between<R: Rng + ?Sized>(lo: u32, hi: u32, incl: bool, rng: &mut R) -> u32 {
        rng.__uniform_int(lo, if incl { hi } else { hi - 1 })
    }
    fn __sampler(lo: u32, hi: u32, incl: bool) -> __RandSamplerDbg {
        let h = if incl { hi as i128 } else { hi as i128 - 1 };
        __rand_int_sampler(format!("{:?}", lo), lo as i128, h, 32, false, 32)
    }
    fn __zero() -> u32 {
        0
    }
    fn __plus(self, other: u32) -> u32 {
        self + other
    }
}

impl RandSampleUniform for u64 {
    fn __between<R: Rng + ?Sized>(lo: u64, hi: u64, incl: bool, rng: &mut R) -> u64 {
        rng.__uniform_int(lo, if incl { hi } else { hi - 1 })
    }
    fn __sampler(lo: u64, hi: u64, incl: bool) -> __RandSamplerDbg {
        let h = if incl { hi as i128 } else { hi as i128 - 1 };
        __rand_int_sampler(format!("{:?}", lo), lo as i128, h, 64, false, 64)
    }
    fn __zero() -> u64 {
        0
    }
    fn __plus(self, other: u64) -> u64 {
        self + other
    }
}

impl RandSampleUniform for usize {
    fn __between<R: Rng + ?Sized>(lo: usize, hi: usize, incl: bool, rng: &mut R) -> usize {
        rng.__uniform_int(lo, if incl { hi } else { hi - 1 })
    }
    fn __sampler(lo: usize, hi: usize, incl: bool) -> __RandSamplerDbg {
        let h = if incl { hi as i128 } else { hi as i128 - 1 };
        __rand_int_sampler(format!("{:?}", lo), lo as i128, h, 64, false, 64)
    }
    fn __zero() -> usize {
        0
    }
    fn __plus(self, other: usize) -> usize {
        self + other
    }
}

impl RandSampleUniform for f32 {
    fn __between<R: Rng + ?Sized>(lo: f32, hi: f32, incl: bool, rng: &mut R) -> f32 {
        rng.__uniform_float(lo, __rand_scale_f32(lo, hi, incl))
    }
    fn __sampler(lo: f32, hi: f32, incl: bool) -> __RandSamplerDbg {
        __RandSamplerDbg { int: false, low: format!("{:?}", lo), b: format!("{:?}", __rand_scale_f32(lo, hi, incl)), c: String::new() }
    }
    fn __zero() -> f32 {
        0.0
    }
    fn __plus(self, other: f32) -> f32 {
        self + other
    }
}

/// rand 0.8's `UniformFloat` scale: `high - low` (over `1 - EPSILON` when inclusive), stepped
/// down until the largest draw stays in range.
fn __rand_scale_f32(lo: f32, hi: f32, incl: bool) -> f32 {
    let max_rand: f32 = 1.0 - f32::EPSILON;
    if incl {
        let mut scale = (hi - lo) / max_rand;
        if !scale.is_finite() {
            panic!("Uniform::new_inclusive: range overflow");
        }
        while scale * max_rand + lo > hi {
            scale = scale.next_down();
        }
        scale
    } else {
        let mut scale = hi - lo;
        if !scale.is_finite() {
            panic!("Uniform::new: range overflow");
        }
        while scale * max_rand + lo >= hi {
            scale = scale.next_down();
        }
        scale
    }
}

impl RandSampleUniform for f64 {
    fn __between<R: Rng + ?Sized>(lo: f64, hi: f64, incl: bool, rng: &mut R) -> f64 {
        rng.__uniform_float(lo, __rand_scale_f64(lo, hi, incl))
    }
    fn __sampler(lo: f64, hi: f64, incl: bool) -> __RandSamplerDbg {
        __RandSamplerDbg { int: false, low: format!("{:?}", lo), b: format!("{:?}", __rand_scale_f64(lo, hi, incl)), c: String::new() }
    }
    fn __zero() -> f64 {
        0.0
    }
    fn __plus(self, other: f64) -> f64 {
        self + other
    }
}

/// rand 0.8's `UniformFloat` scale: `high - low` (over `1 - EPSILON` when inclusive), stepped
/// down until the largest draw stays in range.
fn __rand_scale_f64(lo: f64, hi: f64, incl: bool) -> f64 {
    let max_rand: f64 = 1.0 - f64::EPSILON;
    if incl {
        let mut scale = (hi - lo) / max_rand;
        if !scale.is_finite() {
            panic!("Uniform::new_inclusive: range overflow");
        }
        while scale * max_rand + lo > hi {
            scale = scale.next_down();
        }
        scale
    } else {
        let mut scale = hi - lo;
        if !scale.is_finite() {
            panic!("Uniform::new: range overflow");
        }
        while scale * max_rand + lo >= hi {
            scale = scale.next_down();
        }
        scale
    }
}

/// `rand::distributions::Uniform<T>` (rand 0.8: `new` panics on an empty range).
#[derive(Clone, Copy, PartialEq)]
pub struct RandUniform<X> {
    low: X,
    high: X,
    inclusive: bool,
}

impl<X: RandSampleUniform> std::fmt::Debug for RandUniform<X> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_tuple("Uniform").field(&X::__sampler(self.low, self.high, self.inclusive)).finish()
    }
}

impl<X: RandSampleUniform + PartialOrd> RandUniform<X> {
    pub fn new(low: X, high: X) -> RandUniform<X> {
        if !(low < high) {
            panic!("Uniform::new called with `low >= high`");
        }
        let _ = X::__sampler(low, high, false);
        RandUniform { low, high, inclusive: false }
    }
    pub fn new_inclusive(low: X, high: X) -> RandUniform<X> {
        if !(low <= high) {
            panic!("Uniform::new_inclusive called with `low > high`");
        }
        let _ = X::__sampler(low, high, true);
        RandUniform { low, high, inclusive: true }
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> X {
        X::__between(self.low, self.high, self.inclusive, rng)
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = X> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

/// rand 0.9's `rand::distr::Uniform<T>`: `new` gives a `Result`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RandUniform09<X> {
    low: X,
    high: X,
    inclusive: bool,
}

/// rand 0.9's `rand::distr::uniform::Error`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandUniformError {
    EmptyRange,
    NonFinite,
}

impl std::fmt::Display for RandUniformError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandUniformError::EmptyRange => "low > high (or equal if exclusive) in uniform distribution",
            RandUniformError::NonFinite => "Non-finite range in uniform distribution",
        })
    }
}

impl std::error::Error for RandUniformError {}

impl<X: RandSampleUniform + PartialOrd> RandUniform09<X> {
    pub fn new(low: X, high: X) -> Result<RandUniform09<X>, RandUniformError> {
        if !(low < high) {
            return Err(RandUniformError::EmptyRange);
        }
        Ok(RandUniform09 { low, high, inclusive: false })
    }
    pub fn new_inclusive(low: X, high: X) -> Result<RandUniform09<X>, RandUniformError> {
        if !(low <= high) {
            return Err(RandUniformError::EmptyRange);
        }
        Ok(RandUniform09 { low, high, inclusive: true })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> X {
        X::__between(self.low, self.high, self.inclusive, rng)
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = X> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

/// `rand::distributions::WeightedError`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandWeightedError {
    NoItem,
    InvalidWeight,
    AllWeightsZero,
    TooMany,
}

impl std::fmt::Display for RandWeightedError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandWeightedError::NoItem => "No weights provided in distribution",
            RandWeightedError::InvalidWeight => "A weight is invalid in distribution",
            RandWeightedError::AllWeightsZero => "All weights are zero in distribution",
            RandWeightedError::TooMany => "Too many weights (hit u32::MAX) in distribution",
        })
    }
}

impl std::error::Error for RandWeightedError {}

/// The weight types of a `WeightedIndex`.
pub trait RandWeight: RandSampleUniform {}

impl RandWeight for i8 {}
impl RandWeight for i16 {}
impl RandWeight for i32 {}
impl RandWeight for i64 {}
impl RandWeight for isize {}
impl RandWeight for u8 {}
impl RandWeight for u16 {}
impl RandWeight for u32 {}
impl RandWeight for u64 {}
impl RandWeight for usize {}
impl RandWeight for f32 {}
impl RandWeight for f64 {}

/// `rand::distributions::WeightedIndex<X>` (rand 0.8): the running totals before each weight, and
/// a uniform draw below the total.
#[derive(Clone, PartialEq)]
pub struct RandWeightedIndex<X> {
    cumulative_weights: Vec<X>,
    total_weight: X,
}

impl<X: RandWeight> std::fmt::Debug for RandWeightedIndex<X> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("WeightedIndex")
            .field("cumulative_weights", &self.cumulative_weights)
            .field("total_weight", &self.total_weight)
            .field("weight_distribution", &X::__sampler(X::__zero(), self.total_weight, false))
            .finish()
    }
}

impl<X: RandWeight + PartialOrd> RandWeightedIndex<X> {
    pub fn new<I: IntoIterator<Item = X>>(weights: I) -> Result<RandWeightedIndex<X>, RandWeightedError> {
        let zero = X::__zero();
        let mut iter = weights.into_iter();
        let mut total_weight = match iter.next() {
            Some(w) => w,
            None => return Err(RandWeightedError::NoItem),
        };
        if !(total_weight >= zero) {
            return Err(RandWeightedError::InvalidWeight);
        }
        let mut cumulative_weights = Vec::new();
        for w in iter {
            if !(w >= zero) {
                return Err(RandWeightedError::InvalidWeight);
            }
            cumulative_weights.push(total_weight);
            total_weight = total_weight.__plus(w);
        }
        if total_weight == zero {
            return Err(RandWeightedError::AllWeightsZero);
        }
        let _ = X::__sampler(zero, total_weight, false);
        Ok(RandWeightedIndex { cumulative_weights, total_weight })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> usize {
        let chosen = X::__between(X::__zero(), self.total_weight, false, rng);
        let (mut lo, mut hi) = (0, self.cumulative_weights.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.cumulative_weights[mid] <= chosen {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = usize> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

/// `rand::distributions::BernoulliError`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandBernoulliError {
    InvalidProbability,
}

impl std::fmt::Display for RandBernoulliError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("p is outside [0, 1] in Bernoulli distribution")
    }
}

impl std::error::Error for RandBernoulliError {}

/// `rand::distributions::Bernoulli`.
#[derive(Clone, Copy, PartialEq)]
pub struct RandBernoulli {
    p: f64,
}

/// rand's `Bernoulli { p_int }`: `p` scaled to 2^64 (`u64::MAX` when certain).
impl std::fmt::Debug for RandBernoulli {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let p_int: u128 = if self.p == 1.0 {
            18446744073709551615u128
        } else {
            (self.p * 18446744073709551616.0) as u128
        };
        f.debug_struct("Bernoulli").field("p_int", &p_int).finish()
    }
}

impl RandBernoulli {
    pub fn new(p: f64) -> Result<RandBernoulli, RandBernoulliError> {
        if !(0.0..=1.0).contains(&p) {
            return Err(RandBernoulliError::InvalidProbability);
        }
        Ok(RandBernoulli { p })
    }
    pub fn from_ratio(numerator: u32, denominator: u32) -> Result<RandBernoulli, RandBernoulliError> {
        if numerator > denominator || denominator == 0 {
            return Err(RandBernoulliError::InvalidProbability);
        }
        Ok(RandBernoulli { p: numerator as f64 / denominator as f64 })
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = bool> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

impl RandDistribution<bool> for RandBernoulli {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> bool {
        rng.gen_bool(self.p)
    }
}

/// `rand::distributions::Alphanumeric`: an ASCII letter or digit, as a `u8`.
#[derive(Clone, Copy, Debug)]
pub struct RandAlphanumeric;

impl RandAlphanumeric {
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = u8> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
    pub fn sample_string<R: Rng + ?Sized>(&self, rng: &mut R, len: usize) -> String {
        (0..len).map(|_| self.sample(rng) as char).collect()
    }
}

impl RandDistribution<u8> for RandAlphanumeric {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> u8 {
        let set = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
        set[rng.gen_range(0..62)]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandNormalError {
    MeanTooSmall,
    BadVariance,
}

impl std::fmt::Display for RandNormalError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandNormalError::MeanTooSmall => "mean < 0 or NaN in log-normal distribution",
            RandNormalError::BadVariance => "variation parameter is non-finite in (log)normal distribution",
        })
    }
}

impl std::error::Error for RandNormalError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandExpError {
    LambdaTooSmall,
}

impl std::fmt::Display for RandExpError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandExpError::LambdaTooSmall => "lambda is negative or NaN in exponential distribution",
        })
    }
}

impl std::error::Error for RandExpError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandPoissonError {
    ShapeTooSmall,
}

impl std::fmt::Display for RandPoissonError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandPoissonError::ShapeTooSmall => "lambda is not positive in Poisson distribution",
        })
    }
}

impl std::error::Error for RandPoissonError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandBinomialError {
    ProbabilityTooSmall,
    ProbabilityTooLarge,
}

impl std::fmt::Display for RandBinomialError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandBinomialError::ProbabilityTooSmall => "p < 0 or is NaN in binomial distribution",
            RandBinomialError::ProbabilityTooLarge => "p > 1 in binomial distribution",
        })
    }
}

impl std::error::Error for RandBinomialError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandGammaError {
    ShapeTooSmall,
    ScaleTooSmall,
    ScaleTooLarge,
}

impl std::fmt::Display for RandGammaError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandGammaError::ShapeTooSmall => "shape is not positive in gamma distribution",
            RandGammaError::ScaleTooSmall => "scale is not positive in gamma distribution",
            RandGammaError::ScaleTooLarge => "scale is infinity in gamma distribution",
        })
    }
}

impl std::error::Error for RandGammaError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandBetaError {
    AlphaTooSmall,
    BetaTooSmall,
}

impl std::fmt::Display for RandBetaError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandBetaError::AlphaTooSmall => "alpha is not positive in beta distribution",
            RandBetaError::BetaTooSmall => "beta is not positive in beta distribution",
        })
    }
}

impl std::error::Error for RandBetaError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandChiSquaredError {
    DoFTooSmall,
}

impl std::fmt::Display for RandChiSquaredError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandChiSquaredError::DoFTooSmall => "degrees-of-freedom k is not positive in chi-squared distribution",
        })
    }
}

impl std::error::Error for RandChiSquaredError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandStudentTError {
    DoFTooSmall,
}

impl std::fmt::Display for RandStudentTError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandStudentTError::DoFTooSmall => "degrees-of-freedom n is not positive in Student t distribution",
        })
    }
}

impl std::error::Error for RandStudentTError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandTriangularError {
    RangeTooSmall,
    ModeRange,
}

impl std::fmt::Display for RandTriangularError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandTriangularError::RangeTooSmall => "requirement min <= max is not met in triangular distribution",
            RandTriangularError::ModeRange => "mode is outside [min, max] in triangular distribution",
        })
    }
}

impl std::error::Error for RandTriangularError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandParetoError {
    ScaleTooSmall,
    ShapeTooSmall,
}

impl std::fmt::Display for RandParetoError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandParetoError::ScaleTooSmall => "scale is not positive in Pareto distribution",
            RandParetoError::ShapeTooSmall => "shape is not positive in Pareto distribution",
        })
    }
}

impl std::error::Error for RandParetoError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandCauchyError {
    ScaleTooSmall,
}

impl std::fmt::Display for RandCauchyError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandCauchyError::ScaleTooSmall => "scale is not positive in Cauchy distribution",
        })
    }
}

impl std::error::Error for RandCauchyError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandWeibullError {
    ScaleTooSmall,
    ShapeTooSmall,
}

impl std::fmt::Display for RandWeibullError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandWeibullError::ScaleTooSmall => "scale is not positive in Weibull distribution",
            RandWeibullError::ShapeTooSmall => "shape is not positive in Weibull distribution",
        })
    }
}

impl std::error::Error for RandWeibullError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandGeoError {
    InvalidProbability,
}

impl std::fmt::Display for RandGeoError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            RandGeoError::InvalidProbability => "p is NaN or outside the interval [0, 1] in geometric distribution",
        })
    }
}

impl std::error::Error for RandGeoError {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RandNormal<F> {
    mean: F,
    std_dev: F,
}

impl<F: RandFloat> RandNormal<F> {
    pub fn new(mean: F, std_dev: F) -> Result<RandNormal<F>, RandNormalError> {
        if !std_dev.__f().is_finite() { return Err(RandNormalError::BadVariance); }
        Ok(RandNormal { mean, std_dev })
    }
    pub fn from_mean_cv(mean: F, cv: F) -> Result<RandNormal<F>, RandNormalError> {
        if !cv.__f().is_finite() || cv.__f() < 0.0 {
            return Err(RandNormalError::BadVariance);
        }
        Ok(RandNormal { mean, std_dev: F::__of(cv.__f() * mean.__f()) })
    }
    pub fn from_zscore(&self, zscore: F) -> F {
        F::__of(self.mean.__f() + self.std_dev.__f() * zscore.__f())
    }
    pub fn mean(&self) -> F {
        self.mean
    }
    pub fn std_dev(&self) -> F {
        self.std_dev
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        __rand_zscore(self.mean, self.std_dev, rng)
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct RandLogNormal<F> {
    mu: F,
    sigma: F,
}

impl<F: RandFloat> RandLogNormal<F> {
    pub fn new(mu: F, sigma: F) -> Result<RandLogNormal<F>, RandNormalError> {
        if !sigma.__f().is_finite() { return Err(RandNormalError::BadVariance); }
        Ok(RandLogNormal { mu, sigma })
    }
    pub fn from_mean_cv(mean: F, cv: F) -> Result<RandLogNormal<F>, RandNormalError> {
        let (mean, cv) = (mean.__f(), cv.__f());
        if cv == 0.0 {
            return Ok(RandLogNormal { mu: F::__of(mean.ln()), sigma: F::__of(0.0) });
        }
        if !(mean > 0.0) {
            return Err(RandNormalError::MeanTooSmall);
        }
        if !(cv >= 0.0) {
            return Err(RandNormalError::BadVariance);
        }
        let a = 1.0 + cv * cv;
        let mu = 0.5 * (mean * mean / a).ln();
        let sigma = a.ln().sqrt();
        RandLogNormal::new(F::__of(mu), F::__of(sigma))
    }
    pub fn from_zscore(&self, zscore: F) -> F {
        F::__of((self.mu.__f() + self.sigma.__f() * zscore.__f()).exp())
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        F::__of(__rand_zscore(self.mu, self.sigma, rng).__f().exp())
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct RandExp<F> {
    lambda: F,
}

impl<F: RandFloat> RandExp<F> {
    pub fn new(lambda: F) -> Result<RandExp<F>, RandExpError> {
        if !(lambda.__f() >= 0.0) { return Err(RandExpError::LambdaTooSmall); }
        Ok(RandExp { lambda })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        // rand_distr: `Exp1` times `1 / lambda`, both rounded to `F`.
        let e = F::__of(rng.sample::<f64, _>(RandExp1));
        F::__of(e.__f() * F::__of(1.0 / self.lambda.__f()).__f())
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct RandPoisson<F> {
    lambda: F,
}

impl<F: RandFloat> RandPoisson<F> {
    pub fn new(lambda: F) -> Result<RandPoisson<F>, RandPoissonError> {
        if !(lambda.__f() > 0.0) { return Err(RandPoissonError::ShapeTooSmall); }
        Ok(RandPoisson { lambda })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        F::__of(__rand_poisson::<F, R>(self.lambda.__f(), rng))
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct RandGamma<F> {
    shape: F,
    scale: F,
}

impl<F: RandFloat> RandGamma<F> {
    pub fn new(shape: F, scale: F) -> Result<RandGamma<F>, RandGammaError> {
        if !(shape.__f() > 0.0) { return Err(RandGammaError::ShapeTooSmall); }
        if !(scale.__f() > 0.0) { return Err(RandGammaError::ScaleTooSmall); }
        Ok(RandGamma { shape, scale })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        F::__of(__rand_gamma::<F, R>(self.shape.__f(), self.scale.__f(), rng))
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct RandBeta<F> {
    alpha: F,
    beta: F,
}

impl<F: RandFloat> RandBeta<F> {
    pub fn new(alpha: F, beta: F) -> Result<RandBeta<F>, RandBetaError> {
        if !(alpha.__f() > 0.0) { return Err(RandBetaError::AlphaTooSmall); }
        if !(beta.__f() > 0.0) { return Err(RandBetaError::BetaTooSmall); }
        Ok(RandBeta { alpha, beta })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        F::__of(__rand_beta::<F, R>(self.alpha.__f(), self.beta.__f(), rng))
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct RandChiSquared<F> {
    k: F,
}

impl<F: RandFloat> RandChiSquared<F> {
    pub fn new(k: F) -> Result<RandChiSquared<F>, RandChiSquaredError> {
        if k.__f() != 1.0 && !(__rand_rf::<F>(0.5 * k.__f()) > 0.0) { return Err(RandChiSquaredError::DoFTooSmall); }
        Ok(RandChiSquared { k })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        F::__of(__rand_chi_squared::<F, R>(self.k.__f(), rng))
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct RandStudentT<F> {
    n: F,
}

impl<F: RandFloat> RandStudentT<F> {
    pub fn new(n: F) -> Result<RandStudentT<F>, RandStudentTError> {
        if !(n.__f() > 0.0) { return Err(RandStudentTError::DoFTooSmall); }
        Ok(RandStudentT { n })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        let norm = __rand_normal_f::<F, R>(rng);
        let n = self.n.__f();
        F::__of(norm * __rand_rf::<F>(__rand_rf::<F>(n / __rand_chi_squared::<F, R>(n, rng)).sqrt()))
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

// `{:?}` as rand_distr shows these: its fields, computed from the parameters kept here.
/// `Exp { lambda_inverse }` for a rate.
struct __RandDbgExp<F>(F);
impl<F: RandFloat> std::fmt::Debug for __RandDbgExp<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        f.debug_struct("Exp")
            .field("lambda_inverse", &F::__of(1.0 / s.0.__f()))
            .finish()
    }
}
/// `GammaLargeShape { scale, c, d }` for a shape and scale.
struct __RandDbgGammaLarge<F>(F, F);
impl<F: RandFloat> std::fmt::Debug for __RandDbgGammaLarge<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        {
            let d = __rand_rf::<F>(s.0.__f() - __rand_rf::<F>(1.0 / 3.0));
            let c = __rand_rf::<F>(1.0 / __rand_rf::<F>(__rand_rf::<F>(9.0 * d).sqrt()));
            f.debug_struct("GammaLargeShape")
                .field("scale", &s.1)
                .field("c", &F::__of(c))
                .field("d", &F::__of(d))
                .finish()
        }
    }
}
/// `GammaSmallShape { inv_shape, large_shape }`.
struct __RandDbgGammaSmall<F>(F, F);
impl<F: RandFloat> std::fmt::Debug for __RandDbgGammaSmall<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        f.debug_struct("GammaSmallShape")
            .field("inv_shape", &F::__of(1.0 / s.0.__f()))
            .field("large_shape", &__RandDbgGammaLarge(F::__of(s.0.__f() + 1.0), s.1))
            .finish()
    }
}
/// `Gamma { repr }`, by shape: `One(Exp)`, `Small(..)` below 1, `Large(..)` above.
struct __RandDbgGamma<F>(F, F);
impl<F: RandFloat> std::fmt::Debug for __RandDbgGamma<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        f.debug_struct("Gamma")
            .field("repr", &__RandDbgGammaRepr(s.0, s.1))
            .finish()
    }
}
struct __RandDbgGammaRepr<F>(F, F);
impl<F: RandFloat> std::fmt::Debug for __RandDbgGammaRepr<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        {
            let shape = s.0.__f();
            if shape == 1.0 {
                f.debug_tuple("One").field(&__RandDbgExp(F::__of(1.0 / s.1.__f()))).finish()
            } else if shape < 1.0 {
                f.debug_tuple("Small").field(&__RandDbgGammaSmall(s.0, s.1)).finish()
            } else {
                f.debug_tuple("Large").field(&__RandDbgGammaLarge(s.0, s.1)).finish()
            }
        }
    }
}
/// `ChiSquared { repr }`: `DoFExactlyOne`, or `DoFAnythingElse(Gamma(k / 2, 2))`.
struct __RandDbgChi<F>(F);
impl<F: RandFloat> std::fmt::Debug for __RandDbgChi<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        f.debug_struct("ChiSquared")
            .field("repr", &__RandDbgChiRepr(s.0))
            .finish()
    }
}
struct __RandDbgChiRepr<F>(F);
impl<F: RandFloat> std::fmt::Debug for __RandDbgChiRepr<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        {
            if s.0.__f() == 1.0 {
                f.write_str("DoFExactlyOne")
            } else {
                f.debug_tuple("DoFAnythingElse")
                    .field(&__RandDbgGamma(F::__of(0.5 * s.0.__f()), F::__of(2.0)))
                    .finish()
            }
        }
    }
}
/// Beta's `BB { alpha, beta, gamma }` / `BC { alpha, beta, delta, kappa1, kappa2 }`, for the
/// (ordered) `a` and `b` it keeps.
struct __RandDbgBetaAlgo<F>(F, F);
impl<F: RandFloat> std::fmt::Debug for __RandDbgBetaAlgo<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        {
            let (a, b) = (s.0.__f(), s.1.__f());
            let alpha = __rand_rf::<F>(a + b);
            if a > 1.0 && a <= b {
                let beta = __rand_rf::<F>(__rand_rf::<F>(__rand_rf::<F>(alpha - 2.0) / __rand_rf::<F>(__rand_rf::<F>(__rand_rf::<F>(2.0 * a) * b) - alpha)).sqrt());
                let gamma = __rand_rf::<F>(a + __rand_rf::<F>(1.0 / beta));
                f.debug_tuple("BB")
                    .field(&__RandDbgFields("BB", [("alpha", F::__of(alpha)), ("beta", F::__of(beta)), ("gamma", F::__of(gamma))].to_vec()))
                    .finish()
            } else {
                let beta = __rand_rf::<F>(1.0 / b);
                let delta = __rand_rf::<F>(__rand_rf::<F>(1.0 + a) - b);
                let kappa1 = __rand_rf::<F>(
                    __rand_rf::<F>(delta * __rand_rf::<F>(__rand_rf::<F>(1.0 / 18.0 / 4.0) + __rand_rf::<F>(__rand_rf::<F>(3.0 / 18.0 / 4.0) * b)))
                        / __rand_rf::<F>(__rand_rf::<F>(a * beta) - __rand_rf::<F>(14.0 / 18.0)),
                );
                let kappa2 = __rand_rf::<F>(0.25 + __rand_rf::<F>(__rand_rf::<F>(0.5 + __rand_rf::<F>(0.25 / delta)) * b));
                f.debug_tuple("BC")
                    .field(&__RandDbgFields(
                        "BC",
                        [("alpha", F::__of(alpha)), ("beta", F::__of(beta)), ("delta", F::__of(delta)), ("kappa1", F::__of(kappa1)), ("kappa2", F::__of(kappa2))].to_vec(),
                    ))
                    .finish()
            }
        }
    }
}
/// A struct of `F` fields, by name.
struct __RandDbgFields<F>(&'static str, Vec<(&'static str, F)>);
impl<F: RandFloat> std::fmt::Debug for __RandDbgFields<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let mut d = f.debug_struct(self.0);
        for (name, v) in &self.1 {
            d.field(name, v);
        }
        d.finish()
    }
}

impl<F: RandFloat> std::fmt::Debug for RandExp<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        std::fmt::Debug::fmt(&__RandDbgExp(s.lambda), f)
    }
}
impl<F: RandFloat> std::fmt::Debug for RandLogNormal<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        f.debug_struct("LogNormal")
            .field("norm", &RandNormal { mean: s.mu, std_dev: s.sigma })
            .finish()
    }
}
impl<F: RandFloat> std::fmt::Debug for RandPoisson<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        {
            let lambda = s.lambda.__f();
            let log_lambda = __rand_rf::<F>(lambda.ln());
            let magic_val = __rand_rf::<F>(
                __rand_rf::<F>(lambda * log_lambda) - __rand_log_gamma::<F>(__rand_rf::<F>(1.0 + lambda)),
            );
            f.debug_struct("Poisson")
                .field("lambda", &s.lambda)
                .field("exp_lambda", &F::__of((-lambda).exp()))
                .field("log_lambda", &F::__of(log_lambda))
                .field("sqrt_2lambda", &F::__of(__rand_rf::<F>(2.0 * lambda).sqrt()))
                .field("magic_val", &F::__of(magic_val))
                .finish()
        }
    }
}
impl<F: RandFloat> std::fmt::Debug for RandGamma<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        std::fmt::Debug::fmt(&__RandDbgGamma(s.shape, s.scale), f)
    }
}
impl<F: RandFloat> std::fmt::Debug for RandChiSquared<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        std::fmt::Debug::fmt(&__RandDbgChi(s.k), f)
    }
}
impl<F: RandFloat> std::fmt::Debug for RandStudentT<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        f.debug_struct("StudentT")
            .field("chi", &__RandDbgChi(s.n))
            .field("dof", &s.n)
            .finish()
    }
}
impl<F: RandFloat> std::fmt::Debug for RandBeta<F> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let s = self;
        {
            // (rand_distr keeps the smaller first, swapped again for BC, where the larger leads.)
            let (lo, hi, switched) = if s.alpha.__f() < s.beta.__f() { (s.alpha, s.beta, false) } else { (s.beta, s.alpha, true) };
            let (a, b, switched) = if lo.__f() > 1.0 { (lo, hi, switched) } else { (hi, lo, !switched) };
            f.debug_struct("Beta")
                .field("a", &a)
                .field("b", &b)
                .field("switched_params", &switched)
                .field("algorithm", &__RandDbgBetaAlgo(a, b))
                .finish()
        }
    }
}

/// `rand_distr::Triangular`, at `F`'s precision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RandTriangular<F> {
    min: F,
    max: F,
    mode: F,
}

impl<F: RandFloat> RandTriangular<F> {
    pub fn new(min: F, max: F, mode: F) -> Result<RandTriangular<F>, RandTriangularError> {
        if !(max.__f() >= min.__f()) { return Err(RandTriangularError::RangeTooSmall); }
        if !(mode.__f() >= min.__f() && max.__f() >= mode.__f()) { return Err(RandTriangularError::ModeRange); }
        Ok(RandTriangular { min, max, mode })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        let (min, max, mode) = (self.min.__f(), self.max.__f(), self.mode.__f());
        let f = __rand_gen_f::<F, R>(rng);
        let diff_mode_min = __rand_rf::<F>(mode - min);
        let range = __rand_rf::<F>(max - min);
        let f_range = __rand_rf::<F>(f * range);
        F::__of(if f_range < diff_mode_min {
            min + __rand_rf::<F>(__rand_rf::<F>(f_range * diff_mode_min).sqrt())
        } else {
            max - __rand_rf::<F>(__rand_rf::<F>(__rand_rf::<F>(range - f_range) * __rand_rf::<F>(max - mode)).sqrt())
        })
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

/// `rand_distr::Pareto`, at `F`'s precision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RandPareto<F> {
    scale: F,
    inv_neg_shape: F,
}

impl<F: RandFloat> RandPareto<F> {
    pub fn new(scale: F, shape: F) -> Result<RandPareto<F>, RandParetoError> {
        if !(scale.__f() > 0.0) { return Err(RandParetoError::ScaleTooSmall); }
        if !(shape.__f() > 0.0) { return Err(RandParetoError::ShapeTooSmall); }
        Ok(RandPareto { scale, inv_neg_shape: F::__of(-1.0 / shape.__f()) })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        let u = __rand_open_closed_f::<F, R>(rng);
        F::__of(self.scale.__f() * __rand_rf::<F>(u.powf(self.inv_neg_shape.__f())))
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

/// `rand_distr::Cauchy`, at `F`'s precision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RandCauchy<F> {
    median: F,
    scale: F,
}

impl<F: RandFloat> RandCauchy<F> {
    pub fn new(median: F, scale: F) -> Result<RandCauchy<F>, RandCauchyError> {
        if !(scale.__f() > 0.0) { return Err(RandCauchyError::ScaleTooSmall); }
        Ok(RandCauchy { median, scale })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        let x = __rand_gen_f::<F, R>(rng);
        let pi = __rand_rf::<F>(std::f64::consts::PI);
        let comp_dev = __rand_rf::<F>(__rand_rf::<F>(pi * x).tan());
        F::__of(self.median.__f() + __rand_rf::<F>(self.scale.__f() * comp_dev))
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

/// `rand_distr::Weibull`, at `F`'s precision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RandWeibull<F> {
    inv_shape: F,
    scale: F,
}

impl<F: RandFloat> RandWeibull<F> {
    pub fn new(scale: F, shape: F) -> Result<RandWeibull<F>, RandWeibullError> {
        if !(scale.__f() > 0.0) { return Err(RandWeibullError::ScaleTooSmall); }
        if !(shape.__f() > 0.0) { return Err(RandWeibullError::ShapeTooSmall); }
        Ok(RandWeibull { inv_shape: F::__of(1.0 / shape.__f()), scale })
    }
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> F {
        let x = __rand_open_closed_f::<F, R>(rng);
        let l = __rand_rf::<F>(-__rand_rf::<F>(x.ln()));
        F::__of(self.scale.__f() * __rand_rf::<F>(l.powf(self.inv_shape.__f())))
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = F> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

/// `rand_distr::Binomial`: successes in `n` trials.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RandBinomial {
    n: u64,
    p: f64,
}

impl RandBinomial {
    pub fn new(n: u64, p: f64) -> Result<RandBinomial, RandBinomialError> {
        if !(p >= 0.0) {
            return Err(RandBinomialError::ProbabilityTooSmall);
        }
        if !(p <= 1.0) {
            return Err(RandBinomialError::ProbabilityTooLarge);
        }
        Ok(RandBinomial { n, p })
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = u64> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

impl RandDistribution<u64> for RandBinomial {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> u64 {
        __rand_binomial(self.n, self.p, rng)
    }
}

/// `rand_distr::Geometric`: failures before the first success (rand_distr 0.4: the trivial
/// algorithm from p = 2/3, else Bringmann and Friedrich's, with `pi = (1 - p)^(2^k)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RandGeometric {
    p: f64,
    pi: f64,
    k: u64,
}

impl RandGeometric {
    pub fn new(p: f64) -> Result<RandGeometric, RandGeoError> {
        if !p.is_finite() || p < 0.0 || p > 1.0 {
            return Err(RandGeoError::InvalidProbability);
        }
        if p == 0.0 || p >= 2.0 / 3.0 {
            return Ok(RandGeometric { p, pi: p, k: 0 });
        }
        let mut k = 1;
        let mut pi = (1.0 - p).powi(2);
        while pi > 0.5 {
            k += 1;
            pi = pi * pi;
        }
        Ok(RandGeometric { p, pi, k })
    }
    pub fn sample_iter<R: Rng>(self, mut rng: R) -> impl Iterator<Item = u64> {
        std::iter::repeat_with(move || self.sample(&mut rng))
    }
}

impl RandDistribution<u64> for RandGeometric {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> u64 {
        if self.p >= 2.0 / 3.0 {
            let mut failures = 0;
            loop {
                let u: f64 = rng.r#gen();
                if u <= self.p {
                    break;
                }
                failures += 1;
            }
            return failures;
        }
        if self.p == 0.0 {
            return u64::MAX;
        }
        let (p, pi, k) = (self.p, self.pi, self.k);
        let mut d: u64 = 0;
        while rng.r#gen::<f64>() < pi {
            d += 1;
        }
        let m = loop {
            // (`gen::<u64>() & (2^k - 1)`, exact: the low bits of a rounded `u64` are lost.)
            let m = rng.__low_u64(k);
            let p_reject = if m <= 2147483647 { (1.0 - p).powi(m as i32) } else { (1.0 - p).powf(m as f64) };
            let u: f64 = rng.r#gen();
            if u < p_reject {
                break m;
            }
        };
        d * 2u64.pow(k as u32) + m
    }
}

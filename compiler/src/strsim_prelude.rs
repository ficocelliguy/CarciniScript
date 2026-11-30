// (strsim prelude)
// The bundled `strsim` crate (0.11): string similarity metrics, with strsim's arithmetic, so the
// distances and scores are its. `strsim::levenshtein` and the rest are `__strsim_levenshtein`
// here (`bundled::STRSIM_RENAMES`). The `generic_*` functions take slices (`&[T]`, `&v`, `&[1,
// 2]`) of one element type; `generic_hamming` takes any two `IntoIterator`s of it.

#[derive(Debug, PartialEq)]
pub enum StrSimError {
    DifferentLengthArgs,
}

impl std::fmt::Display for StrSimError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            StrSimError::DifferentLengthArgs => write!(f, "Differing length arguments provided"),
        }
    }
}

impl std::error::Error for StrSimError {}

pub fn __strsim_generic_hamming<I1, I2, T>(a: I1, b: I2) -> Result<usize, StrSimError>
where
    I1: IntoIterator<Item = T>,
    I2: IntoIterator<Item = T>,
    T: PartialEq,
{
    let x: Vec<T> = a.into_iter().collect();
    let y: Vec<T> = b.into_iter().collect();
    if x.len() != y.len() {
        return Err(StrSimError::DifferentLengthArgs);
    }
    let mut count = 0;
    for i in 0..x.len() {
        if x[i] != y[i] {
            count += 1;
        }
    }
    Ok(count)
}

pub fn __strsim_hamming(a: &str, b: &str) -> Result<usize, StrSimError> {
    let x: Vec<char> = a.chars().collect();
    let y: Vec<char> = b.chars().collect();
    __strsim_generic_hamming(x, y)
}

pub fn __strsim_generic_jaro<T: PartialEq>(a: &[T], b: &[T]) -> f64 {
    let a_len = a.len();
    let b_len = b.len();
    if a_len == 0 && b_len == 0 {
        return 1.0;
    } else if a_len == 0 || b_len == 0 {
        return 0.0;
    }
    let search_range = (std::cmp::max(a_len, b_len) / 2).saturating_sub(1);
    let mut a_flags = vec![false; a_len];
    let mut b_flags = vec![false; b_len];
    let mut matches = 0usize;
    for i in 0..a_len {
        let min_bound = if i > search_range { i - search_range } else { 0 };
        let max_bound = std::cmp::min(b_len, i + search_range + 1);
        for j in min_bound..max_bound {
            if a[i] == b[j] && !b_flags[j] {
                a_flags[i] = true;
                b_flags[j] = true;
                matches += 1;
                break;
            }
        }
    }
    let mut transpositions = 0usize;
    if matches != 0 {
        let mut j = 0;
        for i in 0..a_len {
            if a_flags[i] {
                while !b_flags[j] {
                    j += 1;
                }
                if a[i] != b[j] {
                    transpositions += 1;
                }
                j += 1;
            }
        }
    }
    transpositions /= 2;
    if matches == 0 {
        0.0
    } else {
        ((matches as f64 / a_len as f64)
            + (matches as f64 / b_len as f64)
            + ((matches - transpositions) as f64 / matches as f64))
            / 3.0
    }
}

pub fn __strsim_jaro(a: &str, b: &str) -> f64 {
    let x: Vec<char> = a.chars().collect();
    let y: Vec<char> = b.chars().collect();
    __strsim_generic_jaro(&x, &y)
}

pub fn __strsim_generic_jaro_winkler<T: PartialEq>(a: &[T], b: &[T]) -> f64 {
    let sim = __strsim_generic_jaro(a, b);
    if sim > 0.7 {
        let mut prefix_length = 0;
        while prefix_length < 4
            && prefix_length < a.len()
            && prefix_length < b.len()
            && a[prefix_length] == b[prefix_length]
        {
            prefix_length += 1;
        }
        sim + 0.1 * prefix_length as f64 * (1.0 - sim)
    } else {
        sim
    }
}

pub fn __strsim_jaro_winkler(a: &str, b: &str) -> f64 {
    let x: Vec<char> = a.chars().collect();
    let y: Vec<char> = b.chars().collect();
    __strsim_generic_jaro_winkler(&x, &y)
}

pub fn __strsim_generic_levenshtein<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    let b_len = b.len();
    let mut cache: Vec<usize> = (1..b_len + 1).collect();
    let mut result = b_len;
    for i in 0..a.len() {
        result = i + 1;
        let mut distance_b = i;
        for j in 0..b_len {
            let cost = if a[i] != b[j] { 1 } else { 0 };
            let distance_a = distance_b + cost;
            distance_b = cache[j];
            result = std::cmp::min(result + 1, std::cmp::min(distance_a, distance_b + 1));
            cache[j] = result;
        }
    }
    result
}

pub fn __strsim_levenshtein(a: &str, b: &str) -> usize {
    let x: Vec<char> = a.chars().collect();
    let y: Vec<char> = b.chars().collect();
    __strsim_generic_levenshtein(&x, &y)
}

pub fn __strsim_normalized_levenshtein(a: &str, b: &str) -> f64 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let n = std::cmp::max(a.chars().count(), b.chars().count());
    1.0 - (__strsim_levenshtein(a, b) as f64) / (n as f64)
}

pub fn __strsim_osa_distance(a: &str, b: &str) -> usize {
    let x: Vec<char> = a.chars().collect();
    let y: Vec<char> = b.chars().collect();
    let b_len = y.len();
    let mut prev_two: Vec<usize> = (0..b_len + 1).collect();
    let mut prev: Vec<usize> = (0..b_len + 1).collect();
    let mut curr: Vec<usize> = vec![0; b_len + 1];
    for i in 0..x.len() {
        curr[0] = i + 1;
        for j in 0..b_len {
            let cost = if x[i] != y[j] { 1 } else { 0 };
            let mut d = std::cmp::min(curr[j] + 1, std::cmp::min(prev[j + 1] + 1, prev[j] + cost));
            if i > 0 && j > 0 && x[i] != y[j] && x[i] == y[j - 1] && y[j] == x[i - 1] {
                d = std::cmp::min(d, prev_two[j - 1] + 1);
            }
            curr[j + 1] = d;
        }
        let rotated = prev_two;
        prev_two = prev;
        prev = curr;
        curr = rotated;
    }
    prev[b_len]
}

pub fn __strsim_generic_damerau_levenshtein<T: Eq + std::hash::Hash + Clone>(a: &[T], b: &[T]) -> usize {
    let a_len = a.len();
    let b_len = b.len();
    if a_len == 0 {
        return b_len;
    }
    if b_len == 0 {
        return a_len;
    }
    let width = a_len + 2;
    let mut d = vec![0usize; (a_len + 2) * (b_len + 2)];
    let max_distance = a_len + b_len;
    d[0] = max_distance;
    for i in 0..(a_len + 1) {
        d[i + 1] = max_distance;
        d[width + i + 1] = i;
    }
    for j in 0..(b_len + 1) {
        d[(j + 1) * width] = max_distance;
        d[(j + 1) * width + 1] = j;
    }
    let mut elems: std::collections::HashMap<T, usize> = std::collections::HashMap::new();
    for i in 1..(a_len + 1) {
        let mut db = 0;
        for j in 1..(b_len + 1) {
            let k = match elems.get(&b[j - 1]) {
                Some(&value) => value,
                None => 0,
            };
            let insertion = d[(j + 1) * width + i] + 1;
            let deletion = d[j * width + i + 1] + 1;
            let transposition = d[db * width + k] + (i - k - 1) + 1 + (j - db - 1);
            let mut substitution = d[j * width + i] + 1;
            if a[i - 1] == b[j - 1] {
                db = j;
                substitution -= 1;
            }
            d[(j + 1) * width + i + 1] = std::cmp::min(
                substitution,
                std::cmp::min(insertion, std::cmp::min(deletion, transposition)),
            );
        }
        elems.insert(a[i - 1].clone(), i);
    }
    d[(b_len + 1) * width + a_len + 1]
}

pub fn __strsim_damerau_levenshtein(a: &str, b: &str) -> usize {
    let x: Vec<char> = a.chars().collect();
    let y: Vec<char> = b.chars().collect();
    __strsim_generic_damerau_levenshtein(&x, &y)
}

pub fn __strsim_normalized_damerau_levenshtein(a: &str, b: &str) -> f64 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let n = std::cmp::max(a.chars().count(), b.chars().count());
    1.0 - (__strsim_damerau_levenshtein(a, b) as f64) / (n as f64)
}

pub fn __strsim_sorensen_dice(a: &str, b: &str) -> f64 {
    let a: String = a.chars().filter(|c| !c.is_whitespace()).collect();
    let b: String = b.chars().filter(|c| !c.is_whitespace()).collect();
    if a == b {
        return 1.0;
    }
    // (Byte lengths, as strsim's.)
    if a.len() < 2 || b.len() < 2 {
        return 0.0;
    }
    let x: Vec<char> = a.chars().collect();
    let y: Vec<char> = b.chars().collect();
    let mut a_bigrams: std::collections::HashMap<(char, char), usize> = std::collections::HashMap::new();
    for i in 1..x.len() {
        *a_bigrams.entry((x[i - 1], x[i])).or_insert(0) += 1;
    }
    let mut intersection = 0usize;
    for i in 1..y.len() {
        if let Some(n) = a_bigrams.get_mut(&(y[i - 1], y[i])) {
            if *n > 0 {
                *n -= 1;
                intersection += 1;
            }
        }
    }
    (2 * intersection) as f64 / (a.len() + b.len() - 2) as f64
}

// The bundled `strsim`: every metric on word pairs (ASCII and not), its generic forms over
// slices, `hamming`'s error, and the crate path and glob import forms.
use strsim::{damerau_levenshtein, jaro_winkler, levenshtein, normalized_levenshtein, StrSimError};

fn closest<'a>(word: &str, names: &[&'a str]) -> Option<&'a str> {
    names
        .iter()
        .copied()
        .max_by(|a, b| jaro_winkler(word, a).partial_cmp(&jaro_winkler(word, b)).unwrap())
}

fn main() {
    let pairs = [
        ("kitten", "sitting"),
        ("", ""),
        ("", "abc"),
        ("ab", "bca"),
        ("cheeseburger", "cheese fries"),
        ("Friedrich Nietzsche", "Jean-Paul Sartre"),
        ("levenshtein", "löwenbräu"),
        ("feris", "ferris"),
        ("n00dles", "noodles"),
        ("joesguns", "joes-guns"),
        ("a b c", "abc"),
    ];
    for (a, b) in pairs {
        println!(
            "{a:?} {b:?}: lev {} osa {} dl {} nlev {:.6} ndl {:.6} jaro {:.6} jw {:.6} dice {:.6} ham {:?}",
            levenshtein(a, b),
            strsim::osa_distance(a, b),
            damerau_levenshtein(a, b),
            normalized_levenshtein(a, b),
            strsim::normalized_damerau_levenshtein(a, b),
            strsim::jaro(a, b),
            jaro_winkler(a, b),
            strsim::sorensen_dice(a, b),
            strsim::hamming(a, b),
        );
    }
    println!("{}", strsim::generic_levenshtein(&[1, 2, 3], &[1, 2, 3, 4, 5, 6]));
    println!("{}", strsim::generic_damerau_levenshtein(&[1, 2], &[2, 3, 1]));
    let v = vec!["a", "b", "c"];
    let w = vec!["a", "c", "b"];
    println!("{:.6} {:.6}", strsim::generic_jaro(&v, &w), strsim::generic_jaro_winkler(&v, &w));
    println!("{:?}", strsim::generic_hamming(vec![1, 2, 3], vec![1, 5, 3]));
    match strsim::hamming("hamming", "ham") {
        Err(e @ StrSimError::DifferentLengthArgs) => println!("{} / {:?}", e, e),
        Ok(n) => println!("{}", n),
    }
    let servers = ["n00dles", "foodnstuff", "sigma-cosmetics", "joesguns", "hong-fang-tea"];
    println!("{:?} {:?}", closest("noodles", &servers), closest("joes guns", &servers));
}

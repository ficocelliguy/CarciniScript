// A `char` range kept as a value: `{:?}`, `contains`, `==`, `clone` and iterating.
fn main() { let r = 'a'..'d'; println!("{:?}", r); let s = 'a'..='c'; println!("{:?} {}", s, s.contains(&'b'));
  println!("{} {}", r.contains(&'d'), ('x'..='z').contains(&'y'));
  let v: Vec<char> = r.clone().collect(); println!("{:?} {:?}", v, s.clone().rev().collect::<String>());
  for c in r { print!("{}", c); } println!();
}

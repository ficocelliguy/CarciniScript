use mac::{spanned, tags};

fn main() {
    tags!(@alpha x y; @beta skip z w 3; @gamma 7;);
    spanned!(one two);
}

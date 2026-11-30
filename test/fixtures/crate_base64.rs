// The bundled `base64` (0.22): the `general_purpose` engines and the `prelude`'s names, encoding of
// `&str` / `String` / `&[u8]` / `Vec<u8>`, and decoding with base64's padding and trailing-bit rules
// and its `DecodeError`s (offsets included).
use base64::engine::general_purpose;
use base64::prelude::*;
use base64::{DecodeError, Engine as _};

fn show(r: Result<Vec<u8>, DecodeError>) -> String {
    match r {
        Ok(v) => format!("Ok({:?})", String::from_utf8_lossy(&v)),
        Err(e) => format!("Err({:?} / {})", e, e),
    }
}

fn main() {
    for s in ["", "f", "fo", "foo", "foob", "fooba", "foobar", "\u{ff}\u{fe}>?"] {
        println!(
            "{:?} {} {} {} {}",
            s,
            general_purpose::STANDARD.encode(s),
            general_purpose::STANDARD_NO_PAD.encode(s.as_bytes()),
            general_purpose::URL_SAFE.encode(s.to_string()),
            BASE64_URL_SAFE_NO_PAD.encode(s.as_bytes().to_vec())
        );
    }
    let bytes: Vec<u8> = (0..=255).collect();
    let enc = BASE64_STANDARD.encode(&bytes);
    println!("{}", enc);
    println!("{}", BASE64_STANDARD.decode(&enc).unwrap() == bytes);
    for s in ["Zm9vYmFy", "Zm9vYg==", "Zm9vYg", "Zm9vYh==", "Zm9v\n", "Z", "Zm9=", "Zm=v", "=m9v", "Zm9vY===", "Zm!v", "Zm9vYg=", "Zm-_", "Zm+/"] {
        println!("{:?}: {} | {} | {}", s, show(BASE64_STANDARD.decode(s)), show(general_purpose::STANDARD_NO_PAD.decode(s)), show(general_purpose::URL_SAFE.decode(s.as_bytes())));
    }
    let mut out = String::from("x=");
    general_purpose::STANDARD.encode_string(b"hi", &mut out);
    let mut buf = vec![1u8];
    general_purpose::STANDARD.decode_vec("aGk=", &mut buf).unwrap();
    println!("{} {:?}", out, buf);
    let e: Box<dyn std::error::Error> = Box::new(DecodeError::InvalidPadding);
    println!("{}", e);
}

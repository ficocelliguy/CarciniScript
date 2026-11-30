// (base64 prelude)
// The bundled `base64` crate (0.22): the `general_purpose` engines (`STANDARD`, `STANDARD_NO_PAD`,
// `URL_SAFE`, `URL_SAFE_NO_PAD`, and the `prelude`'s `BASE64_*` names for them) with base64's
// encoding and its decoding rules and errors (padding, trailing bits, the offsets it reports).
// `base64::engine::general_purpose::STANDARD` and the rest are `B64_STANDARD` here, `DecodeError`
// is `B64DecodeError` and `Engine` is `B64Engine` (`bundled::BASE64_RENAMES`).

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum B64DecodeError {
    InvalidByte(usize, u8),
    InvalidLength(usize),
    InvalidLastSymbol(usize, u8),
    InvalidPadding,
}

impl std::fmt::Display for B64DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            B64DecodeError::InvalidByte(index, byte) => {
                write!(f, "Invalid symbol {}, offset {}.", byte, index)
            }
            B64DecodeError::InvalidLength(len) => write!(f, "Invalid input length: {}", len),
            B64DecodeError::InvalidLastSymbol(index, byte) => {
                write!(f, "Invalid last symbol {}, offset {}.", byte, index)
            }
            B64DecodeError::InvalidPadding => write!(f, "Invalid padding"),
        }
    }
}

impl std::error::Error for B64DecodeError {}

/// base64's `Engine` trait (`use base64::Engine as _;`): the methods are the engine's own here.
pub trait B64Engine {}

/// A `GeneralPurpose` engine: the URL-safe alphabet or the standard one, whether encoding pads,
/// and how decoding treats padding (0: indifferent, 1: canonical, 2: none).
#[derive(Clone, Copy, Debug)]
pub struct B64GeneralPurpose {
    url_safe: bool,
    pad: bool,
    decode_padding: u8,
}

impl B64Engine for B64GeneralPurpose {}

pub const B64_STANDARD: B64GeneralPurpose =
    B64GeneralPurpose { url_safe: false, pad: true, decode_padding: 1 };
pub const B64_STANDARD_NO_PAD: B64GeneralPurpose =
    B64GeneralPurpose { url_safe: false, pad: false, decode_padding: 2 };
pub const B64_URL_SAFE: B64GeneralPurpose =
    B64GeneralPurpose { url_safe: true, pad: true, decode_padding: 1 };
pub const B64_URL_SAFE_NO_PAD: B64GeneralPurpose =
    B64GeneralPurpose { url_safe: true, pad: false, decode_padding: 2 };

impl B64GeneralPurpose {
    fn symbol(&self, v: u32) -> char {
        let v = (v & 63) as u8;
        (match v {
            0..=25 => b'A' + v,
            26..=51 => b'a' + (v - 26),
            52..=61 => b'0' + (v - 52),
            62 => {
                if self.url_safe {
                    b'-'
                } else {
                    b'+'
                }
            }
            _ => {
                if self.url_safe {
                    b'_'
                } else {
                    b'/'
                }
            }
        }) as char
    }

    /// The 6-bit value of `b`, or 255 when it isn't in the alphabet.
    fn morsel(&self, b: u8) -> u8 {
        match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' if !self.url_safe => 62,
            b'/' if !self.url_safe => 63,
            b'-' if self.url_safe => 62,
            b'_' if self.url_safe => 63,
            _ => 255,
        }
    }

    pub fn encode<T: AsRef<[u8]>>(&self, input: T) -> String {
        let mut out = String::new();
        self.encode_string(input, &mut out);
        out
    }

    pub fn encode_string<T: AsRef<[u8]>>(&self, input: T, output_buf: &mut String) {
        let bytes: &[u8] = input.as_ref();
        let mut i = 0;
        while i + 3 <= bytes.len() {
            let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8) | (bytes[i + 2] as u32);
            output_buf.push(self.symbol(n >> 18));
            output_buf.push(self.symbol(n >> 12));
            output_buf.push(self.symbol(n >> 6));
            output_buf.push(self.symbol(n));
            i += 3;
        }
        let rem = bytes.len() - i;
        if rem == 2 {
            let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8);
            output_buf.push(self.symbol(n >> 18));
            output_buf.push(self.symbol(n >> 12));
            output_buf.push(self.symbol(n >> 6));
            if self.pad {
                output_buf.push('=');
            }
        } else if rem == 1 {
            let n = (bytes[i] as u32) << 16;
            output_buf.push(self.symbol(n >> 18));
            output_buf.push(self.symbol(n >> 12));
            if self.pad {
                output_buf.push_str("==");
            }
        }
    }

    pub fn decode<T: AsRef<[u8]>>(&self, input: T) -> Result<Vec<u8>, B64DecodeError> {
        let mut out = Vec::new();
        self.decode_vec(input, &mut out)?;
        Ok(out)
    }

    pub fn decode_vec<T: AsRef<[u8]>>(
        &self,
        input: T,
        buffer: &mut Vec<u8>,
    ) -> Result<(), B64DecodeError> {
        let input: &[u8] = input.as_ref();
        let rem = input.len() % 4;
        // (A stray last byte, like a newline, is reported as itself.)
        if rem == 1 {
            let last = input[input.len() - 1];
            if last != b'=' && self.morsel(last) == 255 {
                return Err(B64DecodeError::InvalidByte(input.len() - 1, last));
            }
        }
        // The complete quads but the last, which may be padded.
        let full = if rem == 0 { input.len().saturating_sub(4) } else { input.len() - rem };
        let mut out: Vec<u8> = Vec::new();
        let mut i = 0;
        while i < full {
            let mut n: u32 = 0;
            for k in 0..4 {
                let b = input[i + k];
                let m = self.morsel(b);
                if m == 255 {
                    return Err(B64DecodeError::InvalidByte(i + k, b));
                }
                n = (n << 6) | m as u32;
            }
            out.push((n >> 16) as u8);
            out.push((n >> 8) as u8);
            out.push(n as u8);
            i += 4;
        }
        // The last quad: its symbols, then padding.
        let mut morsels: Vec<u32> = Vec::new();
        let mut pads = 0;
        let mut first_pad = 0;
        let mut last_symbol: u8 = 0;
        for (k, &b) in input[full..].iter().enumerate() {
            if b == b'=' {
                if k < 2 {
                    return Err(B64DecodeError::InvalidByte(full + k, b));
                }
                if pads == 0 {
                    first_pad = k;
                }
                pads += 1;
                continue;
            }
            if pads > 0 {
                return Err(B64DecodeError::InvalidByte(full + first_pad, b'='));
            }
            last_symbol = b;
            let m = self.morsel(b);
            if m == 255 {
                return Err(B64DecodeError::InvalidByte(full + k, b));
            }
            morsels.push(m as u32);
        }
        if !input.is_empty() && morsels.len() < 2 {
            return Err(B64DecodeError::InvalidLength(full + morsels.len()));
        }
        if self.decode_padding == 1 && (pads + morsels.len()) % 4 != 0 {
            return Err(B64DecodeError::InvalidPadding);
        }
        if self.decode_padding == 2 && pads > 0 {
            return Err(B64DecodeError::InvalidPadding);
        }
        let count = morsels.len();
        while morsels.len() < 4 {
            morsels.push(0);
        }
        let n: u32 = (morsels[0] << 26) | (morsels[1] << 20) | (morsels[2] << 14) | (morsels[3] << 8);
        let keep = count * 6 / 8;
        // (Bits past the last whole byte must be zero.)
        let mask: u32 = if keep == 0 { 0xffff_ffff } else { 0xffff_ffff >> (keep * 8) };
        if n & mask != 0 {
            return Err(B64DecodeError::InvalidLastSymbol(full + count - 1, last_symbol));
        }
        for k in 0..keep {
            out.push((n >> (24 - 8 * k)) as u8);
        }
        buffer.extend(out);
        Ok(())
    }
}

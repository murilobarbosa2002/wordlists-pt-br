const BITS_IN_A_LETTER: u32 = 6;
const BITS_IN_A_BYTE: u32 = 8;

pub fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let mut bits = 0_u32;
    let mut pending = 0;
    let letters = text.trim_end_matches(|sign: char| sign == '=' || sign.is_ascii_whitespace());
    for letter in letters.bytes().filter(|byte| !byte.is_ascii_whitespace()) {
        bits = (bits << BITS_IN_A_LETTER) | value_of(letter)?;
        pending += BITS_IN_A_LETTER;
        if pending >= BITS_IN_A_BYTE {
            pending -= BITS_IN_A_BYTE;
            bytes.push(u8::try_from(bits >> pending).ok()?);
            bits &= (1 << pending) - 1;
        }
    }
    (pending < BITS_IN_A_LETTER).then_some(bytes)
}

fn value_of(letter: u8) -> Option<u32> {
    let value = match letter {
        b'A'..=b'Z' => letter - b'A',
        b'a'..=b'z' => letter - b'a' + 26,
        b'0'..=b'9' => letter - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    };
    Some(u32::from(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_examples_of_the_rfc_are_decoded() {
        for (text, expected) in [
            ("", ""),
            ("Zg==", "f"),
            ("Zm8=", "fo"),
            ("Zm9v", "foo"),
            ("Zm9vYg==", "foob"),
            ("Zm9vYmE=", "fooba"),
            ("Zm9vYmFy", "foobar"),
            ("Zm9v\r\nYmFy\n", "foobar"),
            ("Zg", "f"),
        ] {
            assert_eq!(decode_base64(text).unwrap(), expected.as_bytes(), "{text}");
        }
        assert_eq!(decode_base64("+/+/").unwrap(), [0xfb, 0xff, 0xbf]);
    }

    #[test]
    fn a_text_that_is_not_base64_is_refused() {
        for text in ["Zm9v-", "Zm=9v", "Z", "Zm9vY", "ação"] {
            assert_eq!(decode_base64(text), None, "{text}");
        }
    }
}

pub const SAMPLE_LENGTH: usize = 8_000;
const VERSION_OF_BURP: &[u8] = b" burpVersion=\"";
const UTF_8_MARK: [u8; 3] = [0xef, 0xbb, 0xbf];
const UTF_16_LITTLE_ENDIAN_MARK: [u8; 2] = [0xff, 0xfe];
const UTF_16_BIG_ENDIAN_MARK: [u8; 2] = [0xfe, 0xff];

#[must_use]
pub fn decode_file(bytes: &[u8]) -> String {
    let decode_utf_16 = |bytes: &[u8], to_unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|pair| to_unit([pair[0], pair[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    };
    let decode_lines = |bytes: &[u8]| {
        let lines: Vec<String> = bytes
            .split(|byte| *byte == b'\n')
            .map(decode_utf8_or_latin1)
            .collect();
        lines.join("\n")
    };
    if let Some(text) = bytes.strip_prefix(&UTF_16_LITTLE_ENDIAN_MARK) {
        decode_utf_16(text, u16::from_le_bytes)
    } else if let Some(text) = bytes.strip_prefix(&UTF_16_BIG_ENDIAN_MARK) {
        decode_utf_16(text, u16::from_be_bytes)
    } else {
        decode_lines(bytes.strip_prefix(&UTF_8_MARK).unwrap_or(bytes))
    }
}

#[must_use]
pub fn looks_like_text(start: &[u8]) -> bool {
    start.starts_with(&UTF_16_LITTLE_ENDIAN_MARK)
        || start.starts_with(&UTF_16_BIG_ENDIAN_MARK)
        || is_a_history_of_burp(start)
        || !start.iter().take(SAMPLE_LENGTH).any(|byte| *byte == 0)
}

fn is_a_history_of_burp(start: &[u8]) -> bool {
    let without_a_mark = start.strip_prefix(&UTF_8_MARK).unwrap_or(start);
    without_a_mark.trim_ascii_start().starts_with(b"<")
        && start
            .windows(VERSION_OF_BURP.len())
            .any(|bytes| bytes == VERSION_OF_BURP)
}

#[must_use]
pub fn decode_utf8_or_latin1(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes.iter().copied().map(char::from).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_byte_order_mark_chooses_the_encoding_and_leaves_the_text() {
        let utf_16_with = |mark: [u8; 2], to_bytes: fn(u16) -> [u8; 2]| {
            let mut bytes = mark.to_vec();
            bytes.extend("gestão\n".encode_utf16().flat_map(to_bytes));
            bytes
        };
        let mut utf_8 = vec![0xef, 0xbb, 0xbf];
        utf_8.extend("gestão\n".as_bytes());
        for bytes in [
            utf_8,
            utf_16_with([0xff, 0xfe], u16::to_le_bytes),
            utf_16_with([0xfe, 0xff], u16::to_be_bytes),
        ] {
            assert_eq!(decode_file(&bytes), "gestão\n");
        }
    }

    #[test]
    fn without_a_mark_each_line_is_utf_8_or_latin_1() {
        let mut bytes = "gestão\n".as_bytes().to_vec();
        bytes.extend(b"relat\xf3rio\n");
        assert_eq!(decode_file(&bytes), "gestão\nrelatório\n");
        assert_eq!(decode_file(b""), "");
    }

    #[test]
    fn a_zero_byte_tells_a_binary_file_from_a_text() {
        for text in [
            b"".as_slice(),
            b"gest\xc3\xa3o\n",
            b"relat\xf3rio\n",
            b"\xff\xfea\0\n\0",
            b"\xfe\xff\0a\0\n",
        ] {
            assert!(looks_like_text(text), "{text:?}");
        }
        assert!(!looks_like_text(b"PK\x03\x04\0\0"));
        for history in [
            b"<items burpVersion=\"2026.1\">\0".as_slice(),
            b"\xef\xbb\xbf\n<?xml version=\"1.0\"?><issues burpVersion=\"2026.1\">\0",
        ] {
            assert!(looks_like_text(history), "{history:?}");
        }
        assert!(!looks_like_text(
            b"burp.xml\0<items burpVersion=\"2026.1\">"
        ));
        let zero_after = |length: usize| [vec![b'a'; length], vec![0]].concat();
        assert!(!looks_like_text(&zero_after(7_999)));
        assert!(looks_like_text(&zero_after(8_000)));
    }
}

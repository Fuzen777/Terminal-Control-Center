//! Reading a script's text, whatever its encoding, and cutting a description down to its first sentence.

use encoding_rs::{UTF_16BE, UTF_16LE, WINDOWS_1252};

/// The text of a file: UTF-8 with or without a byte-order mark, UTF-16 with one, else Windows-1252, which older
/// batch and registry files on this system are written in.
pub fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(b"\xEF\xBB\xBF") {
        return String::from_utf8_lossy(rest).into_owned();
    }
    if let Some(rest) = bytes.strip_prefix(b"\xFF\xFE") {
        return UTF_16LE.decode_without_bom_handling(rest).0.into_owned();
    }
    if let Some(rest) = bytes.strip_prefix(b"\xFE\xFF") {
        return UTF_16BE.decode_without_bom_handling(rest).0.into_owned();
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => WINDOWS_1252
            .decode_without_bom_handling(bytes)
            .0
            .into_owned(),
    }
}

/// The first sentence of a description: up to the first `. `, or the first line break. A comment line that ends in
/// a colon keeps its line break (`describe::join_comment_lines`), so "Does the following:" ends a sentence too.
pub fn first_sentence(text: &str) -> String {
    let text = text.trim();
    let line = text.lines().next().unwrap_or_default();
    let sentence = match line.find(". ") {
        Some(end) => &line[..=end],
        None => line,
    };
    sentence.trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_utf8_with_or_without_a_byte_order_mark() {
        assert_eq!(decode("café".as_bytes()), "café");
        assert_eq!(decode(b"\xEF\xBB\xBFcaf\xC3\xA9"), "café");
    }

    #[test]
    fn reads_utf16_with_a_byte_order_mark() {
        let little: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain("Ré".encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        assert_eq!(decode(&little), "Ré");
        let big: Vec<u8> = [0xFE, 0xFF]
            .into_iter()
            .chain("Ré".encode_utf16().flat_map(u16::to_be_bytes))
            .collect();
        assert_eq!(decode(&big), "Ré");
    }

    #[test]
    fn reads_anything_else_as_windows_1252() {
        assert_eq!(decode(b"caf\xE9 \x93quoted\x94"), "café “quoted”");
    }

    #[test]
    fn cuts_at_the_first_sentence() {
        assert_eq!(first_sentence("Builds it. Then tests it."), "Builds it.");
        assert_eq!(first_sentence("Builds v1.2 of it"), "Builds v1.2 of it");
        assert_eq!(
            first_sentence("Does the following:\nbuilds, tests"),
            "Does the following:"
        );
        assert_eq!(first_sentence("One paragraph\n\nAnother"), "One paragraph");
        assert_eq!(first_sentence("  "), "");
    }
}

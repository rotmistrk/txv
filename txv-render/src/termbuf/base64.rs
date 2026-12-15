//! Minimal standard base64 decoder for OSC payloads.

/// Value of one base64 digit, or `None` for anything else.
fn digit(b: u8) -> Option<u32> {
    match b {
        b'A'..=b'Z' => Some(u32::from(b - b'A')),
        b'a'..=b'z' => Some(u32::from(b - b'a') + 26),
        b'0'..=b'9' => Some(u32::from(b - b'0') + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// Decode standard base64 (padding optional). `None` when a byte is not valid.
pub(super) fn decode(text: &[u8]) -> Option<Vec<u8>> {
    let trimmed: &[u8] = match text.iter().rposition(|&b| b != b'=') {
        Some(last) => &text[..=last],
        None => return Some(Vec::new()),
    };
    let mut out = Vec::with_capacity(trimmed.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0u32;
    for &b in trimmed {
        let v = digit(b)?;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::decode;

    #[test]
    fn decodes_with_and_without_padding() {
        assert_eq!(decode(b"RmluaXNoZWQ="), Some(b"Finished".to_vec()));
        assert_eq!(decode(b"RmluaXNoZWQ"), Some(b"Finished".to_vec()));
        assert_eq!(decode(b"QQ=="), Some(b"A".to_vec()));
    }

    #[test]
    fn rejects_bad_bytes_and_accepts_empty() {
        assert_eq!(decode(b"!!!"), None);
        assert_eq!(decode(b""), Some(Vec::new()));
    }
}

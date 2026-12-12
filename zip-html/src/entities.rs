//! Character reference decoding for text and attribute values.

/// Decodes the character references this milestone supports.
///
/// Named references `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;` and `&nbsp;`
/// are decoded, as are decimal and hexadecimal numeric references. Unknown or
/// invalid references stay as written.
pub fn decode(text: &str) -> String {
    if !text.contains('&') {
        return text.to_owned();
    }

    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(index) = rest.find('&') {
        out.push_str(&rest[..index]);
        let after = &rest[index..];
        match decode_one(after, &mut out) {
            Some(length) => rest = &after[length..],
            None => {
                out.push('&');
                rest = &after[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Decodes one reference at the start of `text` into `out`.
///
/// Returns the number of bytes consumed.
fn decode_one(text: &str, out: &mut String) -> Option<usize> {
    const NAMED: [(&str, char); 6] = [
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&quot;", '"'),
        ("&apos;", '\''),
        ("&nbsp;", '\u{a0}'),
    ];

    for (reference, value) in NAMED {
        if text.starts_with(reference) {
            out.push(value);
            return Some(reference.len());
        }
    }

    let rest = text.strip_prefix("&#")?;
    let (digits, radix) = match rest.strip_prefix(['x', 'X']) {
        Some(hex) => (hex, 16),
        None => (rest, 10),
    };
    let end = digits.find(';')?;
    let value = u32::from_str_radix(&digits[..end], radix).ok()?;
    let character = char::from_u32(value)?;

    let prefix = text.len() - digits.len();
    out.push(character);
    Some(prefix + end + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_unchanged() {
        assert_eq!(decode("plain"), "plain");
    }

    #[test]
    fn named_references_are_decoded() {
        assert_eq!(decode("a &amp; b &lt;c&gt;"), "a & b <c>");
        assert_eq!(decode("&quot;x&quot;"), "\"x\"");
    }

    #[test]
    fn numeric_references_are_decoded() {
        assert_eq!(decode("&#65;&#x42;"), "AB");
        assert_eq!(decode("caf&#233;"), "café");
    }

    #[test]
    fn unknown_references_stay_as_written() {
        assert_eq!(decode("a &unknown; b"), "a &unknown; b");
        assert_eq!(decode("100% & more"), "100% & more");
        assert_eq!(decode("&#xZZ;"), "&#xZZ;");
    }
}

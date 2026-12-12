//! The HTML tokenizer.

use std::borrow::Cow;

/// One token from the input.
#[derive(Debug, PartialEq, Eq)]
pub enum Token<'a> {
    /// A doctype declaration. The tree builder ignores it.
    Doctype,
    /// A start tag such as `<p class="note">`.
    StartTag {
        /// Lowercased tag name.
        name: Cow<'a, str>,
        /// Lowercased attribute names with raw values.
        attributes: Vec<(Cow<'a, str>, Cow<'a, str>)>,
        /// True for `<br/>`.
        self_closing: bool,
    },
    /// An end tag such as `</p>`.
    EndTag {
        /// Lowercased tag name.
        name: Cow<'a, str>,
    },
    /// A comment. The tree builder ignores it.
    Comment,
    /// Character data, before character reference decoding.
    Text(&'a str),
}

/// Splits HTML into tokens.
///
/// The tokenizer covers text, start and end tags, attributes, comments,
/// doctypes and the raw-text elements `title`, `script` and `style`. It does
/// not implement the full HTML tokenizer state machine.
pub struct Tokenizer<'a> {
    input: &'a str,
    bytes: &'a [u8],
    position: usize,
    raw_text: Option<String>,
}

impl<'a> Tokenizer<'a> {
    /// Creates a tokenizer over `input`.
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            bytes: input.as_bytes(),
            position: 0,
            raw_text: None,
        }
    }

    /// Returns the next token, or `None` at the end of the input.
    pub fn next_token(&mut self) -> Option<Token<'a>> {
        if self.position >= self.bytes.len() {
            return None;
        }
        if self.raw_text.is_some() {
            return self.raw_text_token();
        }
        if self.bytes[self.position] == b'<' {
            Some(self.markup_token())
        } else {
            Some(self.text_token())
        }
    }

    fn text_token(&mut self) -> Token<'a> {
        let start = self.position;
        while self.position < self.bytes.len() && self.bytes[self.position] != b'<' {
            self.position += 1;
        }
        Token::Text(&self.input[start..self.position])
    }

    fn markup_token(&mut self) -> Token<'a> {
        if self.input[self.position..].starts_with("<!--") {
            return self.comment();
        }
        if self.input[self.position..].starts_with("<!") {
            return self.doctype();
        }

        let next = self.bytes.get(self.position + 1).copied();
        if next == Some(b'/') {
            let after_slash = self.bytes.get(self.position + 2).copied();
            if after_slash.is_some_and(|byte| byte.is_ascii_alphabetic()) {
                return self.end_tag();
            }
            return self.single_char_text();
        }
        if next.is_some_and(|byte| byte.is_ascii_alphabetic()) {
            return self.start_tag();
        }
        self.single_char_text()
    }

    /// Emits a lone `<` as text so the input is never lost.
    fn single_char_text(&mut self) -> Token<'a> {
        let start = self.position;
        self.position += 1;
        Token::Text(&self.input[start..self.position])
    }

    fn comment(&mut self) -> Token<'a> {
        self.position += 4;
        match self.input[self.position..].find("-->") {
            Some(end) => self.position += end + 3,
            None => self.position = self.bytes.len(),
        }
        Token::Comment
    }

    fn doctype(&mut self) -> Token<'a> {
        match self.input[self.position..].find('>') {
            Some(end) => self.position += end + 1,
            None => self.position = self.bytes.len(),
        }
        Token::Doctype
    }

    fn end_tag(&mut self) -> Token<'a> {
        self.position += 2;
        let name = self.tag_name();
        while self.position < self.bytes.len() && self.bytes[self.position] != b'>' {
            self.position += 1;
        }
        if self.position < self.bytes.len() {
            self.position += 1;
        }
        Token::EndTag { name }
    }

    fn start_tag(&mut self) -> Token<'a> {
        self.position += 1;
        let name = self.tag_name();
        let mut attributes = Vec::new();
        let mut self_closing = false;

        loop {
            self.skip_whitespace();
            match self.bytes.get(self.position).copied() {
                None => break,
                Some(b'>') => {
                    self.position += 1;
                    break;
                }
                Some(b'/') if self.bytes.get(self.position + 1) == Some(&b'>') => {
                    self.position += 2;
                    self_closing = true;
                    break;
                }
                Some(b'/') => {
                    self.position += 1;
                }
                Some(_) => {
                    let attribute_name = self.attribute_name();
                    if attribute_name.is_empty() {
                        // A stray character; skip it so the loop advances.
                        self.position += 1;
                        continue;
                    }
                    self.skip_whitespace();
                    let mut value = Cow::Borrowed("");
                    if self.bytes.get(self.position) == Some(&b'=') {
                        self.position += 1;
                        self.skip_whitespace();
                        value = self.attribute_value();
                    }
                    attributes.push((attribute_name, value));
                }
            }
        }

        if matches!(name.as_ref(), "title" | "script" | "style") {
            self.raw_text = Some(name.to_string());
        }

        Token::StartTag {
            name,
            attributes,
            self_closing,
        }
    }

    /// Reads the content of a raw-text element up to its end tag.
    fn raw_text_token(&mut self) -> Option<Token<'a>> {
        let name = self.raw_text.clone()?;
        let start = self.position;
        let end_start = self.find_raw_text_end(&name);

        let Some(end_start) = end_start else {
            self.position = self.bytes.len();
            self.raw_text = None;
            if start >= self.bytes.len() {
                return None;
            }
            return Some(Token::Text(&self.input[start..]));
        };

        if end_start > start {
            self.position = end_start;
            return Some(Token::Text(&self.input[start..end_start]));
        }

        self.raw_text = None;
        self.position = end_start;
        Some(self.end_tag())
    }

    /// Finds the byte offset of `</name` in the remaining input.
    fn find_raw_text_end(&self, name: &str) -> Option<usize> {
        let name = name.as_bytes();
        let mut index = self.position;
        while index + 1 < self.bytes.len() {
            if self.bytes[index] == b'<' && self.bytes[index + 1] == b'/' {
                let candidate = &self.bytes[index + 2..];
                if candidate.len() >= name.len()
                    && candidate[..name.len()].eq_ignore_ascii_case(name)
                {
                    return Some(index);
                }
            }
            index += 1;
        }
        None
    }

    fn tag_name(&mut self) -> Cow<'a, str> {
        let start = self.position;
        while self.position < self.bytes.len() && is_name_byte(self.bytes[self.position]) {
            self.position += 1;
        }
        lower(&self.input[start..self.position])
    }

    fn attribute_name(&mut self) -> Cow<'a, str> {
        let start = self.position;
        while self.position < self.bytes.len() {
            let byte = self.bytes[self.position];
            if byte.is_ascii_whitespace() || byte == b'=' || byte == b'>' || byte == b'/' {
                break;
            }
            self.position += 1;
        }
        lower(&self.input[start..self.position])
    }

    fn attribute_value(&mut self) -> Cow<'a, str> {
        let Some(quote) = self.bytes.get(self.position).copied() else {
            return Cow::Borrowed("");
        };

        if quote == b'"' || quote == b'\'' {
            self.position += 1;
            let start = self.position;
            while self.position < self.bytes.len() && self.bytes[self.position] != quote {
                self.position += 1;
            }
            let value = &self.input[start..self.position];
            if self.position < self.bytes.len() {
                self.position += 1;
            }
            return Cow::Borrowed(value);
        }

        let start = self.position;
        while self.position < self.bytes.len() {
            let byte = self.bytes[self.position];
            if byte.is_ascii_whitespace() || byte == b'>' {
                break;
            }
            self.position += 1;
        }
        Cow::Borrowed(&self.input[start..self.position])
    }

    fn skip_whitespace(&mut self) {
        while self
            .bytes
            .get(self.position)
            .is_some_and(|byte| byte.is_ascii_whitespace())
        {
            self.position += 1;
        }
    }
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' || byte == b':'
}

/// Returns `text` unchanged when it has no uppercase ASCII.
fn lower(text: &str) -> Cow<'_, str> {
    if text.bytes().any(|byte| byte.is_ascii_uppercase()) {
        Cow::Owned(text.to_ascii_lowercase())
    } else {
        Cow::Borrowed(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(html: &str) -> Vec<Token<'_>> {
        let mut tokenizer = Tokenizer::new(html);
        let mut tokens = Vec::new();
        while let Some(token) = tokenizer.next_token() {
            tokens.push(token);
        }
        tokens
    }

    #[test]
    fn reads_text_and_tags() {
        let all = tokens("<p>hi</p>");

        assert_eq!(
            all,
            [
                Token::StartTag {
                    name: Cow::Borrowed("p"),
                    attributes: Vec::new(),
                    self_closing: false,
                },
                Token::Text("hi"),
                Token::EndTag {
                    name: Cow::Borrowed("p"),
                },
            ]
        );
    }

    #[test]
    fn lowercases_names_and_reads_attributes() {
        let all = tokens(r#"<DIV Class="a b" data-x='1' disabled>text</DIV>"#);

        let Token::StartTag {
            name,
            attributes,
            self_closing,
        } = &all[0]
        else {
            panic!("expected a start tag");
        };
        assert_eq!(name, "div");
        assert_eq!(
            attributes,
            &[
                (Cow::Borrowed("class"), Cow::Borrowed("a b")),
                (Cow::Borrowed("data-x"), Cow::Borrowed("1")),
                (Cow::Borrowed("disabled"), Cow::Borrowed("")),
            ]
        );
        assert!(!self_closing);
    }

    #[test]
    fn reads_self_closing_tags() {
        let all = tokens("<br/>");

        assert!(matches!(
            all.as_slice(),
            [Token::StartTag {
                self_closing: true,
                ..
            }]
        ));
    }

    #[test]
    fn skips_comments_and_doctypes() {
        let all = tokens("<!doctype html><!-- note --><p>x</p>");

        assert_eq!(
            all,
            [
                Token::Doctype,
                Token::Comment,
                Token::StartTag {
                    name: Cow::Borrowed("p"),
                    attributes: Vec::new(),
                    self_closing: false,
                },
                Token::Text("x"),
                Token::EndTag {
                    name: Cow::Borrowed("p"),
                },
            ]
        );
    }

    #[test]
    fn title_is_raw_text() {
        let all = tokens("<title>a < b</title>");

        assert_eq!(
            all,
            [
                Token::StartTag {
                    name: Cow::Borrowed("title"),
                    attributes: Vec::new(),
                    self_closing: false,
                },
                Token::Text("a < b"),
                Token::EndTag {
                    name: Cow::Borrowed("title"),
                },
            ]
        );
    }

    #[test]
    fn a_lone_angle_bracket_is_text() {
        let all = tokens("1 < 2");

        assert_eq!(
            all,
            [Token::Text("1 "), Token::Text("<"), Token::Text(" 2")]
        );
    }

    #[test]
    fn handles_unterminated_input() {
        let all = tokens("<p class=\"x");

        assert_eq!(
            all,
            [Token::StartTag {
                name: Cow::Borrowed("p"),
                attributes: vec![(Cow::Borrowed("class"), Cow::Borrowed("x"))],
                self_closing: false,
            }]
        );
    }
}

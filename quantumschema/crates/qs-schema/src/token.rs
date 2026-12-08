//! Splits SQL text into tokens, remembering the line of each.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// A bare word: a keyword or an unquoted name. Kept as written.
    Word(String),
    /// A quoted name: `"event"`, `` `event` `` or `[event]`, without quotes.
    Quoted(String),
    Number(String),
    /// A `'string'` literal. Its contents are not needed.
    Text,
    /// A single punctuation character.
    Punct(char),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    /// Lines before this token in the text: 0 for the first line.
    pub line: u32,
}

impl Token {
    /// True for a bare word equal to `keyword`, ignoring case.
    pub fn is_word(&self, keyword: &str) -> bool {
        matches!(&self.kind, TokenKind::Word(w) if w.eq_ignore_ascii_case(keyword))
    }

    pub fn is_punct(&self, c: char) -> bool {
        self.kind == TokenKind::Punct(c)
    }

    /// The token as a name: a bare word folded to lower case, as SQL does,
    /// or a quoted name as written.
    pub fn name(&self) -> Option<String> {
        match &self.kind {
            TokenKind::Word(w) => Some(w.to_ascii_lowercase()),
            TokenKind::Quoted(q) => Some(q.clone()),
            _ => None,
        }
    }
}

/// Tokenises `text`. Comments are dropped. Never fails: characters that
/// mean nothing to this reader become punctuation.
pub fn tokenize(text: &str) -> Vec<Token> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut line = 0u32;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else if c == '-' && next == Some('-') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            i += 2;
            while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                line += u32::from(chars[i] == '\n');
                i += 1;
            }
            i += 2;
        } else if c == '\'' || c == '"' || c == '`' || c == '[' {
            let close = if c == '[' { ']' } else { c };
            let start_line = line;
            let mut content = String::new();
            i += 1;
            while i < chars.len() {
                if chars[i] == close {
                    // A doubled quote is an escaped quote.
                    if close != ']' && chars.get(i + 1) == Some(&close) {
                        content.push(close);
                        i += 2;
                        continue;
                    }
                    break;
                }
                line += u32::from(chars[i] == '\n');
                content.push(chars[i]);
                i += 1;
            }
            i += 1;
            let kind = if c == '\'' {
                TokenKind::Text
            } else {
                TokenKind::Quoted(content)
            };
            tokens.push(Token {
                kind,
                line: start_line,
            });
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '.') {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Number(chars[start..i].iter().collect()),
                line,
            });
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '$')
            {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Word(chars[start..i].iter().collect()),
                line,
            });
        } else {
            tokens.push(Token {
                kind: TokenKind::Punct(c),
                line,
            });
            i += 1;
        }
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<TokenKind> {
        tokenize(text).into_iter().map(|t| t.kind).collect()
    }

    fn word(w: &str) -> TokenKind {
        TokenKind::Word(w.to_string())
    }

    #[test]
    fn words_numbers_and_punctuation() {
        assert_eq!(
            kinds("pubkey varchar(64),"),
            [
                word("pubkey"),
                word("varchar"),
                TokenKind::Punct('('),
                TokenKind::Number("64".into()),
                TokenKind::Punct(')'),
                TokenKind::Punct(',')
            ]
        );
    }

    #[test]
    fn quoted_names_in_three_dialects() {
        assert_eq!(
            kinds("\"event\" `tag` [user name]"),
            [
                TokenKind::Quoted("event".into()),
                TokenKind::Quoted("tag".into()),
                TokenKind::Quoted("user name".into())
            ]
        );
    }

    #[test]
    fn comments_are_dropped_and_lines_still_counted() {
        let tokens = tokenize("-- Create account table\nCREATE /* a\nb */ TABLE x");
        let found: Vec<(String, u32)> =
            tokens.iter().map(|t| (t.name().unwrap(), t.line)).collect();
        assert_eq!(
            found,
            [
                ("create".to_string(), 1),
                ("table".to_string(), 2),
                ("x".to_string(), 2)
            ]
        );
    }

    #[test]
    fn strings_hide_their_contents() {
        assert_eq!(
            kinds("DEFAULT 'it''s; (not) sql' ,"),
            [word("DEFAULT"), TokenKind::Text, TokenKind::Punct(',')]
        );
    }

    #[test]
    fn names_fold_to_lower_case_unless_quoted() {
        let tokens = tokenize("PubKey \"PubKey\"");
        assert_eq!(tokens[0].name().as_deref(), Some("pubkey"));
        assert_eq!(tokens[1].name().as_deref(), Some("PubKey"));
        assert!(tokens[0].is_word("PUBKEY"));
        assert!(!tokens[1].is_word("pubkey"));
    }

    #[test]
    fn unterminated_input_does_not_panic() {
        tokenize("CREATE TABLE \"unfinished");
        tokenize("/* never closed");
        tokenize("'");
    }
}

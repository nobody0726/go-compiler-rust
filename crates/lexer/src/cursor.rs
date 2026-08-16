//! Character iterator with lookahead support for lexical scanning.

use std::str::CharIndices;

/// Character iterator with lookahead for lexical scanning
pub(crate) struct Cursor<'src> {
    source: &'src str,
    chars: CharIndices<'src>,
    current: Option<(usize, char)>,
    eof_pos: usize,
}

impl<'src> Cursor<'src> {
    /// Create a new cursor for the given source
    pub(crate) fn new(source: &'src str) -> Self {
        let mut chars = source.char_indices();
        let current = chars.next();
        let eof_pos = source.len();

        Self {
            source,
            chars,
            current,
            eof_pos,
        }
    }

    /// Get the current character without advancing
    pub(crate) fn current(&self) -> Option<char> {
        self.current.map(|(_, ch)| ch)
    }

    /// Get the current byte position
    pub(crate) fn pos(&self) -> usize {
        self.current.map(|(pos, _)| pos).unwrap_or(self.eof_pos)
    }

    /// Advance to the next character and return the previous one
    pub(crate) fn bump(&mut self) -> Option<char> {
        let ch = self.current.map(|(_, ch)| ch);
        self.current = self.chars.next();
        ch
    }

    /// Peek at the next character without advancing
    pub(crate) fn peek(&self) -> Option<char> {
        let mut clone = self.chars.clone();
        clone.next().map(|(_, ch)| ch)
    }

    /// Peek at the nth next character (0-indexed from next position)
    #[allow(dead_code)] // Reserved for future use
    pub(crate) fn peek_nth(&self, n: usize) -> Option<char> {
        let mut clone = self.chars.clone();
        for _ in 0..n {
            clone.next()?;
        }
        clone.next().map(|(_, ch)| ch)
    }

    /// Check if we've reached the end of the source
    pub(crate) fn is_eof(&self) -> bool {
        self.current.is_none()
    }

    /// Get a slice of the source between byte positions
    pub(crate) fn source_slice(&self, start: usize, end: usize) -> &'src str {
        &self.source[start..end]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cursor_basic_iteration() {
        let source = "abc";
        let mut cursor = Cursor::new(source);

        assert_eq!(cursor.current(), Some('a'));
        assert_eq!(cursor.pos(), 0);

        assert_eq!(cursor.bump(), Some('a'));
        assert_eq!(cursor.current(), Some('b'));
        assert_eq!(cursor.pos(), 1);

        assert_eq!(cursor.bump(), Some('b'));
        assert_eq!(cursor.current(), Some('c'));

        assert_eq!(cursor.bump(), Some('c'));
        assert_eq!(cursor.current(), None);
        assert!(cursor.is_eof());
    }

    #[test]
    fn test_cursor_peek() {
        let source = "abc";
        let cursor = Cursor::new(source);

        assert_eq!(cursor.current(), Some('a'));
        assert_eq!(cursor.peek(), Some('b'));
        assert_eq!(cursor.peek_nth(1), Some('c'));
        assert_eq!(cursor.peek_nth(2), None);
        // Position unchanged
        assert_eq!(cursor.pos(), 0);
    }

    #[test]
    fn test_cursor_utf8() {
        let source = "Hello 世界";
        let mut cursor = Cursor::new(source);

        // 'H' at byte 0
        assert_eq!(cursor.current(), Some('H'));
        assert_eq!(cursor.pos(), 0);

        // Skip to space
        for _ in 0..5 {
            cursor.bump();
        }
        assert_eq!(cursor.current(), Some(' '));
        assert_eq!(cursor.pos(), 5);

        // '世' at byte 6 (multibyte character)
        cursor.bump();
        assert_eq!(cursor.current(), Some('世'));
        assert_eq!(cursor.pos(), 6);

        // '界' at byte 9
        cursor.bump();
        assert_eq!(cursor.current(), Some('界'));
        assert_eq!(cursor.pos(), 9);
    }

    #[test]
    fn test_cursor_source_slice() {
        let source = "hello";
        let cursor = Cursor::new(source);

        assert_eq!(cursor.source_slice(0, 5), "hello");
        assert_eq!(cursor.source_slice(1, 4), "ell");
    }

    #[test]
    fn test_cursor_empty_source() {
        let source = "";
        let cursor = Cursor::new(source);

        assert_eq!(cursor.current(), None);
        assert!(cursor.is_eof());
        assert_eq!(cursor.pos(), 0);
    }
}

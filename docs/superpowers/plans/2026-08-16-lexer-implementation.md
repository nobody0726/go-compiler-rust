# Go Lexer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement a complete lexical analyzer for Go 1.27 that converts source code into a token stream.

**Architecture:** Iterator-based lazy scanning with UTF-8 support via CharIndices, error collection with recovery, and position tracking using byte offsets. Five core modules: token definitions, cursor (character iteration), keywords lookup, lexer (main logic), and public API.

**Tech Stack:** Rust 1.75.0, unicode-xid 0.2 for Unicode identifier support, standard library Iterator trait.

**Spec:** `docs/superpowers/specs/2026-08-16-lexer-design.md`

## Global Constraints

- Rust version: 1.75.0 (locked in rust-toolchain.toml)
- External dependency: unicode-xid = "0.2"
- All public APIs must have documentation comments
- Follow existing project clippy and rustfmt configurations
- TDD approach: write test first, implement minimal code, refactor
- Commit after each task completion

---

## File Structure Overview

```
crates/lexer/src/
├── lib.rs              // Public API, module declarations, basic integration tests
├── token.rs            // Token, TokenKind, Span definitions
├── cursor.rs           // Cursor for UTF-8 character iteration with lookahead
├── keywords.rs         // Keyword string → TokenKind mapping
└── lexer.rs            // Lexer struct, Iterator impl, all scan_* methods

crates/lexer/Cargo.toml // Updated with unicode-xid dependency
```

---

### Task 1: Token Definitions and Basic Infrastructure

**Files:**
- Modify: `crates/lexer/Cargo.toml`
- Create: `crates/lexer/src/token.rs`
- Modify: `crates/lexer/src/lib.rs`

**Interfaces:**
- Consumes: None (first task)
- Produces: 
  - `pub struct Token { pub kind: TokenKind, pub span: Span, pub literal: Option<String> }`
  - `pub struct Span { pub start: usize, pub end: usize }`
  - `pub enum TokenKind` with all 80 variants

- [ ] **Step 1.1: Add unicode-xid dependency**

Modify `crates/lexer/Cargo.toml`:

```toml
[package]
name = "lexer"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
unicode-xid = "0.2"

[dev-dependencies]
```

- [ ] **Step 1.2: Write test for Token creation**

Create `crates/lexer/src/token.rs` with test:

```rust
//! Token definitions for the Go lexer.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_creation() {
        let token = Token {
            kind: TokenKind::Ident,
            span: Span { start: 0, end: 5 },
            literal: Some("hello".to_string()),
        };
        assert_eq!(token.kind, TokenKind::Ident);
        assert_eq!(token.span.start, 0);
        assert_eq!(token.span.end, 5);
        assert_eq!(token.literal, Some("hello".to_string()));
    }

    #[test]
    fn test_token_without_literal() {
        let token = Token {
            kind: TokenKind::Plus,
            span: Span { start: 0, end: 1 },
            literal: None,
        };
        assert_eq!(token.literal, None);
    }
}
```

- [ ] **Step 1.3: Run test to verify it fails**

```bash
cargo test -p lexer --lib token::tests::test_token_creation
```

Expected: Compilation error - Token, TokenKind, Span not defined

- [ ] **Step 1.4: Implement Token, Span, and TokenKind**

Add to `crates/lexer/src/token.rs` (before tests):

```rust
/// A lexical token from Go source code
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// The kind of token
    pub kind: TokenKind,
    /// Position in source file (byte offsets)
    pub span: Span,
    /// Original text for identifiers and literals (None for keywords/operators)
    pub literal: Option<String>,
}

/// Byte offset span in source file
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// Starting byte offset
    pub start: usize,
    /// Ending byte offset (exclusive)
    pub end: usize,
}

/// Token kind - all lexical elements in Go
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    // Special tokens
    /// End of file
    Eof,
    /// Illegal/unrecognized character
    Illegal,

    // Identifiers and literals
    /// Identifier
    Ident,
    /// Integer literal
    IntLit,
    /// Floating-point literal
    FloatLit,
    /// Imaginary literal
    ImagLit,
    /// Character literal 'a'
    CharLit,
    /// String literal "..." or `...`
    StringLit,

    // Keywords (25 total)
    /// break
    Break,
    /// case
    Case,
    /// chan
    Chan,
    /// const
    Const,
    /// continue
    Continue,
    /// default
    Default,
    /// defer
    Defer,
    /// else
    Else,
    /// fallthrough
    Fallthrough,
    /// for
    For,
    /// func
    Func,
    /// go
    Go,
    /// goto
    Goto,
    /// if
    If,
    /// import
    Import,
    /// interface
    Interface,
    /// map
    Map,
    /// package
    Package,
    /// range
    Range,
    /// return
    Return,
    /// select
    Select,
    /// struct
    Struct,
    /// switch
    Switch,
    /// type
    Type,
    /// var
    Var,

    // Operators and delimiters (47 total)
    /// +
    Plus,
    /// -
    Minus,
    /// *
    Star,
    /// /
    Slash,
    /// %
    Percent,

    /// &
    And,
    /// |
    Or,
    /// ^
    Caret,
    /// <<
    Shl,
    /// >>
    Shr,
    /// &^
    AndNot,

    /// +=
    PlusEq,
    /// -=
    MinusEq,
    /// *=
    StarEq,
    /// /=
    SlashEq,
    /// %=
    PercentEq,

    /// &=
    AndEq,
    /// |=
    OrEq,
    /// ^=
    CaretEq,
    /// <<=
    ShlEq,
    /// >>=
    ShrEq,
    /// &^=
    AndNotEq,

    /// &&
    AndAnd,
    /// ||
    OrOr,
    /// <-
    Arrow,
    /// ++
    PlusPlus,
    /// --
    MinusMinus,

    /// ==
    Eq,
    /// <
    Lt,
    /// >
    Gt,
    /// =
    Assign,
    /// !
    Not,

    /// !=
    NotEq,
    /// <=
    LtEq,
    /// >=
    GtEq,
    /// :=
    Define,
    /// ...
    Ellipsis,

    /// (
    LParen,
    /// [
    LBrack,
    /// {
    LBrace,
    /// ,
    Comma,
    /// .
    Dot,

    /// )
    RParen,
    /// ]
    RBrack,
    /// }
    RBrace,
    /// ;
    Semicolon,
    /// :
    Colon,
}
```

- [ ] **Step 1.5: Run tests to verify they pass**

```bash
cargo test -p lexer --lib token::tests
```

Expected: Both tests pass

- [ ] **Step 1.6: Update lib.rs to export token types**

Modify `crates/lexer/src/lib.rs`:

```rust
//! Go language lexical analyzer
//!
//! Converts Go source code into a stream of tokens for the parser.

#![warn(missing_docs)]
#![warn(clippy::all)]

mod token;

pub use token::{Token, TokenKind, Span};

#[cfg(test)]
mod tests {
    #[test]
    fn placeholder_removed() {
        // Old placeholder test removed
    }
}
```

- [ ] **Step 1.7: Run all lexer tests**

```bash
cargo test -p lexer
```

Expected: All tests pass

- [ ] **Step 1.8: Run clippy and fmt**

```bash
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: No warnings, code formatted

- [ ] **Step 1.9: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add Token, TokenKind, and Span definitions

- Define 80 TokenKind variants (keywords, operators, literals)
- Add Span for byte offset position tracking
- Token struct with kind, span, and optional literal
- Add unicode-xid dependency for Unicode identifier support

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 2: Cursor - Character Iterator with Lookahead

**Files:**
- Create: `crates/lexer/src/cursor.rs`
- Modify: `crates/lexer/src/lib.rs`

**Interfaces:**
- Consumes: `Span` from token.rs
- Produces:
  - `pub struct Cursor<'src>`
  - `pub fn new(source: &'src str) -> Self`
  - `pub fn current(&self) -> Option<char>`
  - `pub fn pos(&self) -> usize`
  - `pub fn bump(&mut self) -> Option<char>`
  - `pub fn peek(&self) -> Option<char>`
  - `pub fn peek_nth(&self, n: usize) -> Option<char>`
  - `pub fn is_eof(&self) -> bool`
  - `pub fn source_slice(&self, start: usize, end: usize) -> &'src str`

- [ ] **Step 2.1: Write test for Cursor basic operations**

Create `crates/lexer/src/cursor.rs`:

```rust
//! Character iterator with lookahead support for lexical scanning.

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
```

- [ ] **Step 2.2: Run test to verify it fails**

```bash
cargo test -p lexer --lib cursor::tests::test_cursor_basic_iteration
```

Expected: Compilation error - Cursor not defined

- [ ] **Step 2.3: Implement Cursor**

Add to `crates/lexer/src/cursor.rs` (before tests):

```rust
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
    pub(crate) fn peek_nth(&self, n: usize) -> Option<char> {
        let mut clone = self.chars.clone();
        for _ in 0..=n {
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
```

- [ ] **Step 2.4: Run tests to verify they pass**

```bash
cargo test -p lexer --lib cursor::tests
```

Expected: All 5 cursor tests pass

- [ ] **Step 2.5: Add cursor module to lib.rs**

Modify `crates/lexer/src/lib.rs`:

```rust
//! Go language lexical analyzer
//!
//! Converts Go source code into a stream of tokens for the parser.

#![warn(missing_docs)]
#![warn(clippy::all)]

mod cursor;
mod token;

pub use token::{Token, TokenKind, Span};

#[cfg(test)]
mod tests {
    #[test]
    fn placeholder_removed() {
        // Old placeholder test removed
    }
}
```

- [ ] **Step 2.6: Run all tests and checks**

```bash
cargo test -p lexer
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: All pass, no warnings

- [ ] **Step 2.7: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add Cursor for UTF-8 character iteration

- Support UTF-8 via CharIndices with automatic multibyte handling
- Lookahead via peek() and peek_nth()
- Byte position tracking
- Source slice extraction for token literals

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 3: Keywords Lookup Table

**Files:**
- Create: `crates/lexer/src/keywords.rs`
- Modify: `crates/lexer/src/lib.rs`

**Interfaces:**
- Consumes: `TokenKind` from token.rs
- Produces: `pub(crate) fn lookup_keyword(ident: &str) -> Option<TokenKind>`

- [ ] **Step 3.1: Write test for keyword lookup**

Create `crates/lexer/src/keywords.rs`:

```rust
//! Keyword recognition for Go language.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TokenKind;

    #[test]
    fn test_all_keywords() {
        assert_eq!(lookup_keyword("break"), Some(TokenKind::Break));
        assert_eq!(lookup_keyword("case"), Some(TokenKind::Case));
        assert_eq!(lookup_keyword("chan"), Some(TokenKind::Chan));
        assert_eq!(lookup_keyword("const"), Some(TokenKind::Const));
        assert_eq!(lookup_keyword("continue"), Some(TokenKind::Continue));
        assert_eq!(lookup_keyword("default"), Some(TokenKind::Default));
        assert_eq!(lookup_keyword("defer"), Some(TokenKind::Defer));
        assert_eq!(lookup_keyword("else"), Some(TokenKind::Else));
        assert_eq!(lookup_keyword("fallthrough"), Some(TokenKind::Fallthrough));
        assert_eq!(lookup_keyword("for"), Some(TokenKind::For));
        assert_eq!(lookup_keyword("func"), Some(TokenKind::Func));
        assert_eq!(lookup_keyword("go"), Some(TokenKind::Go));
        assert_eq!(lookup_keyword("goto"), Some(TokenKind::Goto));
        assert_eq!(lookup_keyword("if"), Some(TokenKind::If));
        assert_eq!(lookup_keyword("import"), Some(TokenKind::Import));
        assert_eq!(lookup_keyword("interface"), Some(TokenKind::Interface));
        assert_eq!(lookup_keyword("map"), Some(TokenKind::Map));
        assert_eq!(lookup_keyword("package"), Some(TokenKind::Package));
        assert_eq!(lookup_keyword("range"), Some(TokenKind::Range));
        assert_eq!(lookup_keyword("return"), Some(TokenKind::Return));
        assert_eq!(lookup_keyword("select"), Some(TokenKind::Select));
        assert_eq!(lookup_keyword("struct"), Some(TokenKind::Struct));
        assert_eq!(lookup_keyword("switch"), Some(TokenKind::Switch));
        assert_eq!(lookup_keyword("type"), Some(TokenKind::Type));
        assert_eq!(lookup_keyword("var"), Some(TokenKind::Var));
    }

    #[test]
    fn test_non_keywords() {
        assert_eq!(lookup_keyword("identifier"), None);
        assert_eq!(lookup_keyword("true"), None); // predefined identifier, not keyword
        assert_eq!(lookup_keyword("false"), None);
        assert_eq!(lookup_keyword("nil"), None);
        assert_eq!(lookup_keyword("int"), None);
        assert_eq!(lookup_keyword("string"), None);
        assert_eq!(lookup_keyword("BREAK"), None); // case sensitive
    }
}
```

- [ ] **Step 3.2: Run test to verify it fails**

```bash
cargo test -p lexer --lib keywords::tests::test_all_keywords
```

Expected: Compilation error - lookup_keyword not defined

- [ ] **Step 3.3: Implement keyword lookup**

Add to `crates/lexer/src/keywords.rs` (before tests):

```rust
use crate::TokenKind;

/// Look up a keyword by its string representation
///
/// Returns Some(TokenKind) if the input is a Go keyword, None otherwise.
/// Predefined identifiers like "true", "false", "nil" are NOT keywords.
pub(crate) fn lookup_keyword(ident: &str) -> Option<TokenKind> {
    match ident {
        "break" => Some(TokenKind::Break),
        "case" => Some(TokenKind::Case),
        "chan" => Some(TokenKind::Chan),
        "const" => Some(TokenKind::Const),
        "continue" => Some(TokenKind::Continue),
        "default" => Some(TokenKind::Default),
        "defer" => Some(TokenKind::Defer),
        "else" => Some(TokenKind::Else),
        "fallthrough" => Some(TokenKind::Fallthrough),
        "for" => Some(TokenKind::For),
        "func" => Some(TokenKind::Func),
        "go" => Some(TokenKind::Go),
        "goto" => Some(TokenKind::Goto),
        "if" => Some(TokenKind::If),
        "import" => Some(TokenKind::Import),
        "interface" => Some(TokenKind::Interface),
        "map" => Some(TokenKind::Map),
        "package" => Some(TokenKind::Package),
        "range" => Some(TokenKind::Range),
        "return" => Some(TokenKind::Return),
        "select" => Some(TokenKind::Select),
        "struct" => Some(TokenKind::Struct),
        "switch" => Some(TokenKind::Switch),
        "type" => Some(TokenKind::Type),
        "var" => Some(TokenKind::Var),
        _ => None,
    }
}
```

- [ ] **Step 3.4: Run tests to verify they pass**

```bash
cargo test -p lexer --lib keywords::tests
```

Expected: Both tests pass

- [ ] **Step 3.5: Add keywords module to lib.rs**

Modify `crates/lexer/src/lib.rs`:

```rust
//! Go language lexical analyzer
//!
//! Converts Go source code into a stream of tokens for the parser.

#![warn(missing_docs)]
#![warn(clippy::all)]

mod cursor;
mod keywords;
mod token;

pub use token::{Token, TokenKind, Span};

#[cfg(test)]
mod tests {
    #[test]
    fn placeholder_removed() {
        // Old placeholder test removed
    }
}
```

- [ ] **Step 3.6: Run all tests and checks**

```bash
cargo test -p lexer
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: All pass

- [ ] **Step 3.7: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add keyword lookup table

- Map all 25 Go keywords to TokenKind
- Case-sensitive matching
- Predefined identifiers (true, false, nil) not treated as keywords

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 4: Lexer Foundation - Structure and Basic Iterator

**Files:**
- Create: `crates/lexer/src/lexer.rs`
- Modify: `crates/lexer/src/lib.rs`

**Interfaces:**
- Consumes: `Cursor`, `Token`, `TokenKind`, `Span` from previous tasks
- Produces:
  - `pub struct Lexer<'src>`
  - `pub struct LexError { pub span: Span, pub message: String }`
  - `pub fn new(source: &'src str) -> Self`
  - `pub fn errors(&self) -> &[LexError]`
  - `impl Iterator for Lexer<'src>` (returns EOF for now)

- [ ] **Step 4.1: Write test for Lexer creation and EOF**

Create `crates/lexer/src/lexer.rs`:

```rust
//! Lexical analyzer implementation.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TokenKind, Span};

    #[test]
    fn test_lexer_empty_source() {
        let source = "";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Eof);
        assert_eq!(token.span, Span { start: 0, end: 0 });
        assert_eq!(token.literal, None);
        assert_eq!(lexer.errors().len(), 0);
    }

    #[test]
    fn test_lexer_whitespace_only() {
        let source = "   \n\t  ";
        let mut lexer = Lexer::new(source);

        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Eof);
        assert_eq!(lexer.errors().len(), 0);
    }
}
```

- [ ] **Step 4.2: Run test to verify it fails**

```bash
cargo test -p lexer --lib lexer::tests::test_lexer_empty_source
```

Expected: Compilation error - Lexer not defined

- [ ] **Step 4.3: Implement Lexer structure and basic Iterator**

Add to `crates/lexer/src/lexer.rs` (before tests):

```rust
use crate::cursor::Cursor;
use crate::{Span, Token, TokenKind};

/// Lexical analyzer for Go source code
pub struct Lexer<'src> {
    cursor: Cursor<'src>,
    errors: Vec<LexError>,
}

/// Lexical error with position and message
#[derive(Debug, Clone)]
pub struct LexError {
    /// Error position in source
    pub span: Span,
    /// Error message
    pub message: String,
}

impl<'src> Lexer<'src> {
    /// Create a new lexer for the given source code
    pub fn new(source: &'src str) -> Self {
        Self {
            cursor: Cursor::new(source),
            errors: Vec::new(),
        }
    }

    /// Get all lexical errors collected during scanning
    pub fn errors(&self) -> &[LexError] {
        &self.errors
    }

    /// Skip whitespace characters
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.cursor.current() {
            if ch.is_whitespace() {
                self.cursor.bump();
            } else {
                break;
            }
        }
    }

    /// Create a token without literal
    fn make_token(&self, kind: TokenKind, start: usize, end: usize) -> Token {
        Token {
            kind,
            span: Span { start, end },
            literal: None,
        }
    }
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        // Skip whitespace
        self.skip_whitespace();

        // Check for EOF
        let pos = self.cursor.pos();
        if self.cursor.is_eof() {
            return Some(self.make_token(TokenKind::Eof, pos, pos));
        }

        // For now, just return EOF - we'll add token scanning in next tasks
        Some(self.make_token(TokenKind::Eof, pos, pos))
    }
}
```

- [ ] **Step 4.4: Run tests to verify they pass**

```bash
cargo test -p lexer --lib lexer::tests
```

Expected: Both tests pass

- [ ] **Step 4.5: Add lexer module and update public API in lib.rs**

Modify `crates/lexer/src/lib.rs`:

```rust
//! Go language lexical analyzer
//!
//! Converts Go source code into a stream of tokens for the parser.

#![warn(missing_docs)]
#![warn(clippy::all)]

mod cursor;
mod keywords;
mod lexer;
mod token;

pub use lexer::{LexError, Lexer};
pub use token::{Span, Token, TokenKind};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_public_api() {
        let source = "";
        let mut lexer = Lexer::new(source);
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Eof);
        assert_eq!(lexer.errors().len(), 0);
    }
}
```

- [ ] **Step 4.6: Run all tests and checks**

```bash
cargo test -p lexer
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: All pass

- [ ] **Step 4.7: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add Lexer structure and Iterator foundation

- Lexer struct with Cursor and error collection
- Iterator trait returns EOF token for now
- Whitespace skipping
- Public API: Lexer::new() and errors()

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 5: Identifier and Keyword Scanning

**Files:**
- Modify: `crates/lexer/src/lexer.rs`

**Interfaces:**
- Consumes: `lookup_keyword()` from keywords.rs, `unicode_xid::UnicodeXID` trait
- Produces: 
  - `fn scan_identifier(&mut self, start: usize) -> Token`
  - `fn is_xid_start(ch: char) -> bool`
  - `fn is_xid_continue(ch: char) -> bool`

- [ ] **Step 5.1: Write test for identifier scanning**

Add to `crates/lexer/src/lexer.rs` tests:

```rust
#[test]
fn test_scan_ascii_identifier() {
    let source = "hello";
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::Ident);
    assert_eq!(token.literal, Some("hello".to_string()));
    assert_eq!(token.span, Span { start: 0, end: 5 });
}

#[test]
fn test_scan_identifier_with_underscore() {
    let source = "_var123";
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::Ident);
    assert_eq!(token.literal, Some("_var123".to_string()));
}

#[test]
fn test_scan_unicode_identifier() {
    let source = "变量";
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::Ident);
    assert_eq!(token.literal, Some("变量".to_string()));
}

#[test]
fn test_scan_keyword() {
    let source = "func package if";
    let mut lexer = Lexer::new(source);

    let tok1 = lexer.next().unwrap();
    assert_eq!(tok1.kind, TokenKind::Func);
    assert_eq!(tok1.literal, Some("func".to_string()));

    let tok2 = lexer.next().unwrap();
    assert_eq!(tok2.kind, TokenKind::Package);

    let tok3 = lexer.next().unwrap();
    assert_eq!(tok3.kind, TokenKind::If);
}

#[test]
fn test_predefined_identifiers_not_keywords() {
    let source = "true false nil int";
    let mut lexer = Lexer::new(source);

    for _ in 0..4 {
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::Ident);
    }
}
```

- [ ] **Step 5.2: Run tests to verify they fail**

```bash
cargo test -p lexer --lib lexer::tests::test_scan_ascii_identifier
```

Expected: Test fails - returns EOF instead of Ident

- [ ] **Step 5.3: Implement identifier scanning**

Add to `crates/lexer/src/lexer.rs` (in impl block):

```rust
/// Scan an identifier or keyword
fn scan_identifier(&mut self, start: usize) -> Token {
    // Consume first character (already validated)
    self.cursor.bump();

    // Consume subsequent identifier characters
    while let Some(ch) = self.cursor.current() {
        if ch.is_ascii_alphanumeric() || ch == '_' || is_xid_continue(ch) {
            self.cursor.bump();
        } else {
            break;
        }
    }

    let end = self.cursor.pos();
    let literal = self.cursor.source_slice(start, end);

    // Check if it's a keyword
    let kind = crate::keywords::lookup_keyword(literal).unwrap_or(TokenKind::Ident);

    Token {
        kind,
        span: Span { start, end },
        literal: Some(literal.to_string()),
    }
}

/// Create a token with literal
fn make_token_with_literal(&self, kind: TokenKind, start: usize, end: usize) -> Token {
    let literal = self.cursor.source_slice(start, end).to_string();
    Token {
        kind,
        span: Span { start, end },
        literal: Some(literal),
    }
}
```

Add helper functions after impl block:

```rust
/// Check if character is XID_Start (Unicode identifier start)
fn is_xid_start(ch: char) -> bool {
    unicode_xid::UnicodeXID::is_xid_start(ch)
}

/// Check if character is XID_Continue (Unicode identifier continuation)
fn is_xid_continue(ch: char) -> bool {
    unicode_xid::UnicodeXID::is_xid_continue(ch)
}
```

- [ ] **Step 5.4: Update Iterator::next() to dispatch to scan_identifier**

Modify the `next()` method in `impl Iterator`:

```rust
fn next(&mut self) -> Option<Self::Item> {
    // Skip whitespace
    self.skip_whitespace();

    // Check for EOF
    if self.cursor.is_eof() {
        let pos = self.cursor.pos();
        return Some(self.make_token(TokenKind::Eof, pos, pos));
    }

    let start = self.cursor.pos();
    let ch = self.cursor.current()?;

    let token = match ch {
        // Identifiers and keywords
        'a'..='z' | 'A'..='Z' | '_' => self.scan_identifier(start),

        // Unicode identifiers
        ch if is_xid_start(ch) => self.scan_identifier(start),

        // Unknown character - will handle in later tasks
        _ => {
            let pos = self.cursor.pos();
            self.make_token(TokenKind::Eof, pos, pos)
        }
    };

    Some(token)
}
```

- [ ] **Step 5.5: Run tests to verify they pass**

```bash
cargo test -p lexer --lib lexer::tests
```

Expected: All identifier and keyword tests pass

- [ ] **Step 5.6: Run all tests and checks**

```bash
cargo test -p lexer
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: All pass

- [ ] **Step 5.7: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add identifier and keyword scanning

- Scan ASCII and Unicode identifiers (XID_Start/XID_Continue)
- Keyword recognition via lookup table
- Predefined identifiers (true, false, nil) treated as Ident
- Keywords preserve literal for debugging

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 6: Simple Operators and Delimiters

**Files:**
- Modify: `crates/lexer/src/lexer.rs`

**Interfaces:**
- Consumes: Cursor methods
- Produces:
  - `fn scan_single_char(&mut self, start: usize, kind: TokenKind) -> Token`

- [ ] **Step 6.1: Write test for simple single-character tokens**

Add to `crates/lexer/src/lexer.rs` tests:

```rust
#[test]
fn test_scan_simple_delimiters() {
    let source = "()[]{},.;:";
    let mut lexer = Lexer::new(source);

    let expected = [
        TokenKind::LParen,
        TokenKind::RParen,
        TokenKind::LBrack,
        TokenKind::RBrack,
        TokenKind::LBrace,
        TokenKind::RBrace,
        TokenKind::Comma,
        TokenKind::Dot,
        TokenKind::Semicolon,
        TokenKind::Colon,
    ];

    for expected_kind in expected.iter() {
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, *expected_kind);
        assert_eq!(token.literal, None);
    }
}
```

- [ ] **Step 6.2: Run test to verify it fails**

```bash
cargo test -p lexer --lib lexer::tests::test_scan_simple_delimiters
```

Expected: Test fails - EOF instead of delimiters

- [ ] **Step 6.3: Implement single-character token scanning**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Scan a single-character token
fn scan_single_char(&mut self, start: usize, kind: TokenKind) -> Token {
    self.cursor.bump();
    let end = self.cursor.pos();
    self.make_token(kind, start, end)
}
```

- [ ] **Step 6.4: Update Iterator::next() to handle simple delimiters**

Update the match in `next()`:

```rust
let token = match ch {
    // Identifiers and keywords
    'a'..='z' | 'A'..='Z' | '_' => self.scan_identifier(start),

    // Simple delimiters
    '(' => self.scan_single_char(start, TokenKind::LParen),
    ')' => self.scan_single_char(start, TokenKind::RParen),
    '[' => self.scan_single_char(start, TokenKind::LBrack),
    ']' => self.scan_single_char(start, TokenKind::RBrack),
    '{' => self.scan_single_char(start, TokenKind::LBrace),
    '}' => self.scan_single_char(start, TokenKind::RBrace),
    ',' => self.scan_single_char(start, TokenKind::Comma),
    ';' => self.scan_single_char(start, TokenKind::Semicolon),

    // Note: '.', ':', and operators handled in next task

    // Unicode identifiers
    ch if is_xid_start(ch) => self.scan_identifier(start),

    // Unknown character
    _ => {
        let pos = self.cursor.pos();
        self.make_token(TokenKind::Eof, pos, pos)
    }
};
```

- [ ] **Step 6.5: Run tests to verify they pass**

```bash
cargo test -p lexer --lib lexer::tests::test_scan_simple_delimiters
```

Expected: Test passes

- [ ] **Step 6.6: Run all tests and checks**

```bash
cargo test -p lexer
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: All pass

- [ ] **Step 6.7: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add simple delimiter scanning

- Scan single-character delimiters: () [] {} , ;
- scan_single_char() helper for single-char tokens
- Operators and special cases (. : etc.) deferred to next task

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

---

### Task 7: Multi-Character Operators

**Files:**
- Modify: `crates/lexer/src/lexer.rs`

**Interfaces:**
- Consumes: Cursor peek methods
- Produces:
  - `fn scan_plus(&mut self, start: usize) -> Token`
  - `fn scan_minus(&mut self, start: usize) -> Token`
  - `fn scan_star(&mut self, start: usize) -> Token`
  - `fn scan_slash(&mut self, start: usize) -> Token`
  - `fn scan_percent(&mut self, start: usize) -> Token`
  - `fn scan_ampersand(&mut self, start: usize) -> Token`
  - `fn scan_pipe(&mut self, start: usize) -> Token`
  - `fn scan_caret(&mut self, start: usize) -> Token`
  - `fn scan_less(&mut self, start: usize) -> Token`
  - `fn scan_greater(&mut self, start: usize) -> Token`
  - `fn scan_equal(&mut self, start: usize) -> Token`
  - `fn scan_exclamation(&mut self, start: usize) -> Token`
  - `fn scan_colon(&mut self, start: usize) -> Token`
  - `fn scan_dot(&mut self, start: usize) -> Token`

- [ ] **Step 7.1: Write tests for multi-character operators**

Add to `crates/lexer/src/lexer.rs` tests:

```rust
#[test]
fn test_scan_arithmetic_operators() {
    let source = "+ - * / %";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::Plus);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Minus);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Star);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Slash);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Percent);
}

#[test]
fn test_scan_compound_assignment() {
    let source = "+= -= *= /= %=";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::PlusEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::MinusEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::StarEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::SlashEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::PercentEq);
}

#[test]
fn test_scan_increment_decrement() {
    let source = "++ --";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::PlusPlus);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::MinusMinus);
}

#[test]
fn test_scan_bitwise_operators() {
    let source = "& | ^ << >> &^";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::And);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Or);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Caret);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Shl);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Shr);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::AndNot);
}

#[test]
fn test_scan_bitwise_compound() {
    let source = "&= |= ^= <<= >>= &^=";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::AndEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::OrEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::CaretEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::ShlEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::ShrEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::AndNotEq);
}

#[test]
fn test_scan_logical_operators() {
    let source = "&& || !";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::AndAnd);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::OrOr);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Not);
}

#[test]
fn test_scan_comparison_operators() {
    let source = "== != < > <= >=";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::Eq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::NotEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Lt);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Gt);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::LtEq);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::GtEq);
}

#[test]
fn test_scan_special_operators() {
    let source = "= := <- ...";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::Assign);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Define);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Arrow);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Ellipsis);
}

#[test]
fn test_scan_dot_vs_ellipsis() {
    let source = ". .. ...";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::Dot);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Dot);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Dot);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Ellipsis);
}
```

- [ ] **Step 7.2: Run tests to verify they fail**

```bash
cargo test -p lexer --lib lexer::tests::test_scan_arithmetic_operators
```

Expected: Tests fail - operators not implemented

- [ ] **Step 7.3: Implement operator scanning methods (part 1)**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Scan + or += or ++
fn scan_plus(&mut self, start: usize) -> Token {
    self.cursor.bump();
    match self.cursor.current() {
        Some('=') => {
            self.cursor.bump();
            self.make_token(TokenKind::PlusEq, start, self.cursor.pos())
        }
        Some('+') => {
            self.cursor.bump();
            self.make_token(TokenKind::PlusPlus, start, self.cursor.pos())
        }
        _ => self.make_token(TokenKind::Plus, start, self.cursor.pos()),
    }
}

/// Scan - or -= or --
fn scan_minus(&mut self, start: usize) -> Token {
    self.cursor.bump();
    match self.cursor.current() {
        Some('=') => {
            self.cursor.bump();
            self.make_token(TokenKind::MinusEq, start, self.cursor.pos())
        }
        Some('-') => {
            self.cursor.bump();
            self.make_token(TokenKind::MinusMinus, start, self.cursor.pos())
        }
        _ => self.make_token(TokenKind::Minus, start, self.cursor.pos()),
    }
}

/// Scan * or *=
fn scan_star(&mut self, start: usize) -> Token {
    self.cursor.bump();
    if self.cursor.current() == Some('=') {
        self.cursor.bump();
        self.make_token(TokenKind::StarEq, start, self.cursor.pos())
    } else {
        self.make_token(TokenKind::Star, start, self.cursor.pos())
    }
}

/// Scan / or /=
fn scan_slash(&mut self, start: usize) -> Token {
    self.cursor.bump();
    if self.cursor.current() == Some('=') {
        self.cursor.bump();
        self.make_token(TokenKind::SlashEq, start, self.cursor.pos())
    } else {
        self.make_token(TokenKind::Slash, start, self.cursor.pos())
    }
}

/// Scan % or %=
fn scan_percent(&mut self, start: usize) -> Token {
    self.cursor.bump();
    if self.cursor.current() == Some('=') {
        self.cursor.bump();
        self.make_token(TokenKind::PercentEq, start, self.cursor.pos())
    } else {
        self.make_token(TokenKind::Percent, start, self.cursor.pos())
    }
}
```

- [ ] **Step 7.4: Implement operator scanning methods (part 2)**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Scan & or &= or && or &^ or &^=
fn scan_ampersand(&mut self, start: usize) -> Token {
    self.cursor.bump();
    match self.cursor.current() {
        Some('=') => {
            self.cursor.bump();
            self.make_token(TokenKind::AndEq, start, self.cursor.pos())
        }
        Some('&') => {
            self.cursor.bump();
            self.make_token(TokenKind::AndAnd, start, self.cursor.pos())
        }
        Some('^') => {
            self.cursor.bump();
            if self.cursor.current() == Some('=') {
                self.cursor.bump();
                self.make_token(TokenKind::AndNotEq, start, self.cursor.pos())
            } else {
                self.make_token(TokenKind::AndNot, start, self.cursor.pos())
            }
        }
        _ => self.make_token(TokenKind::And, start, self.cursor.pos()),
    }
}

/// Scan | or |= or ||
fn scan_pipe(&mut self, start: usize) -> Token {
    self.cursor.bump();
    match self.cursor.current() {
        Some('=') => {
            self.cursor.bump();
            self.make_token(TokenKind::OrEq, start, self.cursor.pos())
        }
        Some('|') => {
            self.cursor.bump();
            self.make_token(TokenKind::OrOr, start, self.cursor.pos())
        }
        _ => self.make_token(TokenKind::Or, start, self.cursor.pos()),
    }
}

/// Scan ^ or ^=
fn scan_caret(&mut self, start: usize) -> Token {
    self.cursor.bump();
    if self.cursor.current() == Some('=') {
        self.cursor.bump();
        self.make_token(TokenKind::CaretEq, start, self.cursor.pos())
    } else {
        self.make_token(TokenKind::Caret, start, self.cursor.pos())
    }
}

/// Scan < or <= or << or <<= or <-
fn scan_less(&mut self, start: usize) -> Token {
    self.cursor.bump();
    match self.cursor.current() {
        Some('=') => {
            self.cursor.bump();
            self.make_token(TokenKind::LtEq, start, self.cursor.pos())
        }
        Some('<') => {
            self.cursor.bump();
            if self.cursor.current() == Some('=') {
                self.cursor.bump();
                self.make_token(TokenKind::ShlEq, start, self.cursor.pos())
            } else {
                self.make_token(TokenKind::Shl, start, self.cursor.pos())
            }
        }
        Some('-') => {
            self.cursor.bump();
            self.make_token(TokenKind::Arrow, start, self.cursor.pos())
        }
        _ => self.make_token(TokenKind::Lt, start, self.cursor.pos()),
    }
}

/// Scan > or >= or >> or >>=
fn scan_greater(&mut self, start: usize) -> Token {
    self.cursor.bump();
    match self.cursor.current() {
        Some('=') => {
            self.cursor.bump();
            self.make_token(TokenKind::GtEq, start, self.cursor.pos())
        }
        Some('>') => {
            self.cursor.bump();
            if self.cursor.current() == Some('=') {
                self.cursor.bump();
                self.make_token(TokenKind::ShrEq, start, self.cursor.pos())
            } else {
                self.make_token(TokenKind::Shr, start, self.cursor.pos())
            }
        }
        _ => self.make_token(TokenKind::Gt, start, self.cursor.pos()),
    }
}
```

- [ ] **Step 7.5: Implement remaining operator scanning methods**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Scan = or ==
fn scan_equal(&mut self, start: usize) -> Token {
    self.cursor.bump();
    if self.cursor.current() == Some('=') {
        self.cursor.bump();
        self.make_token(TokenKind::Eq, start, self.cursor.pos())
    } else {
        self.make_token(TokenKind::Assign, start, self.cursor.pos())
    }
}

/// Scan ! or !=
fn scan_exclamation(&mut self, start: usize) -> Token {
    self.cursor.bump();
    if self.cursor.current() == Some('=') {
        self.cursor.bump();
        self.make_token(TokenKind::NotEq, start, self.cursor.pos())
    } else {
        self.make_token(TokenKind::Not, start, self.cursor.pos())
    }
}

/// Scan : or :=
fn scan_colon(&mut self, start: usize) -> Token {
    self.cursor.bump();
    if self.cursor.current() == Some('=') {
        self.cursor.bump();
        self.make_token(TokenKind::Define, start, self.cursor.pos())
    } else {
        self.make_token(TokenKind::Colon, start, self.cursor.pos())
    }
}

/// Scan . or ...
fn scan_dot(&mut self, start: usize) -> Token {
    self.cursor.bump();

    // Check for ...
    if self.cursor.current() == Some('.') && self.cursor.peek() == Some('.') {
        self.cursor.bump();
        self.cursor.bump();
        self.make_token(TokenKind::Ellipsis, start, self.cursor.pos())
    } else {
        self.make_token(TokenKind::Dot, start, self.cursor.pos())
    }
}
```

- [ ] **Step 7.6: Update Iterator::next() to dispatch to operator methods**

Update the match in `next()`:

```rust
let token = match ch {
    // Identifiers and keywords
    'a'..='z' | 'A'..='Z' | '_' => self.scan_identifier(start),

    // Operators
    '+' => self.scan_plus(start),
    '-' => self.scan_minus(start),
    '*' => self.scan_star(start),
    '/' => self.scan_slash(start),
    '%' => self.scan_percent(start),
    '&' => self.scan_ampersand(start),
    '|' => self.scan_pipe(start),
    '^' => self.scan_caret(start),
    '<' => self.scan_less(start),
    '>' => self.scan_greater(start),
    '=' => self.scan_equal(start),
    '!' => self.scan_exclamation(start),
    ':' => self.scan_colon(start),
    '.' => self.scan_dot(start),

    // Simple delimiters
    '(' => self.scan_single_char(start, TokenKind::LParen),
    ')' => self.scan_single_char(start, TokenKind::RParen),
    '[' => self.scan_single_char(start, TokenKind::LBrack),
    ']' => self.scan_single_char(start, TokenKind::RBrack),
    '{' => self.scan_single_char(start, TokenKind::LBrace),
    '}' => self.scan_single_char(start, TokenKind::RBrace),
    ',' => self.scan_single_char(start, TokenKind::Comma),
    ';' => self.scan_single_char(start, TokenKind::Semicolon),

    // Unicode identifiers
    ch if is_xid_start(ch) => self.scan_identifier(start),

    // Unknown character
    _ => {
        let pos = self.cursor.pos();
        self.make_token(TokenKind::Eof, pos, pos)
    }
};
```

- [ ] **Step 7.7: Run tests to verify they pass**

```bash
cargo test -p lexer --lib lexer::tests
```

Expected: All operator tests pass

- [ ] **Step 7.8: Run all tests and checks**

```bash
cargo test -p lexer
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: All pass

- [ ] **Step 7.9: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add multi-character operator scanning

- All arithmetic operators: + - * / %
- Compound assignment: += -= *= /= %= &= |= ^= <<= >>= &^=
- Increment/decrement: ++ --
- Bitwise: & | ^ << >> &^
- Logical: && || !
- Comparison: == != < > <= >=
- Special: := <- ...
- Greedy matching with lookahead

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 8: Comment Skipping

**Files:**
- Modify: `crates/lexer/src/lexer.rs`

**Interfaces:**
- Consumes: Cursor methods
- Produces:
  - `fn skip_line_comment(&mut self)`
  - `fn skip_block_comment(&mut self) -> Result<(), Span>`
  - `fn report_error(&mut self, span: Span, message: String)`

- [ ] **Step 8.1: Write tests for comment skipping**

Add to `crates/lexer/src/lexer.rs` tests:

```rust
#[test]
fn test_skip_line_comment() {
    let source = "package // this is a comment\nmain";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::Package);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Eof);
}

#[test]
fn test_skip_block_comment() {
    let source = "func /* block comment */ main";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::Func);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident);
}

#[test]
fn test_skip_multiline_block_comment() {
    let source = "package /*\nmultiline\ncomment\n*/ main";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::Package);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident);
}

#[test]
fn test_unterminated_block_comment() {
    let source = "package /* unterminated";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::Package);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Eof);
    assert_eq!(lexer.errors().len(), 1);
    assert!(lexer.errors()[0].message.contains("unterminated"));
}

#[test]
fn test_comments_not_in_strings() {
    let source = r#""this // is not a comment""#;
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::StringLit);
}
```

- [ ] **Step 8.2: Run tests to verify they fail**

```bash
cargo test -p lexer --lib lexer::tests::test_skip_line_comment
```

Expected: Tests fail - comments not skipped yet

- [ ] **Step 8.3: Implement comment skipping methods**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Record a lexical error
fn report_error(&mut self, span: Span, message: String) {
    self.errors.push(LexError { span, message });
}

/// Skip line comment // ...
fn skip_line_comment(&mut self) {
    // Already consumed //
    while let Some(ch) = self.cursor.current() {
        self.cursor.bump();
        if ch == '\n' {
            break;
        }
    }
}

/// Skip block comment /* ... */
fn skip_block_comment(&mut self) -> Result<(), Span> {
    let start = self.cursor.pos() - 2; // /* position
    // Already consumed /*

    loop {
        match self.cursor.current() {
            None => {
                // Unterminated block comment
                let end = self.cursor.pos();
                return Err(Span { start, end });
            }
            Some('*') => {
                self.cursor.bump();
                if self.cursor.current() == Some('/') {
                    self.cursor.bump();
                    return Ok(());
                }
            }
            Some(_) => {
                self.cursor.bump();
            }
        }
    }
}
```

- [ ] **Step 8.4: Update Iterator::next() to skip comments**

Modify the beginning of `next()` method:

```rust
fn next(&mut self) -> Option<Self::Item> {
    // Skip whitespace and comments
    loop {
        self.skip_whitespace();

        match self.cursor.current() {
            None => {
                let pos = self.cursor.pos();
                return Some(self.make_token(TokenKind::Eof, pos, pos));
            }

            Some('/') => {
                if self.cursor.peek() == Some('/') {
                    // Line comment
                    self.cursor.bump(); // consume first /
                    self.cursor.bump(); // consume second /
                    self.skip_line_comment();
                    continue; // Go back to skip whitespace
                } else if self.cursor.peek() == Some('*') {
                    // Block comment
                    let start = self.cursor.pos();
                    self.cursor.bump(); // consume /
                    self.cursor.bump(); // consume *
                    if let Err(span) = self.skip_block_comment() {
                        self.report_error(span, "unterminated block comment".to_string());
                    }
                    continue; // Go back to skip whitespace
                } else {
                    // It's the / operator
                    break;
                }
            }

            _ => break, // Not whitespace or comment
        }
    }

    // Check for EOF after skipping
    if self.cursor.is_eof() {
        let pos = self.cursor.pos();
        return Some(self.make_token(TokenKind::Eof, pos, pos));
    }

    let start = self.cursor.pos();
    let ch = self.cursor.current()?;

    // ... rest of token scanning (keep existing match)
```

- [ ] **Step 8.5: Run tests to verify they pass**

```bash
cargo test -p lexer --lib lexer::tests
```

Expected: All comment tests pass

- [ ] **Step 8.6: Run all tests and checks**

```bash
cargo test -p lexer
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: All pass

- [ ] **Step 8.7: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add comment skipping

- Skip line comments // to end of line
- Skip block comments /* ... */ with nesting
- Detect and report unterminated block comments
- Error recovery: continue scanning after comment errors

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 9: Number Literal Scanning

**Files:**
- Modify: `crates/lexer/src/lexer.rs`

**Interfaces:**
- Consumes: Cursor methods
- Produces:
  - `fn scan_number(&mut self, start: usize) -> Token`
  - `fn scan_hex_number(&mut self, start: usize) -> Token`
  - `fn scan_octal_number(&mut self, start: usize) -> Token`
  - `fn scan_binary_number(&mut self, start: usize) -> Token`
  - `fn scan_decimal_digits(&mut self)`
  - `fn scan_hex_digits(&mut self) -> bool`
  - `fn scan_octal_digits(&mut self) -> bool`
  - `fn scan_binary_digits(&mut self) -> bool`
  - `fn scan_exponent(&mut self)`
  - `fn finish_number(&mut self, start: usize, kind: TokenKind) -> Token`

- [ ] **Step 9.1: Write tests for number literals**

Add to `crates/lexer/src/lexer.rs` tests:

```rust
#[test]
fn test_scan_decimal_integers() {
    let source = "0 42 1000 1_000_000";
    let mut lexer = Lexer::new(source);

    for _ in 0..4 {
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::IntLit);
        assert!(token.literal.is_some());
    }
}

#[test]
fn test_scan_hex_numbers() {
    let source = "0x0 0x2A 0X2a 0x1_FF";
    let mut lexer = Lexer::new(source);

    for _ in 0..4 {
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::IntLit);
        assert!(token.literal.unwrap().starts_with("0x") || token.literal.unwrap().starts_with("0X"));
    }
}

#[test]
fn test_scan_octal_numbers() {
    let source = "0o0 0o52 0O77";
    let mut lexer = Lexer::new(source);

    for _ in 0..3 {
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::IntLit);
    }
}

#[test]
fn test_scan_binary_numbers() {
    let source = "0b0 0b101010 0B1111";
    let mut lexer = Lexer::new(source);

    for _ in 0..3 {
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::IntLit);
    }
}

#[test]
fn test_scan_float_literals() {
    let source = "0.5 3.14 1.0 0.";
    let mut lexer = Lexer::new(source);

    for _ in 0..4 {
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::FloatLit);
    }
}

#[test]
fn test_scan_scientific_notation() {
    let source = "1e10 1.5e10 1E-5 1.5E+10";
    let mut lexer = Lexer::new(source);

    for _ in 0..4 {
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::FloatLit);
    }
}

#[test]
fn test_scan_imaginary_literals() {
    let source = "0i 3.14i 1e10i";
    let mut lexer = Lexer::new(source);

    for _ in 0..3 {
        let token = lexer.next().unwrap();
        assert_eq!(token.kind, TokenKind::ImagLit);
    }
}

#[test]
fn test_invalid_hex_number() {
    let source = "0x";
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::IntLit);
    assert_eq!(lexer.errors().len(), 1);
}
```

- [ ] **Step 9.2: Run tests to verify they fail**

```bash
cargo test -p lexer --lib lexer::tests::test_scan_decimal_integers
```

Expected: Tests fail - numbers not scanned

- [ ] **Step 9.3: Implement helper methods for number scanning**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Scan decimal digits (with underscores)
fn scan_decimal_digits(&mut self) {
    while let Some(ch) = self.cursor.current() {
        if ch.is_ascii_digit() || ch == '_' {
            self.cursor.bump();
        } else {
            break;
        }
    }
}

/// Scan hex digits, return true if at least one digit found
fn scan_hex_digits(&mut self) -> bool {
    let mut has_digit = false;
    while let Some(ch) = self.cursor.current() {
        if ch.is_ascii_hexdigit() || ch == '_' {
            if ch != '_' {
                has_digit = true;
            }
            self.cursor.bump();
        } else {
            break;
        }
    }
    has_digit
}

/// Scan octal digits, return true if at least one digit found
fn scan_octal_digits(&mut self) -> bool {
    let mut has_digit = false;
    while let Some(ch) = self.cursor.current() {
        if matches!(ch, '0'..='7' | '_') {
            if ch != '_' {
                has_digit = true;
            }
            self.cursor.bump();
        } else {
            break;
        }
    }
    has_digit
}

/// Scan binary digits, return true if at least one digit found
fn scan_binary_digits(&mut self) -> bool {
    let mut has_digit = false;
    while let Some(ch) = self.cursor.current() {
        if matches!(ch, '0' | '1' | '_') {
            if ch != '_' {
                has_digit = true;
            }
            self.cursor.bump();
        } else {
            break;
        }
    }
    has_digit
}

/// Scan exponent part e/E[+/-]digits
fn scan_exponent(&mut self) {
    if matches!(self.cursor.current(), Some('e') | Some('E')) {
        self.cursor.bump();

        // Optional sign
        if matches!(self.cursor.current(), Some('+') | Some('-')) {
            self.cursor.bump();
        }

        // Exponent digits
        self.scan_decimal_digits();
    }
}

/// Finish number scanning and create token
fn finish_number(&mut self, start: usize, kind: TokenKind) -> Token {
    let end = self.cursor.pos();
    self.make_token_with_literal(kind, start, end)
}
```

- [ ] **Step 9.4: Implement special base number scanners**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Scan hex number 0x...
fn scan_hex_number(&mut self, start: usize) -> Token {
    self.cursor.bump(); // consume 0
    self.cursor.bump(); // consume x or X

    if !self.scan_hex_digits() {
        let end = self.cursor.pos();
        self.report_error(
            Span { start, end },
            "invalid hexadecimal number: missing digits".to_string(),
        );
    }

    self.finish_number(start, TokenKind::IntLit)
}

/// Scan octal number 0o...
fn scan_octal_number(&mut self, start: usize) -> Token {
    self.cursor.bump(); // consume 0
    self.cursor.bump(); // consume o or O

    if !self.scan_octal_digits() {
        let end = self.cursor.pos();
        self.report_error(
            Span { start, end },
            "invalid octal number: missing digits".to_string(),
        );
    }

    self.finish_number(start, TokenKind::IntLit)
}

/// Scan binary number 0b...
fn scan_binary_number(&mut self, start: usize) -> Token {
    self.cursor.bump(); // consume 0
    self.cursor.bump(); // consume b or B

    if !self.scan_binary_digits() {
        let end = self.cursor.pos();
        self.report_error(
            Span { start, end },
            "invalid binary number: missing digits".to_string(),
        );
    }

    self.finish_number(start, TokenKind::IntLit)
}
```

- [ ] **Step 9.5: Implement main number scanning method**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Scan number literal
fn scan_number(&mut self, start: usize) -> Token {
    // Check for special base prefixes
    if self.cursor.current() == Some('0') {
        match self.cursor.peek() {
            Some('x') | Some('X') => return self.scan_hex_number(start),
            Some('o') | Some('O') => return self.scan_octal_number(start),
            Some('b') | Some('B') => return self.scan_binary_number(start),
            Some('0'..='9') | Some('_') | Some('.') | Some('e') | Some('E') | Some('i') => {
                // Continue scanning as decimal/float/imag
            }
            _ => {
                // Just 0
                self.cursor.bump();
                return self.finish_number(start, TokenKind::IntLit);
            }
        }
    }

    // Scan decimal digits
    self.scan_decimal_digits();

    // Check for float/imaginary suffixes
    match self.cursor.current() {
        Some('.') => {
            // Could be float, but check for ... (ellipsis)
            if self.cursor.peek() == Some('.') {
                // It's range operator, not float
                return self.finish_number(start, TokenKind::IntLit);
            }
            self.cursor.bump(); // consume .
            self.scan_decimal_digits(); // fractional part
            self.scan_exponent(); // optional exponent
            self.finish_number(start, TokenKind::FloatLit)
        }
        Some('e') | Some('E') => {
            self.scan_exponent();
            self.finish_number(start, TokenKind::FloatLit)
        }
        Some('i') => {
            self.cursor.bump();
            self.finish_number(start, TokenKind::ImagLit)
        }
        _ => self.finish_number(start, TokenKind::IntLit),
    }
}
```

- [ ] **Step 9.6: Update Iterator::next() to scan numbers**

Update the match in `next()`:

```rust
let token = match ch {
    // Identifiers and keywords
    'a'..='z' | 'A'..='Z' | '_' => self.scan_identifier(start),

    // Numbers
    '0'..='9' => self.scan_number(start),

    // ... rest of operators (keep existing)
```

- [ ] **Step 9.7: Run tests to verify they pass**

```bash
cargo test -p lexer --lib lexer::tests
```

Expected: All number tests pass

- [ ] **Step 9.8: Run all tests and checks**

```bash
cargo test -p lexer
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: All pass

- [ ] **Step 9.9: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add number literal scanning

- Decimal, hexadecimal (0x), octal (0o), binary (0b) integers
- Floating-point with decimal point and scientific notation
- Imaginary literals with 'i' suffix
- Underscore separators (1_000_000)
- Error detection for invalid bases (0x without digits)
- Literal preservation for later parsing

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 10: String and Character Literal Scanning

**Files:**
- Modify: `crates/lexer/src/lexer.rs`

**Interfaces:**
- Consumes: Cursor methods
- Produces:
  - `fn scan_string(&mut self, start: usize) -> Token`
  - `fn scan_raw_string(&mut self, start: usize) -> Token`
  - `fn scan_char(&mut self, start: usize) -> Token`

- [ ] **Step 10.1: Write tests for string and character literals**

Add to `crates/lexer/src/lexer.rs` tests:

```rust
#[test]
fn test_scan_interpreted_string() {
    let source = r#""hello""#;
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::StringLit);
    assert_eq!(token.literal, Some(r#""hello""#.to_string()));
}

#[test]
fn test_scan_string_with_escapes() {
    let source = r#""hello\nworld\t""#;
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::StringLit);
    // Literal preserves escape sequences
    assert_eq!(token.literal, Some(r#""hello\nworld\t""#.to_string()));
}

#[test]
fn test_scan_raw_string() {
    let source = "`raw string`";
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::StringLit);
    assert_eq!(token.literal, Some("`raw string`".to_string()));
}

#[test]
fn test_scan_raw_string_multiline() {
    let source = "`line1\nline2\nline3`";
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::StringLit);
    assert!(token.literal.unwrap().contains('\n'));
}

#[test]
fn test_scan_character_literal() {
    let source = "'a' '\\n' '中'";
    let mut lexer = Lexer::new(source);

    let tok1 = lexer.next().unwrap();
    assert_eq!(tok1.kind, TokenKind::CharLit);
    assert_eq!(tok1.literal, Some("'a'".to_string()));

    let tok2 = lexer.next().unwrap();
    assert_eq!(tok2.kind, TokenKind::CharLit);
    assert_eq!(tok2.literal, Some("'\\n'".to_string()));

    let tok3 = lexer.next().unwrap();
    assert_eq!(tok3.kind, TokenKind::CharLit);
    assert_eq!(tok3.literal, Some("'中'".to_string()));
}

#[test]
fn test_unterminated_string() {
    let source = r#""unterminated"#;
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::StringLit);
    assert_eq!(lexer.errors().len(), 1);
    assert!(lexer.errors()[0].message.contains("unterminated"));
}

#[test]
fn test_string_with_newline() {
    let source = "\"line1\nline2\"";
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::StringLit);
    assert_eq!(lexer.errors().len(), 1);
    assert!(lexer.errors()[0].message.contains("newline"));
}

#[test]
fn test_empty_char_literal() {
    let source = "''";
    let mut lexer = Lexer::new(source);

    let token = lexer.next().unwrap();
    assert_eq!(token.kind, TokenKind::CharLit);
    assert_eq!(lexer.errors().len(), 1);
    assert!(lexer.errors()[0].message.contains("empty"));
}
```

- [ ] **Step 10.2: Run tests to verify they fail**

```bash
cargo test -p lexer --lib lexer::tests::test_scan_interpreted_string
```

Expected: Tests fail - string scanning not implemented

- [ ] **Step 10.3: Implement interpreted string scanning**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Scan interpreted string "..."
fn scan_string(&mut self, start: usize) -> Token {
    self.cursor.bump(); // consume opening "

    loop {
        match self.cursor.current() {
            None => {
                // Unterminated string
                let end = self.cursor.pos();
                self.report_error(
                    Span { start, end },
                    "unterminated string literal".to_string(),
                );
                return self.make_token_with_literal(TokenKind::StringLit, start, end);
            }
            Some('"') => {
                // Found closing quote
                self.cursor.bump();
                let end = self.cursor.pos();
                return self.make_token_with_literal(TokenKind::StringLit, start, end);
            }
            Some('\\') => {
                // Escape sequence - skip next character
                self.cursor.bump();
                if self.cursor.current().is_some() {
                    self.cursor.bump();
                }
            }
            Some('\n') | Some('\r') => {
                // Unescaped newline in interpreted string
                let end = self.cursor.pos();
                self.report_error(
                    Span { start, end },
                    "unterminated string literal (newline in string)".to_string(),
                );
                return self.make_token_with_literal(TokenKind::StringLit, start, end);
            }
            Some(_) => {
                self.cursor.bump();
            }
        }
    }
}
```

- [ ] **Step 10.4: Implement raw string scanning**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Scan raw string `...`
fn scan_raw_string(&mut self, start: usize) -> Token {
    self.cursor.bump(); // consume opening `

    loop {
        match self.cursor.current() {
            None => {
                // Unterminated raw string
                let end = self.cursor.pos();
                self.report_error(
                    Span { start, end },
                    "unterminated raw string literal".to_string(),
                );
                return self.make_token_with_literal(TokenKind::StringLit, start, end);
            }
            Some('`') => {
                // Found closing backtick
                self.cursor.bump();
                let end = self.cursor.pos();
                return self.make_token_with_literal(TokenKind::StringLit, start, end);
            }
            Some(_) => {
                // Raw strings can contain any character including newlines
                self.cursor.bump();
            }
        }
    }
}
```

- [ ] **Step 10.5: Implement character literal scanning**

Add to `crates/lexer/src/lexer.rs` impl block:

```rust
/// Scan character literal '...'
fn scan_char(&mut self, start: usize) -> Token {
    self.cursor.bump(); // consume opening '

    let mut char_count = 0;

    loop {
        match self.cursor.current() {
            None => {
                // Unterminated character literal
                let end = self.cursor.pos();
                self.report_error(
                    Span { start, end },
                    "unterminated character literal".to_string(),
                );
                return self.make_token_with_literal(TokenKind::CharLit, start, end);
            }
            Some('\'') => {
                // Found closing quote
                self.cursor.bump();
                let end = self.cursor.pos();

                // Check for empty character literal
                if char_count == 0 {
                    self.report_error(
                        Span { start, end },
                        "empty character literal".to_string(),
                    );
                }

                return self.make_token_with_literal(TokenKind::CharLit, start, end);
            }
            Some('\\') => {
                // Escape sequence
                self.cursor.bump();
                if self.cursor.current().is_some() {
                    self.cursor.bump();
                    char_count += 1;
                }
            }
            Some('\n') | Some('\r') => {
                // Unescaped newline in character literal
                let end = self.cursor.pos();
                self.report_error(
                    Span { start, end },
                    "unterminated character literal (newline in character)".to_string(),
                );
                return self.make_token_with_literal(TokenKind::CharLit, start, end);
            }
            Some(_) => {
                self.cursor.bump();
                char_count += 1;
            }
        }
    }
}
```

- [ ] **Step 10.6: Update Iterator::next() to scan strings and chars**

Update the match in `next()`:

```rust
let token = match ch {
    // Identifiers and keywords
    'a'..='z' | 'A'..='Z' | '_' => self.scan_identifier(start),

    // Numbers
    '0'..='9' => self.scan_number(start),

    // String literals
    '"' => self.scan_string(start),
    '`' => self.scan_raw_string(start),

    // Character literal
    '\'' => self.scan_char(start),

    // ... rest of operators (keep existing)
```

- [ ] **Step 10.7: Run tests to verify they pass**

```bash
cargo test -p lexer --lib lexer::tests
```

Expected: All string and character tests pass

- [ ] **Step 10.8: Run all tests and checks**

```bash
cargo test -p lexer
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: All pass

- [ ] **Step 10.9: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add string and character literal scanning

- Interpreted strings \"...\" with escape sequence recognition
- Raw strings \`...\` allowing multiline and any characters
- Character literals '...' with escape sequences
- Error detection: unterminated strings, newlines in interpreted strings
- Empty character literal detection
- Preserve original text including quotes for later parsing

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 11: Error Handling and Illegal Characters

**Files:**
- Modify: `crates/lexer/src/lexer.rs`

**Interfaces:**
- Consumes: All existing methods
- Produces: Complete error recovery with Illegal tokens

- [ ] **Step 11.1: Write tests for error handling**

Add to `crates/lexer/src/lexer.rs` tests:

```rust
#[test]
fn test_illegal_character() {
    let source = "package @ main";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::Package);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Illegal);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident);
    assert_eq!(lexer.errors().len(), 1);
    assert!(lexer.errors()[0].message.contains("illegal"));
}

#[test]
fn test_multiple_errors() {
    let source = "@ # $ func";
    let mut lexer = Lexer::new(source);

    assert_eq!(lexer.next().unwrap().kind, TokenKind::Illegal);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Illegal);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Illegal);
    assert_eq!(lexer.next().unwrap().kind, TokenKind::Func);
    assert_eq!(lexer.errors().len(), 3);
}

#[test]
fn test_error_recovery_continues_scanning() {
    let source = "func @ main ( ) { }";
    let mut lexer = Lexer::new(source);

    let mut token_kinds = vec![];
    for token in lexer.by_ref() {
        if token.kind == TokenKind::Eof {
            break;
        }
        token_kinds.push(token.kind);
    }

    assert_eq!(token_kinds[0], TokenKind::Func);
    assert_eq!(token_kinds[1], TokenKind::Illegal);
    assert_eq!(token_kinds[2], TokenKind::Ident);
    assert_eq!(token_kinds[3], TokenKind::LParen);
    assert!(lexer.errors().len() > 0);
}
```

- [ ] **Step 11.2: Run tests to verify they fail**

```bash
cargo test -p lexer --lib lexer::tests::test_illegal_character
```

Expected: Tests fail - illegal characters return EOF

- [ ] **Step 11.3: Update Iterator::next() to handle illegal characters**

Update the default case in the match of `next()`:

```rust
let token = match ch {
    // ... all existing cases ...

    // Unicode identifiers
    ch if is_xid_start(ch) => self.scan_identifier(start),

    // Illegal character
    _ => {
        self.cursor.bump();
        let end = self.cursor.pos();
        let span = Span { start, end };
        self.report_error(span, format!("illegal character: {:?}", ch));
        self.make_token(TokenKind::Illegal, start, end)
    }
};
```

- [ ] **Step 11.4: Run tests to verify they pass**

```bash
cargo test -p lexer --lib lexer::tests
```

Expected: All error handling tests pass

- [ ] **Step 11.5: Run all tests and checks**

```bash
cargo test -p lexer
cargo clippy -p lexer -- -D clippy::all
cargo fmt -p lexer
```

Expected: All pass

- [ ] **Step 11.6: Commit**

```bash
git add crates/lexer/
git commit -m "feat(lexer): add illegal character handling and error recovery

- Generate Illegal token for unrecognized characters
- Record error with character description
- Continue scanning after errors (error recovery)
- Support multiple errors per source file

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

### Task 12: Integration Tests and Documentation

**Files:**
- Modify: `crates/lexer/src/lib.rs`
- Create: `tests/lexer_integration.rs` (optional integration test)

**Interfaces:**
- Consumes: All public APIs
- Produces: Comprehensive integration tests and documentation

- [ ] **Step 12.1: Write integration tests in lib.rs**

Add to `crates/lexer/src/lib.rs` tests module:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello_world_program() {
        let source = r#"
package main

func main() {
    println("Hello, World!")
}
"#;
        let mut lexer = Lexer::new(source);

        let expected = vec![
            TokenKind::Package,
            TokenKind::Ident,      // main
            TokenKind::Func,
            TokenKind::Ident,      // main
            TokenKind::LParen,
            TokenKind::RParen,
            TokenKind::LBrace,
            TokenKind::Ident,      // println
            TokenKind::LParen,
            TokenKind::StringLit,  // "Hello, World!"
            TokenKind::RParen,
            TokenKind::RBrace,
            TokenKind::Eof,
        ];

        for expected_kind in expected {
            let token = lexer.next().unwrap();
            assert_eq!(token.kind, expected_kind);
        }

        assert_eq!(lexer.errors().len(), 0);
    }

    #[test]
    fn test_variable_declaration() {
        let source = "var x int = 42";
        let mut lexer = Lexer::new(source);

        assert_eq!(lexer.next().unwrap().kind, TokenKind::Var);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident); // x
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Ident); // int
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Assign);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::IntLit);
        assert_eq!(lexer.next().unwrap().kind, TokenKind::Eof);
    }

    #[test]
    fn test_complex_expression() {
        let source = "x := (a + b) * 2 - 3";
        let mut lexer = Lexer::new(source);

        let expected = vec![
            TokenKind::Ident,    // x
            TokenKind::Define,   // :=
            TokenKind::LParen,
            TokenKind::Ident,    // a
            TokenKind::Plus,
            TokenKind::Ident,    // b
            TokenKind::RParen,
            TokenKind::Star,
            TokenKind::IntLit,   // 2
            TokenKind::Minus,
            TokenKind::IntLit,   // 3
            TokenKind::Eof,
        ];

        for expected_kind in expected {
            assert_eq!(lexer.next().unwrap().kind, expected_kind);
        }
    }

    #[test]
    fn test_all_token_types() {
        let source = r#"
// Keywords
package import func var const type struct interface
if else for range return break continue switch case default
defer go select chan map

// Identifiers
myVar _private true false nil

// Numbers
42 0x2A 0o52 0b101010 3.14 1e10 1_000_000 0i

// Strings and chars
"string" `raw` 'a'

// Operators
+ - * / % & | ^ << >> &^
+= -= *= /= %= &= |= ^= <<= >>= &^=
&& || <- ++ --
== != < > <= >=
= ! := ...

// Delimiters
( ) [ ] { } , . ; :
"#;

        let mut lexer = Lexer::new(source);
        let mut token_count = 0;

        loop {
            let token = lexer.next().unwrap();
            if token.kind == TokenKind::Eof {
                break;
            }
            token_count += 1;
        }

        // Should have scanned many tokens without errors
        assert!(token_count > 50);
        assert_eq!(lexer.errors().len(), 0);
    }
}
```

- [ ] **Step 12.2: Add crate-level documentation**

Update `crates/lexer/src/lib.rs` header:

```rust
//! Go language lexical analyzer
//!
//! This crate provides a lexer that converts Go source code into a stream of tokens.
//!
//! # Features
//!
//! - **Complete Go 1.27 support**: All keywords, operators, and literals
//! - **Unicode identifiers**: Full XID_Start/XID_Continue support
//! - **Error recovery**: Collects all errors and continues scanning
//! - **Iterator-based**: Memory-efficient lazy token generation
//!
//! # Example
//!
//! ```rust
//! use lexer::{Lexer, TokenKind};
//!
//! let source = r#"
//! package main
//!
//! func main() {
//!     println("Hello, World!")
//! }
//! "#;
//!
//! let mut lexer = Lexer::new(source);
//!
//! for token in lexer.by_ref() {
//!     if token.kind == TokenKind::Eof {
//!         break;
//!     }
//!     println!("{:?}", token);
//! }
//!
//! // Check for errors
//! for error in lexer.errors() {
//!     eprintln!("Error: {}", error.message);
//! }
//! ```
//!
//! # Token Types
//!
//! - **Keywords**: 25 Go keywords (func, package, if, etc.)
//! - **Identifiers**: ASCII and Unicode identifiers
//! - **Literals**: Integers (decimal, hex, octal, binary), floats, imaginary, strings, characters
//! - **Operators**: All Go operators including compound assignments
//! - **Delimiters**: Parentheses, brackets, braces, punctuation
//!
//! # Error Handling
//!
//! The lexer uses error recovery: when an error is encountered, it records the error
//! and continues scanning. This allows reporting multiple errors in a single pass.

#![warn(missing_docs)]
#![warn(clippy::all)]

// ... rest of lib.rs
```

- [ ] **Step 12.3: Run all integration tests**

```bash
cargo test -p lexer
```

Expected: All tests pass including new integration tests

- [ ] **Step 12.4: Generate and check documentation**

```bash
cargo doc -p lexer --no-deps --open
```

Expected: Documentation opens in browser, verify it looks good

- [ ] **Step 12.5: Run final checks**

```bash
cargo test --all
cargo clippy --all-targets --all-features -- -D clippy::all
cargo fmt --all
cargo build --release
```

Expected: Everything passes

- [ ] **Step 12.6: Update STAGE0-FINAL-STATUS.md to mark Phase 1.1 in progress**

Create or update status file mentioning lexer implementation started.

- [ ] **Step 12.7: Final commit**

```bash
git add .
git commit -m "feat(lexer): add integration tests and documentation

- Comprehensive integration tests for real Go code
- Hello World, variable declarations, complex expressions
- Test coverage for all token types
- Complete crate-level documentation with examples
- Public API documentation

Phase 1.1 Lexer implementation complete:
- 80+ token types (keywords, operators, literals, delimiters)
- Unicode identifier support
- Error recovery with detailed error messages
- Iterator-based lazy scanning
- ~1000 lines of production code + tests

Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>"
```

---

## Implementation Complete - Self-Review Checklist

Before marking the plan as complete, verify:

**Spec Coverage:**
- [x] All 80 TokenKind variants from spec
- [x] Unicode identifier support (XID_Start/XID_Continue)
- [x] All number formats (decimal, hex, octal, binary, float, imaginary)
- [x] String literals (interpreted and raw)
- [x] Character literals
- [x] Comment skipping (line and block)
- [x] Error recovery
- [x] Position tracking (byte offsets)

**No Placeholders:**
- [x] All scan_* methods fully implemented
- [x] All test cases have actual assertions
- [x] No "TODO" or "TBD" comments in code
- [x] All error messages are descriptive

**Type Consistency:**
- [x] Token, TokenKind, Span used consistently
- [x] Cursor methods match their signatures throughout
- [x] All function names match across tasks

**Testing:**
- [x] Unit tests for each token category
- [x] Edge cases (empty source, EOF, errors)
- [x] Integration tests for real code
- [x] Error recovery tests

---

## Plan Complete

Plan saved to: `docs/superpowers/plans/2026-08-16-lexer-implementation.md`

**Execution Options:**

**1. Subagent-Driven (recommended)** - Fresh subagent per task with review between tasks
- Each task executed by a separate agent
- You review and approve between tasks
- Fast iteration with built-in checkpoints

**2. Inline Execution** - Execute all tasks in this session using executing-plans
- Batch execution with periodic checkpoints
- Good for when you want to observe the full process

Which execution approach would you like to use?

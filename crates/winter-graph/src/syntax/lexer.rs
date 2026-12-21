//! Splits a source file into tokens.

use std::{iter::Peekable, path::Path, str::CharIndices, sync::Arc};

use super::{Error, Position};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Token {
    Word(Arc<str>),
    /// `'type'`: a name that would otherwise be a keyword.
    Quoted(Arc<str>),
    Int(i32),
    Double(f64),
    String(Arc<str>),
    /// `#include` or `#using`
    Directive(Arc<str>),
    Symbol(&'static str),
    End,
}

/// Longest first. The dashes and brackets of edges are left separate, because
/// `-e:T<x>->` can only be told apart from arithmetic by the parser.
const SYMBOLS: [&str; 41] = [
    "---", "::", "==", "!=", "<=", ">=", "&&", "||", ";>", "<;", "=>", "(", ")", "{", "}", "[",
    "]", "<", ">", "-", "+", "*", "/", "%", "!", "?", ":", ";", ",", ".", "=", "|", "&", "^", "~",
    "@", "$", "\\", "#", "`", "'",
];

pub(super) fn tokens(text: &str, file: &Arc<Path>) -> Result<Vec<(Token, Position)>, Error> {
    let mut lexer = Lexer {
        text,
        chars: text.char_indices().peekable(),
        file,
        line: 1,
        line_start: 0,
    };
    let mut tokens = Vec::new();
    loop {
        lexer.skip_space()?;
        let at = lexer.position();
        let token = lexer.token(&at)?;
        let done = token == Token::End;
        tokens.push((token, at));
        if done {
            return Ok(tokens);
        }
    }
}

struct Lexer<'a> {
    text: &'a str,
    chars: Peekable<CharIndices<'a>>,
    file: &'a Arc<Path>,
    line: u32,
    line_start: usize,
}

impl<'a> Lexer<'a> {
    fn offset(&mut self) -> usize {
        self.chars.peek().map_or(self.text.len(), |&(i, _)| i)
    }

    fn rest(&mut self) -> &'a str {
        let offset = self.offset();
        &self.text[offset..]
    }

    fn position(&mut self) -> Position {
        let offset = self.offset();
        let column = self.text[self.line_start..offset].chars().count() as u32 + 1;
        Position {
            file: self.file.clone(),
            line: self.line,
            column,
        }
    }

    fn next(&mut self) -> Option<char> {
        let (i, c) = self.chars.next()?;
        if c == '\n' {
            self.line += 1;
            self.line_start = i + 1;
        }
        Some(c)
    }

    fn take_while(&mut self, wanted: impl Fn(char) -> bool) -> &'a str {
        let start = self.offset();
        while self.chars.next_if(|&(_, c)| wanted(c)).is_some() {}
        let end = self.offset();
        &self.text[start..end]
    }

    fn skip_space(&mut self) -> Result<(), Error> {
        loop {
            let rest = self.rest();
            if rest.starts_with("//") {
                self.take_while(|c| c != '\n');
            } else if rest.starts_with("/*") {
                let at = self.position();
                let length = rest
                    .find("*/")
                    .ok_or_else(|| at.error("this comment never ends"))?
                    + 2;
                let end = self.offset() + length;
                while self.offset() < end {
                    self.next();
                }
            } else if rest.starts_with(|c: char| c.is_whitespace() || c == '\u{feff}') {
                self.next();
            } else {
                return Ok(());
            }
        }
    }

    fn token(&mut self, at: &Position) -> Result<Token, Error> {
        let rest = self.rest();
        let Some(first) = rest.chars().next() else {
            return Ok(Token::End);
        };
        let in_word = |c: char| c.is_alphanumeric() || c == '_';
        if first.is_ascii_digit() {
            return self.number(at);
        }
        if in_word(first) {
            return Ok(Token::Word(self.take_while(in_word).into()));
        }
        if first == '"' {
            return self.string(at);
        }
        if let Some(name) = rest
            .strip_prefix('\'')
            .and_then(|r| r.split_once('\''))
            .map(|(name, _)| name)
            && !name.is_empty()
            && name.chars().all(in_word)
        {
            for _ in 0..name.chars().count() + 2 {
                self.next();
            }
            return Ok(Token::Quoted(name.into()));
        }
        if first == '#' && rest[1..].starts_with(|c: char| c.is_alphabetic()) {
            self.next();
            return Ok(Token::Directive(self.take_while(in_word).into()));
        }
        let symbol = SYMBOLS.iter().find(|s| rest.starts_with(**s));
        let symbol = symbol.ok_or_else(|| at.error(format!("unexpected character '{first}'")))?;
        for _ in 0..symbol.len() {
            self.next();
        }
        Ok(Token::Symbol(symbol))
    }

    fn number(&mut self, at: &Position) -> Result<Token, Error> {
        let start = self.offset();
        self.take_while(|c| c.is_ascii_digit());
        let mut whole = true;
        let mut after = self.rest().chars();
        if after.next() == Some('.') && after.next().is_some_and(|c| c.is_ascii_digit()) {
            whole = false;
            self.next();
            self.take_while(|c| c.is_ascii_digit());
        }
        let end = self.offset();
        let digits = &self.text[start..end];
        let suffix = self.take_while(char::is_alphanumeric);
        match suffix {
            "" if whole => digits
                .parse()
                .map(Token::Int)
                .map_err(|_| at.error("this number is too large")),
            "" | "d" | "D" => Ok(Token::Double(digits.parse().expect("made of digits"))),
            _ => Err(at.error(format!(
                "Winter does not support numbers ending in '{suffix}'"
            ))),
        }
    }

    fn string(&mut self, at: &Position) -> Result<Token, Error> {
        self.next();
        let mut text = String::new();
        loop {
            match self.next() {
                Some('"') => return Ok(Token::String(text.into())),
                Some('\\') => match self.next() {
                    Some('n') => text.push('\n'),
                    Some('t') => text.push('\t'),
                    Some('r') => text.push('\r'),
                    Some(c @ ('"' | '\\' | '\'')) => text.push(c),
                    _ => return Err(at.error("this text contains an unknown escape")),
                },
                None | Some('\n') => return Err(at.error("this text never ends")),
                Some(c) => text.push(c),
            }
        }
    }
}

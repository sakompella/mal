#![allow(dead_code)]

use crate::types::MalDataType;
use regex::Regex;
use std::{collections::VecDeque, sync::LazyLock};

pub type ReaderResult<T> = Result<T, ReaderError>;

#[derive(thiserror::Error, Debug)]
pub enum ReaderError {
    #[error("Hit End-of-File / right-paren early")]
    EarlyEOF,
}

pub struct Reader {
    tokens: VecDeque<String>,
}

impl Iterator for Reader {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        self.tokens.pop_front()
    }
}

impl Reader {
    pub fn read_str(input: &str) -> ReaderResult<Vec<MalDataType>> {
        let mut instance = Self { tokens: tokenize(input.trim_ascii_end()), };
        let data = instance.read_form()?;
        if let MalDataType::List(v) = data {
            Ok(v)
        } else {
            Ok(vec![data])
        }
    }
    pub fn has_token(&self) -> bool {
        self.peek().is_some()
    }
    fn peek(&self) -> Option<&String> {
        self.tokens.front()
    }
    pub fn read_form(&mut self) -> ReaderResult<MalDataType> {
        let next_token = self.next().ok_or(ReaderError::EarlyEOF)?;
        if matches!(next_token.as_str(), "(") {
            self.read_list()
        } else {
            Ok(Self::read_atom(
                next_token.as_str(),
            ))
        }
    }
    fn read_list(&mut self) -> ReaderResult<MalDataType> {
        let mut these_tokens = vec![];
        loop {
            let next_token = self.peek().map(String::as_str);
            match next_token {
                None => return Err(ReaderError::EarlyEOF),
                Some(")") => {
                    // remove extra `)`
                    self.next();
                    return Ok(MalDataType::List(these_tokens))
                },
                Some(_) => these_tokens.push(self.read_form()?),
            }
        }
    }
    fn read_atom(token: &str) -> MalDataType {
        // QUOTE: Initially, you can just implement numbers (integers) and symbols.
        //        This will allow you to proceed through the next couple of steps.
        //        [S]ymbol types are just an object that contains a single string name value.
        let chars = token.chars();
        let mut symbol = false;

        let mut n = 0_i32;
        #[allow(clippy::cast_possible_wrap)]
        {
            let mut first = true;
            let mut neg = false;
            for c in chars {
                if first {
                    first = false;
                    if c == '-' {
                        neg = true;
                        continue;
                    }
                }
                let i = c as u32;
                if !(ZERO_AS_NUM < i && i < NINE_AS_NUM) { // OUT of digit range
                    symbol = true;
                    break;
                }
                n = n * 10 + (i as i32);
            }
            if !symbol {
                n *= if neg { -1 } else { 1 };
            }
        }

        if symbol {
            MalDataType::Symbol(token.to_string())
        } else {
            MalDataType::Integer(n)
        }
    }
}

const ZERO_AS_NUM: u32 = '0' as u32;
const NINE_AS_NUM: u32 = '9' as u32;

fn tokenize(input: &str) -> VecDeque<String> {
    TOKENIZE_REGEX
        .captures_iter(input)
        .map(|c| c[1].to_string())
        .collect()
}

static TOKENIZE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?x)
        [\s,]* # Matches any number of whitespaces or commas. This is not captured so it
               # will be ignored and not tokenized.
        (~@    # Captures the special two-characters `~@` (tokenized).
        |
        [\[\]{}()'`~^@] # Captures any special single character, one of []{}()'`~^@ (tokenized).
        |
        "(?:\\.|[^\\"])*"? # Starts capturing at a double-quote and stops at the next
                           # double-quote unless it was preceded by a backslash in which case
                           # it includes it until the next double-quote (tokenized). It will
        |                  # also match unbalanced strings (no ending double-quote) which should
                           # be reported as an error.
        ;.* # Captures any sequence of characters starting with ; (tokenized).
        |
        [^\s\[\]{}('"`,;)]*) # Captures a sequence of zero or more non special characters (e.g.
                             # symbols, numbers, "true", "false", and "nil") and is sort of the
                             # inverse of the one above that captures special characters (tokenized).
    "#).unwrap()
});

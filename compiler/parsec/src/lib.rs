/// simple parser combinator module
use std::result::Result;

///  ParseError use ``` str: &'a str```  try to guess corret form
#[derive(Debug)]
pub struct ParseError<'a> {
    pub str: &'a str,
    pub error: String,
}

impl<'a> ParseError<'a> {
    #[inline]
    pub fn new(str: &'a str, error: String) -> Self {
        Self { str, error }
    }
}

pub type ParseResult<'a, T, E = ParseError<'a>> = Result<(T, &'a str), E>;

// use std::iter::Peekable;
// pub struct Input<I> {
//     peekable: Peekable<I>,
//     line: usize;
// col:
// }

/// parser combinator type
pub trait ParsecT<'a, T, E = ParseError<'a>> {
    fn parse(&self, input: &'a str) -> ParseResult<'a, T, E>;

    // #[inline]
    // fn or(&self, g: impl ParsecT<'a, T, E>) -> impl ParsecT<'a, T, E> {
    //     move |input| self.parse(input).or_else(|_| g.parse(input))
    // }

    fn terminated<R>(&self, other: impl ParsecT<'a, R, E>) -> impl ParsecT<'a, T, E> {
        move |input| {
            let (v1, rest1) = self.parse(input)?;
            let (_, rest2) = other.parse(rest1)?;
            Ok((v1, rest2))
        }
    }

    fn preceded<L>(&self, other: impl ParsecT<'a, L, E>) -> impl ParsecT<'a, T, E> {
        move |input| {
            let (_, rest1) = other.parse(input)?;
            let (v2, rest2) = self.parse(rest1)?;
            Ok((v2, rest2))
        }
    }
}

/// impl parser combinator function
impl<'a, T, E, F> ParsecT<'a, T, E> for F
where
    F: Fn(&'a str) -> ParseResult<'a, T, E>,
{
    #[inline]
    fn parse(&self, input: &'a str) -> ParseResult<'a, T, E> {
        (self)(input)
    }
}

/// symbolic function
#[derive(Clone)]
pub struct Op {
    pub symbol: String,
    pub precedence: u32,
}

impl Op {
    pub fn new(symbol: String, precedence: u32) -> Self {
        Self { symbol, precedence }
    }
}

impl<'a> ParsecT<'a, String> for Op {
    #[inline]
    fn parse(&self, input: &'a str) -> ParseResult<'a, String> {
        if input.starts_with(self.symbol.as_str()) {
            Ok((self.symbol.clone(), &input[self.symbol.len()..]))
        } else {
            Err(ParseError::new(
                input,
                format!("need operator {}", self.symbol),
            ))
        }
    }
}

pub fn char_<'a>(c: char) -> impl ParsecT<'a, char> {
    move |input: &'a str| {
        let mut chars = input.chars();
        match chars.next() {
            Some(ch) if ch == c => Ok((ch, chars.as_str())),
            _ => return Err(ParseError::new(input, format!("need char {}", c))),
        }
    }
}

pub fn string_<'a>(s: &'static str) -> impl ParsecT<'a, &'a str> {
    move |input: &'a str| {
        if input.starts_with(s) {
            Ok((&input[0..s.len()], &input[s.len()..]))
        } else {
            Err(ParseError {
                str: input,
                error: format!("want string {}", s),
            })
        }
    }
}

#[inline]
pub fn consumer_<'a>(c: char) -> impl ParsecT<'a, ()> {
    move |input: &'a str| char_(c).parse(input).map(|(_, rest)| ((), rest))
}

pub fn between<'a, P, T, E>(
    left: impl ParsecT<'a, P, E>,
    right: impl ParsecT<'a, P, E>,
    inner: impl ParsecT<'a, T, E>,
) -> impl ParsecT<'a, T, E> {
    move |input: &'a str| {
        let (_, left_rest) = left.parse(input)?;
        let (inner, inner_rest) = inner.parse(left_rest)?;
        let (_, right_rest) = right.parse(inner_rest)?;
        Ok((inner, right_rest))
    }
}

pub fn or<'a, T, E>(
    f: impl ParsecT<'a, T, E>,
    g: impl ParsecT<'a, T, E>,
) -> impl ParsecT<'a, T, E> {
    move |input| f.parse(input).or_else(|_| g.parse(input))
}

#[macro_export]
macro_rules! choice {
    ($p1:expr, $p2:expr) => { or($p1, $p2) };
    ($p1:expr, $p2:expr, $($rest:expr),+) => { or($p1, choice!($p2, $($rest),+)) };
}

pub fn alphabetic_<'a>(input: &'a str) -> ParseResult<'a, char> {
    let mut chars = input.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() => Ok((c, chars.as_str())),
        _ => Err(ParseError {
            str: input,
            error: format!("{} not alphabetic\n^\n", input),
        }),
    }
}

pub fn alphanum_<'a>(input: &'a str) -> ParseResult<'a, char> {
    let mut chars = input.chars();
    match chars.next() {
        Some(c) if c.is_alphanumeric() => Ok((c, chars.as_str())),
        _ => Err(ParseError {
            str: input,
            error: format!("{} not alphanum\n^\n", input),
        }),
    }
}

pub fn num_<'a>(input: &'a str) -> ParseResult<'a, char> {
    let mut chars = input.chars();
    match chars.next() {
        Some(ch) if ch.is_numeric() => Ok((ch, chars.as_str())),
        _ => Err(ParseError {
            str: input,
            error: format!("{} not number\n^\n", input),
        }),
    }
}

pub fn many0<'a, T, E>(f: impl ParsecT<'a, T, E>) -> impl ParsecT<'a, Vec<T>, E> {
    move |str: &'a str| {
        let mut input = str;
        let mut result = Vec::new();
        while let Ok((val, rest)) = f.parse(input) {
            result.push(val);
            input = rest;
        }
        Ok((result, input))
    }
}

pub fn many<'a, T, E>(f: impl ParsecT<'a, T, E>) -> impl ParsecT<'a, Vec<T>, E> {
    move |input| match f.parse(input) {
        Ok((val, mut rest)) => {
            let mut result = Vec::new();
            result.push(val);
            while let Ok((val1, rest1)) = f.parse(rest) {
                result.push(val1);
                rest = rest1;
            }
            Ok((result, rest))
        }
        Err(e) => Err(e),
    }
}

// pub fn try_<'a, T>(f: impl ParsecT<'a, T>, input: &'a str) -> ParseResult<'a, T> {
//     match f.parse(input) {
//         Ok((val, rest)) => Ok((val, rest)),
//         Err(err) => Err(err),
//     }
// }

/// simple parser combinator module
use std::result::Result;

///  ParseError use ``` str: &'a str```  try to guess corret form
#[derive(Debug)]
pub struct ParseError {
    pub line: usize,
    pub col: usize,
    pub error: String,
}

impl ParseError {
    #[inline]
    pub fn new(line: usize, col: usize, error: String) -> Self {
        Self { line, col, error }
    }
}

pub trait Input {
    // type Item;          // 元素的类型，对于 &str 是 char，对于 &[Token] 是 Token
    // type Slice: ?Sized; // 切片类型（例如 str 或 [Token]）

    // /// 获取第一个元素（如果有）
    // fn peek(&self) -> Option<Self::Item>;
    // /// 消费第一个元素
    // fn next(&mut self) -> Option<Self::Item>;
    // /// 获取当前位置的剩余切片（用于报错、查看等）
    // fn rest(&self) -> &Self::Slice;
    // /// 根据长度消费一定数量的元素（返回消费的切片）
    // fn take(&mut self, n: usize) -> Option<&Self::Slice>;
    // /// 保存当前位置（用于回溯）
    // fn checkpoint(&self) -> Self::Checkpoint;
    // /// 恢复到某个检查点
    // fn reset(&mut self, checkpoint: Self::Checkpoint);
    // // 为了效率，还可以有 split_at、slice 等方法
    // type Checkpoint: Clone + Copy; // 通常是 usize 索引
}

pub struct Cursor<'a> {
    pub line: usize,
    pub col: usize,
    pub input: &'a str,
}

impl<'a> Input for Cursor<'a> {
}

impl<'a> Input for &'a str {
//     type Item = char;
//     type Slice = str;
//     type Checkpoint = usize; // 字节索引

//     fn peek(&self) -> Option<char> {
//         self.chars().next()
//     }
//     fn next(&mut self) -> Option<char> {
//         let c = self.chars().next()?;
//         *self = &self[c.len_utf8()..];
//         Some(c)
//     }
//     fn rest(&self) -> &str {
//         self
//     }
//     fn take(&mut self, n: usize) -> Option<&str> {
//         if n == 0 {
//             return Some("");
//         }
//         // 需要按字符个数取，而不是字节数
//         let mut chars = self.chars();
//         let mut end = 0;
//         for _ in 0..n {
//             if let Some(c) = chars.next() {
//                 end += c.len_utf8();
//             } else {
//                 return None;
//             }
//         }
//         let (taken, rest) = self.split_at(end);
//         *self = rest;
//         Some(taken)
//     }
//     fn checkpoint(&self) -> usize {
//         self.as_ptr() as usize // 更简单：用字节偏移
//         // 真实实现中可用一个封装结构保存偏移量
//     }
//     fn reset(&mut self, checkpoint: usize) {
//         *self = unsafe { std::str::from_utf8_unchecked(&self.as_bytes()[checkpoint..]) };
//     }
}

impl<'a, T: Copy> Input for &'a [T] {
//     type Item = T;
//     type Slice = [T];
//     type Checkpoint = usize; // 索引

//     fn peek(&self) -> Option<T> {
//         self.first().copied()
//     }
//     fn next(&mut self) -> Option<T> {
//         if self.is_empty() { None } else {
//             let item = self[0];
//             *self = &self[1..];
//             Some(item)
//         }
//     }
//     fn rest(&self) -> &[T] {
//         self
//     }
//     fn take(&mut self, n: usize) -> Option<&[T]> {
//         if n > self.len() { None } else {
//             let (taken, rest) = self.split_at(n);
//             *self = rest;
//             Some(taken)
//         }
//     }
//     fn checkpoint(&self) -> usize {
//         self.as_ptr() as usize // 或者直接用 len 差？
//     }
//     fn reset(&mut self, checkpoint: usize) {
//         // 需要从原始切片恢复，所以建议内部保存原始切片和当前偏移
//         unimplemented!("需存储原始切片和偏移，而不是仅仅 &[T]")
//     }
}

pub type ParseResult<I: Input, T, E = ParseError> = Result<(T, I), E>;


/// parser combinator type
pub trait ParsecT<I: Input, T, E = ParseError> {
    fn parse(&self, input: I) -> ParseResult<I, T, E>;

    // #[inline]
    // fn or(&self, g: impl ParsecT<'a, T, E>) -> impl ParsecT<'a, T, E> {
    //     move |input| self.parse(input).or_else(|_| g.parse(input))
    // }

    fn terminated<R>(&self, other: impl ParsecT<I, R, E>) -> impl ParsecT<I, T, E> {
        move |input| {
            let (v1, rest1) = self.parse(input)?;
            let (_, rest2) = other.parse(rest1)?;
            Ok((v1, rest2))
        }
    }

    fn preceded<L>(&self, other: impl ParsecT<I, L, E>) -> impl ParsecT<I, T, E> {
        move |input| {
            let (_, rest1) = other.parse(input)?;
            let (v2, rest2) = self.parse(rest1)?;
            Ok((v2, rest2))
        }
    }
}

/// impl parser combinator function
impl<I, T, E, F> ParsecT<I, T, E> for F
where
    F: Fn(I) -> ParseResult<I, T, E>,
    I: Input
{
    #[inline]
    fn parse(&self, input: I) -> ParseResult<I, T, E> {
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

impl<'a> ParsecT<&'a str, String> for Op {
    #[inline]
    fn parse(&self, input: &'a str) -> ParseResult<&'a str, String> {
        // let c = input.next();
        // if let Some(i)  == c {

        // }
       // if let Some(c) == input.next() && self.symbol == c {
        if input.starts_with(self.symbol.as_str()) {
            Ok((self.symbol.clone(), &input[self.symbol.len()..]))
        } else {
            Err(ParseError::new(
                0,0,
                format!("need operator {}", self.symbol),
            ))
        }
    }
}

pub fn char_<'a>(c: char) -> impl ParsecT<&'a str, char> {
    move |input: &'a str| {
        let mut chars = input.chars();
        match chars.next() {
            Some(ch) if ch == c => Ok((ch, input)),
            _ => return Err(ParseError::new(0,0, format!("need char {}", c))),
        }
    }
}

pub fn string_<'a>(s: &'static str) -> impl ParsecT<&'a str, &'a str> {
    move |input: &'a str| {
        if input.starts_with(s) {
            Ok((&input[0..s.len()], &input[s.len()..]))
        } else {
            Err(ParseError {
                line: 0,
                col: 0,
                error: format!("want string {}", s),
            })
        }
    }
}

#[inline]
pub fn consumer_<'a>(c: char) -> impl ParsecT<&'a str, ()> {
    move |input: &'a str| char_(c).parse(input).map(|(_, rest)| ((), rest))
}

pub fn between<I: Input, T, E> (
    left: impl ParsecT<I, T, E>,
    right: impl ParsecT<I, T, E>,
    inner: impl ParsecT<I, T, E>,
) -> impl ParsecT<I, T, E> {
    move |input| {
        let (_, left_rest) = left.parse(input)?;
        let (inner, inner_rest) = inner.parse(left_rest)?;
        let (_, right_rest) = right.parse(inner_rest)?;
        Ok((inner, right_rest))
    }
}

pub fn or<I: Input + Copy, T, E>(
    f: impl ParsecT<I, T, E>,
    g: impl ParsecT<I, T, E>,
) -> impl ParsecT<I, T, E> {
    move |input| f.parse(input).or_else(|_| g.parse(input))
}

#[macro_export]
macro_rules! choice {
    ($p1:expr, $p2:expr) => { or($p1, $p2) };
    ($p1:expr, $p2:expr, $($rest:expr),+) => { or($p1, choice!($p2, $($rest),+)) };
}

pub fn alphabetic_<'a>(input: &'a str) -> ParseResult<&'a str, char> {
    let mut chars = input.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() => Ok((c, chars.as_str())),
        _ => Err(ParseError {
            line: 0,
            col: 0,
            error: format!("{} not alphabetic\n^\n", input),
        }),
    }
}

pub fn alphanum_<'a>(input: &'a str) -> ParseResult<&'a str, char> {
    let mut chars = input.chars();
    match chars.next() {
        Some(c) if c.is_alphanumeric() => Ok((c, chars.as_str())),
        _ => Err(ParseError {
            line: 0,
            col: 0,
            error: format!("{} not alphanum\n^\n", input),
        }),
    }
}

pub fn num_<'a>(input: &'a str) -> ParseResult<&'a str, char> {
    let mut chars = input.chars();
    match chars.next() {
        Some(ch) if ch.is_numeric() => Ok((ch, chars.as_str())),
        _ => Err(ParseError {
            line: 0,
            col: 0,
            error: format!("{} not number\n^\n", input),
        }),
    }
}

pub fn many0<I: Input + Copy, T, E>(f: impl ParsecT<I, T, E>) -> impl ParsecT<I, Vec<T>, E> {
    move |mut input| {
        let mut result = Vec::new();
        while let Ok((val, rest)) = f.parse(input) {
            result.push(val);
            input = rest;
        }
        Ok((result, input))
    }
}

pub fn many<I: Input + Copy, T, E>(f: impl ParsecT<I, T, E>) -> impl ParsecT<I, Vec<T>, E> {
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

// // pub fn try_<'a, T>(f: impl ParsecT<'a, T>, input: &'a str) -> ParseResult<'a, T> {
// //     match f.parse(input) {
// //         Ok((val, rest)) => Ok((val, rest)),
// //         Err(err) => Err(err),
// //     }
// // }

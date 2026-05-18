use parsec::*;
use yf_syntax::reserved;
use yf_syntax::token::*;
/// identifier parser
///
/// [a-z|A-Z]([a-z|A-Z|0-9|_])*
pub fn ident_<'a>(input: &'a str) -> ParseResult<&'a str, String> {
    let (head, rest) = alphabetic_(input)?;
    let (tail, ident_rest) = many0(or(alphanum_, char_('_'))).parse(rest)?;

    let ident: String = std::iter::once(head).chain(tail).collect();

    if let Some(word) = reserved(&ident) {
        Err(ParseError {
            line: 0,
            col: 0,
            error: format!("unexpected identifier {}", word),
        })
    } else {
        Ok((ident, ident_rest))
    }
}

pub fn ident<'a>(input: &'a str) -> ParseResult<&'a str, Token> {
    let (head, rest) = alphabetic_(input)?;
    let (tail, ident_rest) = many0(or(alphanum_, char_('_'))).parse(rest)?;

    let ident: String = std::iter::once(head).chain(tail).collect();

    if let Some(word) = reserved(&ident) {
        Err(ParseError {
            line: 0,
            col: 0,
            error: format!("unexpected identifier {}", word),
        })
    } else {
        Ok((Token::Identifier(Ident { name: ident }), ident_rest))
    }
}

pub fn lit_num<'a>(input: &'a str) -> ParseResult<&'a str, Token> {
    // let (n, rest) = num_(input)?;
    let (num_ctx, rest) = many(num_).parse(input)?;
    Ok((
        Token::Literal(Lit::Numeric(Numeric {
            val: String::from_iter(num_ctx),
        })),
        rest,
    ))
}

pub fn lit_str<'a>(input: &'a str) -> ParseResult<&'a str, Token> {
    let (_, rest) = char_('"').parse(input)?;
    let (ctx, rest) = many0(alphanum_).parse(rest)?;
    let (_, rest) = char_('"').parse(rest)?;
    Ok((
        Token::Literal(Lit::Str(Str {
            val: String::from_iter(ctx.iter()),
        })),
        rest,
    ))
}

pub fn lexem_parse<'a>(input: &'a str) -> ParseResult<&'a str, Token> {
    ident(input)
        .or_else(|_| lit_str(input))
        .or_else(|_|
            Err(ParseError {
            line: 0,
            col: 0,
            error: "unkown token".to_string(),
            }))
}

pub struct Lexer {
    pub src: String,
}

impl Lexer {
    pub fn new(src: String) -> Self {
        Self { src }
    }

    pub fn tokens(&self) -> Result<Vec<Token>, ParseError> {
        let mut src_ref = self.src.as_str();

        let mut ret = Vec::new();

        while !src_ref.is_empty() {
            let (lexem, rest) = lexem_parse(src_ref)?;
            ret.push(lexem);
            src_ref = rest;
        }

        Ok(ret)
    }
}

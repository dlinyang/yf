use tinyparsec::parsec::*;
use tinyparsec::text::*;
use crate::syntax::base::*;

/// identifier parser
///
/// [a-z|A-Z]([a-z|A-Z|0-9|_])*
pub fn ident(src: Text) -> ParseResult<Text, Token<String>> {
    let (head, rest) = alphabetic(src)?;
    let (tail, rest) = many0(alphanum.or(char_pc('_'))).parse(rest)?;

    let ident: String = std::iter::once(head).chain(tail).map(|x| x.inner).collect();

    reserved(&ident).map_err(|err| ParseError::new(err))?;

    Ok((Token::new(ident, src.text_pos), rest))
}

pub fn define_symbol(src: Text) -> ParseResult<Text, Token<String>> {
    many(char_fn_pc(|ch| valid_symbol_char(ch)))
        .preceded(char_pc('_'))
        .terminated(char_pc('_'))
        .parse(src)
        .map(|(s, rest)| (Token::new(s.iter().map(|x| x.inner).collect(), src.text_pos), rest))
}

pub fn type_name_ident(src: Text) -> ParseResult<Text, Token<String>> {
    let (head, rest) = char_fn_pc(|x| x.is_alphabetic() && x.is_uppercase()).parse(src)?;
    let (tail, rest) = many0(alphanum.or(char_pc('_'))).parse(rest)?;
    let type_ident = std::iter::once(head).chain(tail).map(|x| x.inner).collect();
    Ok((Token::new(type_ident, src.text_pos), rest))
}

pub fn type_var_ident(src: Text) -> ParseResult<Text, Token<String>> {
    let (head, rest) = char_fn_pc(|x| x.is_alphabetic() && x.is_lowercase()).parse(src)?;
    let (tail, rest) = many0(num).parse(rest)?;
    let type_ident = std::iter::once(head).chain(tail).map(|x| x.inner).collect();
    Ok((Token::new(type_ident, src.text_pos), rest))
}

// TODO: need more valid symbol char
fn valid_symbol_char(ch: char) -> bool {
    match ch {
        '+' | '-' | '*' | '/' | '$' => true,
        _ => false
    }
}

pub fn valid_symbol(src: Text) -> ParseResult<Text, Token<String>> {
    many(char_fn_pc(|c| valid_symbol_char(c)))
        .parse(src)
        .map(|(x, rest)| (Token::new(x.iter().map(|c| c.inner).collect(), src.text_pos), rest))
}

// interger
pub fn lit_num(src: Text) -> ParseResult<Text, Token<String>> {
    let (sign_opt, rest) = char_pc('-').optional(src);
    let (num, rest) = many(num).parse(rest)?;
    let ret: String = if let Some(sign) = sign_opt {
        std::iter::once(sign).chain(num).map(|x| x.inner).collect()
    }
    else {
        num.iter().map(|x| x.inner).collect()
    };

    Ok((Token::new(ret, src.text_pos), rest))
}

pub fn lit_float(src: Text) -> ParseResult<Text, Token<String>> {
    let (sign_opt, rest) = char_pc('-').optional(src);
    let (num_i, rest) = many(num).parse(rest)?;
    let (dot, rest) = char_pc('.').parse(rest)?;
    let (num_t, rest) = many0(num).parse(rest)?;
    let mut ret = String::new();
    if let Some(sign) = sign_opt {
        ret.push(sign.inner);
    }
    for i in num_i {
        ret.push(i.inner);
    }
    ret.push(dot.inner);
    for t in num_t {
        ret.push(t.inner);
    }
    Ok((Token::new(ret, src.text_pos), rest))
}

//
pub fn lit_str(src: Text) -> ParseResult<Text, Token<String>> {
    // only normal string
    // TODO: escape character support
    str_fn_pc(|str| str.find(|x| x == '"').unwrap_or_default())
        .preceded(char_pc('"'))
        .terminated(char_pc('"'))
        .parse(src)
        .map(|(str, rest)| (str.covert(|s| s.to_string()),rest))
}

pub fn symbol(src: Text) -> ParseResult<Text, Token<char>> {
    char_fn_pc(|c| c.is_ascii_punctuation()).parse(src)
}

pub fn ws(src: Text) -> ParseResult<Text, ()> {
    char_fn_pc(|x| x == ' ' || x == '\t' || x == '\r').parse(src).map(|(_, rest)| ((), rest))
}

#[inline]
pub fn bracket_helper<'a, T>(l: char, r: char, inner: impl ParsecT<Text<'a>, T> ) -> impl ParsecT<Text<'a>, T> {
    move |input|{
        inner
            .preceded(lexeme(ws,char_pc(l)))
            .terminated(lexeme(ws,char_pc(r)))
            .parse(input)
    }
}

pub fn bracket<'a, T>(f: impl ParsecT<Text<'a>, T>) -> impl ParsecT<Text<'a>, T> {
    bracket_helper('[', ']', f)
}

pub fn paren<'a, T>(f: impl ParsecT<Text<'a>, T>) -> impl ParsecT<Text<'a>, T> {
    bracket_helper('(', ')', f)
}

pub fn braces<'a, T>(f: impl ParsecT<Text<'a>, T>) -> impl ParsecT<Text<'a>, T> {
    bracket_helper('{', '}', f)
}

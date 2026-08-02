use tinyparsec::choice;
use tinyparsec::parsec::*;
use tinyparsec::text::*;
// use yf_syntax::stmt::*;
// use yf_syntax::expr::*;
use crate::syntax::base::*;

use super::lexer::*;

/// parse variant
pub fn parse_var(src: Text) -> ParseResult<Text, Var> {
    lexeme(ws, ident)
        .parse(src)
        .map(|(ident, rest)| (Var::new(ident.inner), rest))
}

/// parse literal;
pub fn parse_lit(src: Text) -> ParseResult<Text, Literal> {
    choice!(parse_lit_str, parse_lit_float, parse_lit_num)
        .parse(src)
}

fn parse_lit_num(src: Text) -> ParseResult<Text, Literal> {
    lexeme(ws, lit_num).parse(src).map(|(x, rest)| (Literal::Integer(x.inner), rest))
}

fn parse_lit_str(src: Text) -> ParseResult<Text, Literal> {
    lexeme(ws, lit_str).parse(src).map(|(x, rest)| (Literal::Str(x.inner),rest))
}

fn parse_lit_float(src: Text) -> ParseResult<Text, Literal> {
    lexeme(ws, lit_float).parse(src).map(|(x,rest)| (Literal::Float(x.inner), rest))
}

pub fn parse_tuple(src: Text) -> ParseResult<Text, Tuple> {
    braces(many0(parse_tuple_term)).parse(src).map(|(x, rest)| (Tuple::from(x), rest))
}

fn parse_tuple_term(src: Text) -> ParseResult<Text, TupleTerm> {
    choice!(parse_tuple_term_lit,parse_tuple_term_var).parse(src)
}

fn parse_tuple_term_var(src: Text) -> ParseResult<Text, TupleTerm> {
    parse_var(src).map(|(x,rest)| (TupleTerm::Var(x),rest))
}

fn parse_tuple_term_lit(src: Text) -> ParseResult<Text, TupleTerm> {
    parse_lit(src).map(|(x,rest)| (TupleTerm::Lit(x),rest))
}

fn type_name(src: Text) -> ParseResult<Text, TypeKind> {
    lexeme(ws, type_name_ident).parse(src).map(|(name, rest)| (TypeKind::Ty(name.inner),rest))
}

fn type_var(src: Text) -> ParseResult<Text, TypeKind> {
    lexeme(ws, type_var_ident).parse(src).map(|(ident, rest)| (TypeKind::Var(ident.inner),rest))
}

pub fn parse_type(src: Text) -> ParseResult<Text, TypeKind> {
    // T => (t -> t) | t -> T | t
    // (t -> t)
    // t -> T | t
    let (ty, rest) = paren(parse_type).or(type_name.or(type_var)).parse(src)?;
    let (arrow_opt, rest) = lexeme(ws, str_pc("->")).optional(rest);
    if let Some(_) = arrow_opt {
        let (ty_t, rest) = parse_type(rest)?;
        Ok((TypeKind::arrow(ty, ty_t), rest))
    } else {
        Ok((ty, rest))
    }
}

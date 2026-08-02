pub mod lexer;
pub mod base;
pub mod expr;
pub mod stmt;

use tinyparsec::{parsec::*, text::*};
use lexer::*;
use stmt::*;
use crate::syntax::stmt::*;

#[derive(Debug)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

pub fn parser(src: impl AsRef<str>) -> Result<Program, ParseError> {
    let mut src = Text::new(src.as_ref(), TextPos::default());
    let mut ret = Vec::new();

    while src.inner.len() > 0 {
        let (_, rest) = many0(
            parse_empty_line.or(parse_comment_line)
        ).parse(src)?;
        if rest.inner.len() == 0 {
            break;
        }
        let (op, rest) = parse_infixl.or(parse_infixr).optional(rest);
        if let Some(op) = op {
            expr::push_op(op);
            src = rest;
        }
        else {
        let (stmt, rest) = parse_stmt(rest)?;
        ret.push(stmt);
        src = rest;
        }
    }

    Ok(Program { stmts: ret })
}

fn parse_empty_line(src: Text) -> ParseResult<Text, ()> {
    // eprintln!("parse empty {}", src.text_pos);
    many0(ws).then(newline).parse(src)
}

fn parse_comment_line(src: Text) -> ParseResult<Text, ()> {
    // eprintln!("parse comment {}", src.text_pos);
    many0(ws)
        .then(str_pc("//"))
        .then(many0(char_fn_pc(|x| x != '\n')))
        .then(newline.or(end))
        .parse(src)
}

fn parse_infixl(src: Text) -> ParseResult<Text, Op> {
    let (_, rest) = lexeme(ws, str_pc("infixl")).parse(src)?;
    let (name, rest) = lexeme(ws, define_symbol).parse(rest)?;
    let (precedence, rest) = lexeme(ws, char_fn_pc(|x| x.is_ascii_hexdigit())).parse(rest)?;
    let precedence = precedence.inner.to_digit(16).unwrap();
    Ok((Op::new(name.inner, precedence, Assoc::Left), rest))
}

fn parse_infixr(src: Text) -> ParseResult<Text, Op> {
    let (_, rest) = lexeme(ws, str_pc("infixr")).parse(src)?;
    let (name, rest) = lexeme(ws, define_symbol).parse(rest)?;
    let (precedence, rest) = lexeme(ws, char_fn_pc(|x| x.is_ascii_hexdigit())).parse(rest)?;
    let precedence = precedence.inner.to_digit(16).unwrap();
    Ok((Op::new(name.inner, precedence, Assoc::Right), rest))
}

pub fn parse_import(src: Text) -> ParseResult<Text, String> {
    let (_, rest) = lexeme(ws, str_pc("import")).parse(src)?;
    let (_, rest) = ws(rest)?;
    todo!()
}

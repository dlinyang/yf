pub mod lexer;
pub mod base;
pub mod expr;
pub mod stmt;

use std::collections::HashMap;

use tinyparsec::{parsec::*, text::*};
use crate::lexer::*;
use crate::stmt::*;
use yf_syntax::stmt::*;

#[derive(Debug)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

pub fn parser(src: impl AsRef<str>) -> Result<Program, ParseError> {
    let mut src = Text::new(src.as_ref(), TextPos::default());
    let mut ret = Vec::new();

    while src.inner.len() > 0 {
        let (_, rest) = many0(parse_empty_line.or(parse_comment_line)).parse(src)?;
        let (stmt, rest) = parse_stmt(rest)?;
        eprintln!("parseing: {:?}", stmt);
        ret.push(stmt);
        src = rest;
    }

    Ok(Program { stmts: ret })
}

fn parse_empty_line(src: Text) -> ParseResult<Text, ()> {
    many0(ws).then(newline.or(end)).parse(src)
}

fn parse_comment_line(src: Text) -> ParseResult<Text, ()> {
    many0(ws)
        .then(char_pc(';'))
        .then(many0(char_fn_pc(|x| x != '\n')))
        .then(newline.or(end))
        .parse(src)
}

pub struct SymbolTable {
    fn_types: HashMap<String, TypeDecl>,
    //TODO
}

impl SymbolTable {
    pub fn new(program: &Program) -> Self {
        // parse all fn type decl
        for stmt in &program.stmts {
            println!("stmt: {:?}", stmt);
            match stmt {
                Stmt::FnDecl(_, vars, expr) => {},
                Stmt::FnTypeDecl(type_decl) => {},
                Stmt::Let(_, expr) => {},
                Stmt::Expr(expr) => {},
            }
        }

        //type inference
        todo!()
    }

}

use super::lexer::*;
use super::base::*;
use super::expr::*;
use crate::syntax::stmt::*;
use tinyparsec::choice;
use tinyparsec::parsec::*;
use tinyparsec::text::*;

pub fn parse_stmt(src: Text) -> ParseResult<Text, Stmt> {
    choice!(
        parse_ty_decl_stmt,
        parse_fn_decl_stmt,
        parse_let_bind
    )
    .terminated(lexeme(ws, newline.or(end)))
    .parse(src)
}

fn parse_ty_decl_stmt(src: Text) -> ParseResult<Text, Stmt> {
    let (name, rest) = lexeme(
        ws, ident.or(define_symbol)
    ).parse(src)?;
    eprintln!("{:?}", name);
    let (_, rest) = lexeme(ws, char_pc(':')).parse(rest)?;
    let (ty, rest) = parse_type(rest)?;
    Ok((Stmt::FnTypeDecl(TypeDecl { name: name.inner, ty }), rest))
}

fn parse_fn_decl_stmt(src: Text) -> ParseResult<Text, Stmt> {
    let (name, rest) = lexeme(ws, valid_symbol.or(ident)).parse(src)?;
    let (params, rest) = many0(parse_var).parse(rest)?;
    let (_, rest) = lexeme(ws, char_pc('=')).parse(rest)?;
    let (expr, rest) = parse_expr(rest)?;
    Ok((Stmt::FnDecl(name.inner, params, expr),rest))
}

/// let statement parser
/// ```
/// let_stmt ::= let var = expr
/// ```
fn parse_let_bind(src: Text) -> ParseResult<Text, Stmt> {
    let (_,rest) = lexeme(ws, str_pc("let"))
        .terminated(ws)
        .parse(src)?;

    let (name,rest) = lexeme(ws, ident).terminated(ws).parse(rest)?;
    let (_,rest) = lexeme(ws, char_pc('=')).parse(rest)?;
    let (expr, rest) = parse_expr(rest)?;
    Ok((Stmt::Let(name.inner, expr),rest))
}

pub fn parse_import_decl(src: Text) -> ParseResult<Text, ImportDecl> {
    let (_,rest) = lexeme(ws, str_pc("import")).terminated(ws).parse(src)?;
    todo!()
}

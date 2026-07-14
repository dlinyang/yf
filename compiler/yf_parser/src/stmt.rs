use crate::lexer::*;
use crate::base::*;
use crate::expr::*;
// use yf_syntax::base::*;
// use yf_syntax::expr::*;
use yf_syntax::stmt::*;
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
    let (name, rest) = lexeme(ws, ident).parse(src)?;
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

// pub fn expr_stmt_<'a>(input: &'a str) -> ParseResult<&'a str, Stmt> {
//     let (val, rest) = expr_(input)?;
//     Ok((Stmt::Expr(val), rest))
// }

// // parser
// pub fn parser<'a>(input: &'a str) -> ParseResult<&'a str, Stmt> {
//     choice!(
//         fn_decl_parser,
//         type_decl,
//         let_bind_,
//         expr_stmt_
//     ).parse(input)
// }

// pub fn test_parser<'a, T, E>(f: impl ParsecT<&'a str, T, E>, input: &'a str)
// where
//     T: Debug,
//     E: Debug
// {
//     match f.parse(input) {
//         Ok((x, rest)) => println!("parsed: {:?} {}", x, rest),
//         Err(err) => println!("error: {:?}", err),
//     }
// }

// #[derive(Debug, Default)]
// pub struct SymbolTable {
//     pub varbinds: HashMap<String, Expr>,
//     pub vartypes: HashMap<String, TypeKind>,
// }

// #[derive(Debug, Default)]
// pub struct TypeFind {
//     pub symbol_table: SymbolTable,
// }

// impl TypeFind {
//     pub fn excute(&mut self,  stmt: &Stmt) {
//         match stmt {
//             Stmt::Let(var, expr) => {
//                 //
//             },
//             Stmt::TypeDecl(name, ty_decl) => {
//                 //
//             },
//             Stmt::Expr(expr) => {
//               //
//             },
//             Stmt::FnDecl(_,_, _) => todo!(),
//         }
//     }
// }

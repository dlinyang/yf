use std::cell::RefCell;
use super::base::*;
use super::lexer::*;
use tinyparsec::choice;
use tinyparsec::parsec::*;
use tinyparsec::text::*;
use crate::syntax::base::*;
use crate::syntax::expr::*;

pub fn parse_expr(src: Text) -> ParseResult<Text, Expr> {
    choice!(
        parse_lambda_expr,
        parse_apply_expr,
        parse_m_expr,
        parse_lit_expr,
        parse_var_expr
    )
    .parse(src)
}

/// lambda
/// ```
///  lambda ::= \ lambda_params -> expr
/// ```
fn parse_lambda_expr(src: Text) -> ParseResult<Text, Expr> {
    parse_lambda(src).map(|(lambda, rest)| (Expr::Lambda(lambda), rest))
}

fn parse_lambda(src: Text) -> ParseResult<Text, Lambda> {
    let (_, rest) = lexeme(ws, char_pc('\\')).parse(src)?;
    let (params, rest) = many0(parse_var).parse(rest)?;
    let (_, rest) = lexeme(ws, str_pc("->")).parse(rest)?;
    let (expr, rest) = parse_expr(rest)?;
    Ok((Lambda::new(params, expr), rest))
}

fn parse_lit_expr(src: Text) -> ParseResult<Text, Expr> {
    parse_lit(src).map(|(lit, rest)| (Expr::Lit(lit), rest))
}

fn parse_var_expr(src: Text) -> ParseResult<Text, Expr> {
    parse_var(src).map(|(var, rest)| (Expr::Var(var), rest))
}

thread_local! {
    static OPS: RefCell<Vec<Op>> = RefCell::new(Vec::new());
}

fn parse_m_expr(src: Text) -> ParseResult<Text, Expr> {
    OPS.with(|ops| {
        parse_m_expr_help(src, ops.borrow().as_slice(), 0)
    })
}

pub fn push_op(op: Op) {
    OPS.with_borrow_mut(|ops|{ops.push(op);});
}

fn parse_apply_call_lambda(src: Text) -> ParseResult<Text, ApplyCall> {
    paren(parse_lambda).parse(src).map(|(x, rest)| (ApplyCall::Lambda(x), rest))
}

fn parse_apply_call_name(src: Text) -> ParseResult<Text, ApplyCall> {
    parse_var(src).map(|(x, rest)| (ApplyCall::FnName(x),rest))
}

fn parse_apply_call_symbol(src: Text) -> ParseResult<Text, ApplyCall> {
    valid_symbol(src).map(|(x, rest)| (ApplyCall::FnName(Var::new(x.inner)),rest))
}

fn parse_m_expr_help<'a, 'b>(
    src: Text<'a>,
    ops: &'b [Op],
    min_prec: u32,
) -> ParseResult<Text<'a>, Expr> {
    let (mut left_expr, mut rest) = choice!(parse_var_expr, parse_lit_expr).parse(src)?;

    loop {
        let mut match_opt = None;

        for op in ops {
            if let Ok((_, op_rest)) = lexeme(ws, str_pc(op.symbol.as_str())).parse(rest) {
                if op.precedence >= min_prec {
                    rest = op_rest;
                    match_opt = Some(op);
                } else {
                    break;
                }
            }
        }

        match match_opt {
            Some(op) => {
                let next_prec = if op.associate == Assoc::Left { op.precedence + 1} else { op.precedence };
                let (right_expr, right_rest) = parse_m_expr_help(rest, ops, next_prec)?;
                let op_call = ApplyCall::FnName(Var::new(op.symbol.clone()));
                left_expr = Expr::Apply(op_call, vec![left_expr,right_expr]);
                rest = right_rest;
            }
            None => break,
        }
    }

    Ok((left_expr, rest))
}

// apply ::= var params
pub fn parse_apply_expr(src: Text) -> ParseResult<Text, Expr> {
    // function or lambda
    let (func, rest) = choice!(
        parse_apply_call_lambda,
        paren(parse_apply_call_symbol),
        parse_apply_call_name
    ).parse(src)?;

    let (params, rest) = many(
        choice!(
            parse_var_expr,
            parse_lit_expr,
            paren(parse_lambda_expr)
        )).parse(rest)?;
    eprintln!("parse aplly end");
    // param -> ident |  lit | (lambda)
    Ok((Expr::Apply(func, params), rest))
}

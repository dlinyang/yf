use std::{collections::HashMap, fmt::Debug};
use parsec::*;
use yf_syntax::*;

/// identifier parser
///
/// [a-z|A-Z]([a-z|A-Z|0-9|_])*
pub fn ident_<'a>(input: &'a str) -> ParseResult<'a, String> {
    let (head, rest) = alphabetic_(input)?;
    let (tail, ident_rest) = many0(or(alphanum_, char_('_'))).parse(rest)?;

    let ident: String = std::iter::once(head).chain(tail).collect();

    if let Some(word) = reserved(&ident) {
        Err(ParseError { str: input, error: format!("unexpected identifier {}", word) })
    } else {
        Ok((ident, ident_rest))
    }
}

/// variant parser
pub fn var_<'a>(input: &'a str) -> ParseResult<'a, Expr> {
    let (id, id_rest) = ident_(input)?;
    Ok((Expr::Var(id), id_rest))
}

/// pub fn lit_integer();
pub fn lit_<'a>(input: &'a str) -> ParseResult<'a, Expr> {
    let (head, rest) = num_(input)?;
    let (tail, lit_rest) = many0(num_).parse(rest)?;

    let literal: String = std::iter::once(head).chain(tail).collect();

    Ok((Expr::Lit(literal), lit_rest))
}

pub fn ws<'a>(input: &'a str) -> ParseResult<'a, u32> {
    many0(char_(' ')).parse(input).map(|(ws_vec, rest)| (ws_vec.len() as u32, rest))
}

#[inline]
pub fn atom_term<'a>(input: &'a str) -> ParseResult<'a, Expr> {
    or(var_, lit_).parse(input)
}

pub fn reserved_ops() -> Vec<Op> {
    vec![Op::new("+".to_string(), 0), Op::new("-".to_string(), 0),
    Op::new("*".to_string(), 1), Op::new("/".to_string(), 0)]
}

pub fn bracket<'a, T>(l: char, r: char, inner: impl ParsecT<'a, T> ) -> impl ParsecT<'a, T> {
    move |input: _|{
        inner
            .preceded(char_(r))
            .preceded(ws)
            .terminated(ws)
            .terminated(char_(l))
            .parse(input)
    }
    // move |input: &'a str| {
    //     let (_, mut l_rest) = char_(l).parse(input)?;
    //     l_rest = l_rest.trim_start();
    //     let (val, mut inner_rest) = inner.parse(l_rest)?;
    //     inner_rest = inner_rest.trim_start();
    //     let (_, r_rest) = char_(r).parse(inner_rest)?;
    //     Ok((val, r_rest))
    // }
}

/// lambda parameters
/// ```
/// lambda_params ::= var lambda_params | var
/// ```
pub fn lambda_params_<'a>(input: &'a str) -> ParseResult<'a, Vec<Expr>> {
    let (term, mut rest) = var_(input)?;
    rest = rest.trim_start();
    let mut result = Vec::new();
    result.push(term);
    if let Ok((mut terms, end)) = lambda_params_(rest) {
        result.append(&mut terms);
        rest = end;
    }
    Ok((result, rest))
}

/// lambda
/// ```
///  lambda ::= \ lambda_params -> expr
/// ```
pub fn lambda_<'a>(input: &'a str) -> ParseResult<'a, Expr> {
    let (_, mut lambda_rest) = char_('\\').parse(input)?;
    lambda_rest = lambda_rest.trim_start();
    let (params, mut params_rest) = lambda_params_(lambda_rest)?;
    params_rest = params_rest.trim_start();
    let (_,mut arrow_rest) = string_("->").parse(params_rest)?;
    arrow_rest = arrow_rest.trim_start();
    let (ops_expr, rest) = or(ops_expr_(reserved_ops()), lambda_).parse(arrow_rest)?;
    let mut param_names = Vec::new();
    for param in params {
        if let Expr::Var(name) = param {
            param_names.push(name);
        }
        else {
            return Err(ParseError { str: lambda_rest, error: format!("lambda expression parameter must be variant {:?}", param) });
        }
    }
    Ok((Expr::Lambda(param_names, Box::new(ops_expr)), rest))
}

pub fn ops_expr_<'a>(ops: Vec<Op>) -> impl ParsecT<'a, Expr> {
    move |input: &'a str| {
        let own_ops = ops.clone();
        fn inner_expr<'a>(
            input: &'a str,
            ops: &Vec<Op>,
            min_prec: u32,
        ) -> ParseResult<'a, Expr> {
            let (mut left_expr, mut rest) = or(
                bracket('(', ')', expr_),
                atom_term
            ).parse(input)?;

            rest = rest.trim_start();

            loop {
                let current_input = rest;
                let mut match_op = None;

                for op in ops {
                    if let Ok((_, op_rest)) = op.parse(current_input) {
                        if op.precedence >= min_prec {
                            match_op = Some((op, op_rest));
                            break;
                        } else {
                            rest = current_input;
                            break;
                        }
                    }
                }

                match match_op {
                    Some((op, mut op_rest)) => {
                        op_rest = op_rest.trim_start();
                        let (right_val, right_rest) = inner_expr(op_rest, &ops, min_prec + 1)?;
                        left_expr = Expr::Op(op.symbol.clone(), Box::new(left_expr), Box::new(right_val));
                        rest = right_rest;
                    },
                    None => break,
                }
            }

            Ok((left_expr, rest))
        }

        inner_expr(input, &own_ops, 0)
    }
}

/// parameters
/// ```
///  params ::= param params | param
/// ```
pub fn params_<'a>(input: &'a str) -> ParseResult<'a, Vec<Expr>> {
    // param :: = ( expr ) | lit | var
    let (term, mut rest) = or(
        bracket('(', ')', expr_),
        atom_term
    ).parse(input)?;
    rest = rest.trim_start();
    let mut result = Vec::new();
    result.push(term);
    // params
    if let Ok((mut terms, end)) = params_(rest) {
        result.append(&mut terms);
        rest = end;
    }
    Ok((result, rest))
}

// apply ::= var params
pub fn apply_<'a>(input: &'a str) -> ParseResult<'a, Expr> {
    // function name
    let (var, mut var_rest) = var_(input)?;
    var_rest = var_rest.trim_start();
    let (params, rest) = params_(var_rest)?;
    // param -> ident |  lit | lambda
    Ok((Expr::Apply(Box::new(var), params),rest))
}

pub fn expr_<'a>(input: &'a str) -> ParseResult<'a, Expr> {
    // try lambda
    lambda_(input)
        //try apply
        .or_else(|_| apply_(input))
        // try infix ops
        .or_else(|_| ops_expr_(reserved_ops()).parse(input))
        // try lit
        .or_else(|_| lit_(input))
}

/// let statement parser
/// ```
/// let_stmt ::= let var = expr
/// ```
pub fn let_bind_<'a>(input: &'a str) -> ParseResult<'a, Stmt> {
    let (_,let_after) = string_("let").parse(input)?;
    let (ws,let_ws_after) = ws(let_after)?;
    if ws == 0 { return  Err(ParseError { str: input, error: format!("___^\n{}\n", "let must follow by whitespace") });}
    let (name,mut name_after) = var_(let_ws_after)?;
    name_after = name_after.trim_start();
    let (_,mut assign_after) = char_('=').parse(name_after)?;
    assign_after = assign_after.trim_start();
    let (ops_expr, rest) = expr_(assign_after)?;
    Ok((Stmt::Let(name,ops_expr),rest))
}

pub fn expr_stmt_<'a>(input: &'a str) -> ParseResult<'a, Stmt> {
    let (val, rest) = expr_(input)?;
    Ok((Stmt::Expr(val), rest))
}

pub fn type_name<'a>(input: &'a str) -> ParseResult<'a, String> {
    let (head, head_rest) = alphabetic_(input)?;
    let (tail, tail_rest) =  many0(alphabetic_).parse(head_rest)?;
    let mut result = String::new();
    result.push(head);
    for ch in tail {
        result.push(ch);
    }
    Ok((result, tail_rest))
}

pub fn arrow_<'a>(input: &'a str) -> ParseResult<'a, TypeKind> {
    // T => (t -> t) | t -> T | t
    // (t -> t)
    let (ty, mut ty_rest) = or(
        bracket('(', ')', arrow_),
        |x: &'a str| {
            // t -> T | t
            let (ty_name, rest) = type_name(x)?;
            Ok((TypeKind::Ty(ty_name), rest))
        }).parse(input)?;

    ty_rest = ty_rest.trim_start();

    if let Ok((_, mut arrow_rest)) = string_("->").parse(ty_rest) {
        arrow_rest = arrow_rest.trim_start();
        let (ty_arrow, ty_arrow_rest) = arrow_(arrow_rest)?;
        Ok((TypeKind::Arrow (
                Box::new(ty),
                Box::new(ty_arrow)),
            ty_arrow_rest))
    } else {
        Ok((ty, ty_rest))
    }
}

pub fn type_decl<'a>(input: &'a str) -> ParseResult<'a, Stmt> {
    let (id, mut id_rest) = ident_(input)?;
    id_rest = id_rest.trim_start();
    let (_, mut ty_def_rest) = char_(':').parse(id_rest)?;
    ty_def_rest = ty_def_rest.trim_start();
    let (ty, ty_rest) = arrow_(ty_def_rest)?;
    Ok((Stmt::TypeDecl(id, ty), ty_rest))
}

pub fn fn_decl_parser<'a>(input: &'a str) -> ParseResult<'a, Stmt> {
    let (id, id_rest) = ident_(input)?;
    let id_rest = id_rest.trim_start();
    let (vars, var_rest) = many0(expr_.terminated(ws)).parse(id_rest)?;
    let var_rest = var_rest.trim_start();
    let (_, def_rest) = char_('=').parse(var_rest)?;
    let def_rest = def_rest.trim_start();
    let (body, expr_rest) = expr_(def_rest)?;
    Ok((Stmt::FnDecl(id, vars, body), expr_rest))
}

// parser
pub fn parser<'a>(input: &'a str) -> ParseResult<'a, Stmt> {
    choice!(
        fn_decl_parser,
        type_decl,
        let_bind_,
        expr_stmt_
    ).parse(input)
}

pub fn test_parser<'a, T, E>(f: impl ParsecT<'a, T, E>, input: &'a str)
where
    T: Debug,
    E: Debug
{
    match f.parse(input) {
        Ok((x, rest)) => println!("parsed: {:?} {}", x, rest),
        Err(err) => println!("error: {:?}", err),
    }
}

#[derive(Debug, Default)]
pub struct SymbolTable {
    pub varbinds: HashMap<String, Expr>,
    pub vartypes: HashMap<String, TypeKind>,
}

#[derive(Debug, Default)]
pub struct TypeFind {
    pub symbol_table: SymbolTable,
}

impl TypeFind {
    pub fn excute(&mut self,  stmt: &Stmt) {
        match stmt {
            Stmt::Let(var, expr) => {
                //
            },
            Stmt::TypeDecl(name, ty_decl) => {
                //
            },
            Stmt::Expr(expr) => {
              //
            },
            Stmt::FnDecl(_,_, _) => todo!(),
        }
    }
}

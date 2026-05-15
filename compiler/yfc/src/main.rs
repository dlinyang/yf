use yf_parser::*;
use yf_syntax::{Expr, Stmt};
use std::{env, process::exit};
use std::io::Write;

fn main() {
    let args: Vec<String> = env::args().collect();

    for arg in args {
        println!("{}", arg);
        match arg.as_str() {
            "repl" => repl(),
            "try_test" => try_test(),
            _ => {}
        }
    }
}

fn try_test() {
    let source = include_str!("../../../test_code/base.yf");
    let mut context = Vec::new();
    for line in source.lines().into_iter() {
        println!("{}",line);
        let ast_ret = parser(line);
        println!("{:?}",ast_ret);
        match ast_ret {
            Ok((stmt, rest))=> {
                if rest.trim().len() == 0 {
                    context.push(stmt);
                }
            },
            Err(_) => todo!(),
        }
    }

    println!("{:?}", context);
}

// fn test_excute(context: &Vec<Stmt>) {
//     let excu = context.iter().filter(|x| x == Stmt::Expr(_)).collect();
// }

fn excute_repl_cmd(input: &str) -> bool {
    let mut chars = input.chars();

    // start with `:`
    let flag = if let Some(c) = chars.next() { c != ':' } else { true };

    // excute repl cmd
    match chars.as_str() {
        "quit" => {
            std::io::stderr().write("bye!".as_bytes()).expect("say bye failure!");
            exit(0);
        }
        _ => {},
    }

    flag
}

fn repl() {
    let mut input = String::new();
    let mut symtb = SymbolTable::default();

    while excute_repl_cmd(input.as_str().trim()) {

        // test_parser
        if !input.is_empty() {
            eprintln!("{:?}",parser(input.as_str()));
            // match parser(input.as_str()) {
            //     Ok((stmt, rest)) => {
            //         if rest.trim().is_empty() {
            //             match stmt {
            //                 Stmt::Let(var, expr) => {
            //                     if let Expr::Var(name) = &var {
            //                         if let Some(ty) = symtb.vartypes.get(name) {
            //                             println!(": {:?}", ty);
            //                         }
            //                     }
            //                     println!("{:?} {:?}", var, expr);
            //                 }
            //                 Stmt::TypeDecl(var, ty) => {
            //                     symtb.vartypes.insert(var.clone(),ty.clone());
            //                     println!("type {}: {}", var, ty)
            //                 }
            //                 Stmt::Expr(expr) => {
            //                     println!("expr: {:?}", expr)
            //                 }
            //                 Stmt::FnDecl(expr, expr1) => {
            //                 },
            //             }
            //         }
            //     }
            //     Err(err) => {
            //         eprintln!("{:?}", err);
            //     }
            // }
            // test_parser(parser, input.as_str());
        }

        //
        input.clear();
        std::io::stderr()
            .write("\\>".as_bytes())
            .expect("prompt write error");
        std::io::stdin().read_line(&mut input).expect("read error");
    }
}

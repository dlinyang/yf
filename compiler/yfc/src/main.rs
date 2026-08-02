use yf::parser::parser;
use yf::syntax::stmt::{self, TypeDecl};
use yf::core::infer::{self, CoreTyKind};
// use yf_syntax::*;
use std::{env, process::exit};
use std::io::Write;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut iter = args.iter();
    iter.next();
    if let Some(arg) = iter.next(){
        // println!("{}", arg);
        match arg.as_str() {
            "repl" => repl(),
            "compile" => {
                if let Some(path) = iter.next() {
                    compile(path).unwrap();
                }
                else {
                    println!("[error]: no file input");
                }
            },
            _ => {}
        }
    }
}

fn compile(file_path: &String) -> Result<(), String> {
    let source = std::fs::read_to_string(file_path).unwrap();
    eprintln!("test");
    let pgm = parser(source).map_err(|err| {
        err.errors.join("\n")
    })?;
    eprintln!("test");
    // try type check and inference
    let type_decl = yf::core::infer::infer(&pgm)?;
    Ok(())
}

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
    // let mut symtb = SymbolTable::default();

    while excute_repl_cmd(input.as_str().trim()) {

        // test_parser
        if !input.is_empty() {
            // eprintln!("{:?}",parser(input.as_str()));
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

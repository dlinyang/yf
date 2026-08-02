use std::collections::HashMap;

use crate::syntax::base::*;
use crate::syntax::expr::*;

#[derive(Debug, Clone)]
pub enum CoreTyKind {
    /// T
    Ty(String),
    /// a
    Var(u32),
    /// T -> T
    Arrow(Box<CoreTyKind>, Box<CoreTyKind>),
}

impl CoreTyKind {
    pub fn id(&self) -> u32 {
        match self {
            CoreTyKind::Ty(_) => todo!(),
            CoreTyKind::Var(id) => *id,
            CoreTyKind::Arrow(..) => todo!(),
        }
    }
}

impl std::fmt::Display for CoreTyKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CoreTyKind::Ty(ty) => write!(f,"{ty}"),
            CoreTyKind::Var(id) => write!(f,"a{id}"),
            CoreTyKind::Arrow(a, b) => write!(f, "({a} -> {b})"),
        }
    }
}

impl From<TypeKind> for CoreTyKind {
    fn from(value: TypeKind) -> Self {
        struct CoreTyBuilder {
            count: u32,
            map: HashMap<String, u32>,
        }
        fn from_ty_kind(value: &TypeKind, builder: &mut CoreTyBuilder) -> CoreTyKind {
            match value {
                TypeKind::Ty(ty) => CoreTyKind::Ty(ty.clone()),
                TypeKind::Var(var) => {
                    if let Some(id) = builder.map.get(var) {
                        CoreTyKind::Var(*id)
                    } else {
                        let id = builder.count;
                        builder.map.insert(var.clone(), id);
                        builder.count += 1;
                        CoreTyKind::Var(id)
                    }
                },
                TypeKind::Arrow(ty0, ty1) => {
                    CoreTyKind::arrow(
                        from_ty_kind(ty0, builder),
                        from_ty_kind(ty1, builder)
                    )
                },
                TypeKind::Data(_data_kind) => todo!(),
            }

        }
        let mut builder = CoreTyBuilder { count: 0, map: HashMap::new() };
        from_ty_kind(&value, &mut builder)
    }
}

type Subst = HashMap<u32, CoreTyKind>;
pub type TypeDeclTabel = HashMap<String, CoreTyKind>;

impl CoreTyKind {
    pub fn ty(ty: impl Into<String>) -> Self {
        Self::Ty(ty.into())
    }

    pub fn arrow(a: Self, b: Self) -> Self {
        Self::Arrow(Box::new(a), Box::new(b))
    }

    pub fn apply(t: &Self, subst: &Subst) -> Self {
        match t {
            Self::Var(var) => subst.get(var).map(|t| t.clone()).unwrap_or(t.clone()),
            _ => t.clone(),
        }
    }

    pub fn occurs(&self, var_id: u32) -> bool {
        match self {
            Self::Ty(_) => false,
            Self::Var(other_var_id) => var_id == *other_var_id,
            Self::Arrow(a, b) => Self::occurs(a, var_id) || Self::occurs(b, var_id),
        }
    }

    pub fn unify(t1: &Self, t2: &Self, subst: &mut Subst) -> Result<(), String> {
        match (Self::apply(t1, subst), Self::apply(t2, subst)) {
            (Self::Var(v), ty) | (ty, Self::Var(v)) => {
                if Self::occurs(&ty, v) {
                    Err("infinite type")?;
                }
                subst.insert(v, ty);
                Ok(())
            }
            (Self::Ty(a0), Self::Ty(a1)) if a0 == a1 => Ok(()),
            (Self::Arrow(a0, b0), Self::Arrow(a1, b1)) => {
                Self::unify(&a0, &a1, subst)?;
                Self::unify(&b0, &b1, subst)
            }
            _ => Err("type mismatch".into()),
        }
    }
}

pub type Env = HashMap<String, CoreTyKind>;

pub struct InferCtx {
    subst: Subst,
    var_counter: u32,
    env: Env,
}

impl InferCtx {
    pub fn new(env: Env) -> Self {
        Self {
            subst: Subst::new(),
            var_counter: 0,
            env,
        }
    }

    pub fn add_new_var(&mut self, name: &String) -> Result<CoreTyKind, String> {
        if let Some(_) = self.env.get(name) {
            Err(format!("exist type var {name}"))
        }
        else {
            let ret = CoreTyKind::Var(self.var_counter);
            self.var_counter += 1;
            self.env.insert(name.clone(), ret.clone());
            Ok(ret)
        }
    }

    pub fn fresh_var(&mut self) -> CoreTyKind {
        self.var_counter += 1;
        CoreTyKind::Var(self.var_counter - 1)
    }

    fn lookup(&self, name: &String) -> Result<CoreTyKind, String> {
        if let Some(ty) = self.env.get(name) {
            Ok(ty.clone())
        } else {
            Err(format!("no find type of {} in context", name))
        }
    }

    pub fn subsitude(&self, id: &u32) -> Option<&CoreTyKind> {
        self.subst.get(id)
    }

    pub fn infer_expr(&mut self, expr: &Expr) -> Result<CoreTyKind, String> {
        match expr {
            // need map more specfic type like F32 F64 I32 I64 U32 U64 etc
            Expr::Lit(lit) => match lit {
                Literal::Str(_) => Ok(CoreTyKind::ty("String")),
                Literal::Integer(_) => Ok(CoreTyKind::ty("Int")),
                Literal::Float(_) => Ok(CoreTyKind::ty("Float")),
            },
            Expr::Var(var) => self.lookup(&var.name),
            Expr::TupleCons(_tuple) => {
                todo!()
            },
            Expr::Lambda(lambda) => {
                for param in &lambda.params {
                    let var = self.fresh_var();
                    self.env.insert(param.name.clone(), var);
                }
                let ret_ty = self.infer_expr(&lambda.expr)?;
                let mut fn_ty = ret_ty;
                for param in lambda.params.iter().rev() {
                    let param_ty = self.env[&param.name].clone();
                    fn_ty = CoreTyKind::arrow(param_ty, fn_ty);
                }
                Ok(fn_ty)
            }
            Expr::Apply(call, args) => {
                let call_ty = match call {
                    ApplyCall::FnName(var) => self.lookup(&var.name)?,
                    ApplyCall::Lambda(lambda) => {
                        let lambda_expr = Expr::Lambda(lambda.clone());
                        self.infer_expr(&lambda_expr)?
                    }
                };
                let ret_ty = self.fresh_var();
                let mut expected_fn_ty = ret_ty.clone();
                // let fn_ty = CoreTyKind::arrow(expected_fn_ty.clone(), ret_ty.clone());
                for arg in args.iter().rev() {
                    // process curry
                    expected_fn_ty =  CoreTyKind::arrow(self.infer_expr(arg)?, expected_fn_ty);
                }
                CoreTyKind::unify(&call_ty, &expected_fn_ty, &mut self.subst)?;
                // eprintln!("{}", self.subst.contains_key(&ret_ty.id()));
                // eprintln!("type var {}", ret_ty.id());
                // for (k, v) in self.subst.iter() {
                //     eprintln!("{k} {v}");
                // }
                if  let Some(ty) = self.subst.get(&ret_ty.id()) {
                    Ok(ty.clone())
                }
                else {
                    Ok(ret_ty)
                }
            }
        }
    }
}

use crate::syntax::stmt;
use crate::parser::Program;
pub fn infer(pgm: &Program) -> Result<TypeDeclTabel, String> {
    let mut ctx = TypeDeclTabel::new();
    for stmts in &pgm.stmts {
        match stmts {
            stmt::Stmt::FnTypeDecl(type_decl) => {
                let fn_type: CoreTyKind = type_decl.ty.clone().into();
                // println!("{}: {:?}", type_decl.name, fn_type);
                ctx.insert(type_decl.name.clone(), fn_type.clone());

            },
            _ => {}
        }
    }
    // for (n, t) in ctx.iter() {
    //     eprintln!("{n}:{t}");
    // }
    // eprintln!("type inference");
    // type inference
    for stmt in &pgm.stmts {
        // eprintln!("inferece {:?}", stmt);
        match stmt {
            stmt::Stmt::FnDecl(fn_name, args, expr) => {
                if let Some(ty) = ctx.get(fn_name) {
                    eprintln!("{fn_name}:{ty}");
                    //
                }
                else {
                    let mut infer_ctx = InferCtx::new(ctx.clone());
                    let mut args_ty = Vec::new();
                    for arg in args {
                        args_ty.push(infer_ctx.add_new_var(&arg.name)?);
                    };
                    let mut ty = infer_ctx.infer_expr(&expr)?;
                    for arg_ty in args_ty.iter().rev() {
                        match infer_ctx.subsitude(&arg_ty.id()) {
                            Some(arg_ty) => ty = CoreTyKind::arrow(arg_ty.clone(), ty),
                            None => ty = CoreTyKind::arrow(arg_ty.clone(), ty),
                        }
                    }
                    eprintln!("{fn_name}:{ty}");
                    ctx.insert(fn_name.clone(), ty);
                }
            },
            stmt::Stmt::Let(name, expr) => {
                let mut infer_ctx = InferCtx::new(ctx.clone());
                let ty = infer_ctx.infer_expr(&expr)?;
                eprintln!("let {name} = {ty}");
                ctx.insert(name.clone(), ty);
            },
            stmt::Stmt::Expr(expr) => todo!(),
            _ =>{},
        }
    }
    Ok(ctx)
}

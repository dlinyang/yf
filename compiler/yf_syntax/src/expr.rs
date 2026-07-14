use crate::base::*;

/// GADT-ish expression enum
#[derive(Debug, PartialEq, Eq)]
pub enum Expr {
    /// literal value
    Lit(Literal),
    /// variant name
    Var(Var),
    /// tuple construct
    TupleCons(Tuple),
    /// lambda expression
    /// ```
    /// \x y -> x + y
    /// ```
    Lambda(Lambda),
    /// apply
    /// ```
    /// f x
    /// f x y
    /// (f x) y
    /// (\x -> x) x
    /// (+) a b
    /// ```
    /// ```
    /// a + b
    /// a `add` b
    /// ```
    Apply(ApplyCall, Vec<Expr>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ApplyCall {
    FnName(Var),
    Lambda(Lambda),
}

impl Expr {
    pub fn var(var: impl Into<Var>) -> Self {
        Self::Var(var.into())
    }

    pub fn lambda(params: Vec<Var>, expr: Expr) -> Self {
        Expr::Lambda(Lambda::new(params,expr))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Lambda {
    params: Vec<Var>,
    expr: Box<Expr>,
}

impl Lambda {
    pub fn new(params: Vec<Var>, expr: Expr) -> Self {
        Self { params, expr: Box::new(expr) }
    }
}

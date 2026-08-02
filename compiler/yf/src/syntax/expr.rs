use super::base::*;

/// expression
#[derive(Debug, Clone, PartialEq, Eq)]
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

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Lit(literal) => write!(f, "{}", literal),
            Expr::Var(var) => write!(f, "{}", var),
            Expr::TupleCons(tuple) => write!(f, "{}", tuple),
            Expr::Lambda(lambda) => write!(f, "{}", lambda),
            Expr::Apply(call, args) => {
                write!(f, "{}", call)?;
                for arg in args {
                    write!(f, " {}", arg)?;
                }
                Ok(())
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyCall {
    FnName(Var),
    Lambda(Lambda),
}

impl std::fmt::Display for ApplyCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApplyCall::FnName(var) => write!(f, "{}", var),
            ApplyCall::Lambda(lambda) => write!(f, "({})", lambda),
        }
    }
}

impl Expr {
    pub fn var(var: impl Into<Var>) -> Self {
        Self::Var(var.into())
    }

    pub fn lambda(params: Vec<Var>, expr: Expr) -> Self {
        Expr::Lambda(Lambda::new(params,expr))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lambda {
    pub params: Vec<Var>,
    pub expr: Box<Expr>,
}

impl Lambda {
    pub fn new(params: Vec<Var>, expr: Expr) -> Self {
        Self { params, expr: Box::new(expr) }
    }
}

impl std::fmt::Display for Lambda {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\\")?;
        for param in self.params.iter() {
            write!(f, "{} ", param)?;
        }
        write!(f, "-> ")?;
        write!(f, "{}", self.expr)
    }
}

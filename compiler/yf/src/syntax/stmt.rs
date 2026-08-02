use super::base::*;
use super::expr::*;

/// statment
#[derive(Debug, PartialEq, Eq)]
pub enum Stmt {
    /// ```
    /// f x = x
    /// g x y = x y
    /// ```
    FnDecl(String, Vec<Var>, Expr),
    /// type declare
    /// ```
    /// f: T
    /// f: T -> T
    /// f: T -> T -> T
    /// f: T -> (T -> T)
    /// -- f: T -> T -> T == f: T -> (T -> T)
    /// f: (T -> T) -> T
    /// ```
    FnTypeDecl(TypeDecl),
    /// let bind
    /// ```
    /// let x = 43
    /// let f = \x -> x + x
    /// ```
    Let(String, Expr),
    /// Just expression
    Expr(Expr),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeDecl {
    pub name: String,
    pub ty: TypeKind,
}

///  module import from path like
///  ```
/// import a::b::c::d;
/// ````
///  a\b\c\d.yf
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportDecl {
    pub module: Vec<String>,
}

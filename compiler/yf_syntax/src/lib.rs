pub mod token;

/// GADT-ish statment enum
#[derive(Debug, PartialEq, Eq)]
pub enum Stmt {
    ///
    /// ```
    /// f x = x
    /// g x y = x y
    /// ```
    FnDecl(String, Vec<Expr>, Expr),
    /// type declare
    /// ```
    /// f: T
    /// f: T -> T
    /// f: T -> T -> T
    /// f: T -> (T -> T)
    /// -- f: T -> T -> T == f: T -> (T -> T)
    /// f: (T -> T) -> T
    /// ```
    TypeDecl(String,TypeKind),
    /// let bind
    /// ```
    /// let x = 43
    /// let f = \x -> x + x
    /// ```
    Let(Expr, Expr),
    /// Just expression
    Expr(Expr),
}

/// GADT-ish type kind define enum
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    /// T
    Ty(String),
    /// T -> T
    Arrow(Box<TypeKind>, Box<TypeKind>)
}

impl std::fmt::Display for TypeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeKind::Ty(name) => write!(f, "ty: {name}"),
            Self::Arrow(ty_a, ty_b) => write!(f, "{ty_a} -> {ty_b}"),
        }
    }
}

/// GADT-ish expression enum
#[derive(Debug, PartialEq, Eq)]
pub enum Expr {
    /// literal value
    Lit(String),
    /// variant name
    Var(String),
    /// tuple construct
    TupleCons(Vec<Expr>),
    /// operator
    Op(String, Box<Expr>, Box<Expr>),
    /// lambda expression
    /// ```
    /// \x y -> x + y
    /// ```
    Lambda(Vec<String>, Box<Expr>),
    /// apply
    /// ```
    /// f x
    /// f x y
    /// (f x) y
    /// ```
    Apply(Box<Expr>, Vec<Expr>),
}

pub enum AtomTerm {
    Lit(String),
    Var(String),
}

#[derive(Debug)]
pub enum Literal {
    Str(String),
    Integer(String),
    Float(String)
}

/// reserved word
pub fn reserved(word: &str) -> Option<String> {
    match word {
        "let" => Some("let".to_string()),
        _ => None
    }
}

/// reserved symbol
pub fn reserved_symbol(symbol: &str) -> Option<String> {
    match symbol {
        "=" => Some("=".to_string()),
        _ => None,
    }
}

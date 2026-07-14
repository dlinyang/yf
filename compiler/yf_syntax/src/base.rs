/// GADT-ish type kind define enum
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    /// T
    Ty(String),
    /// T -> T
    Arrow(Box<TypeKind>, Box<TypeKind>)
}

impl TypeKind {
    pub fn arrow(a: TypeKind, b: TypeKind) -> Self {
        Self::Arrow(Box::new(a), Box::new(b))
    }
}

impl std::fmt::Display for TypeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeKind::Ty(name) => write!(f, "ty: {name}"),
            Self::Arrow(ty_a, ty_b) => write!(f, "{ty_a} -> {ty_b}"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Var {
    name: String,
}

impl Var {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl From<String> for Var {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TupleTerm {
    Lit(Literal),
    Var(Var),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Tuple {
    pub terms: Vec<TupleTerm>
}

impl From<Vec<TupleTerm>> for Tuple {
    fn from(value: Vec<TupleTerm>) -> Self {
        Self { terms: value}
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Literal {
    Str(String),
    Integer(String),
    Float(String)
}

impl std::fmt::Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Literal::Str(s) => write!(f, "\"{}\"", s),
            Literal::Integer(i) => write!(f, "{}", i),
            Literal::Float(fl) => write!(f, "{}", fl),
        }
    }
}

/// reserved word
pub fn reserved(word: impl AsRef<str>) -> Result<(), String> {
    match word.as_ref() {
        "let" => Err(format!("{} is reserved word", word.as_ref())),
        _ => Ok(())
    }
}

/// reserved symbol
pub fn reserved_symbol(symbol: impl AsRef<str>) -> Result<(), String> {
    match symbol.as_ref() {
        "=" => Err(format!("{} is reserved symbol", symbol.as_ref())),
        _ => Ok(()),
    }
}

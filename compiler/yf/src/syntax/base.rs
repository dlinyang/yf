#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    /// T
    Ty(String),
    /// a
    Var(String),
    /// T -> T
    Arrow(Box<TypeKind>, Box<TypeKind>),
    /// data T =  A {T} | B {T} | C {T}
    Data(DataKind),
}


impl TypeKind {
    pub fn ty(name: impl Into<String>) -> Self {
        Self::Ty(name.into())
    }

    pub fn var(name: impl Into<String>) -> Self {
        Self::Var(name.into())
    }

    pub fn arrow(a: TypeKind, b: TypeKind) -> Self {
        Self::Arrow(Box::new(a), Box::new(b))
    }
}

impl std::fmt::Display for TypeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ty(name) => write!(f, "{name}"),
            Self::Var(name) => write!(f, "{name}"),
            Self::Arrow(ty_a, ty_b) => write!(f, "{ty_a} -> {ty_b}"),
            Self::Data(_) =>  todo!(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataKind {
    Record,
    Enum,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Var {
    pub name: String,
}

impl std::fmt::Display for Var {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TupleTerm {
    Lit(Literal),
    Var(Var),
}

impl std::fmt::Display for TupleTerm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TupleTerm::Lit(literal) => write!(f, "{}", literal),
            TupleTerm::Var(var) => write!(f, "{}", var),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tuple {
    pub terms: Vec<TupleTerm>
}

impl From<Vec<TupleTerm>> for Tuple {
    fn from(value: Vec<TupleTerm>) -> Self {
        Self { terms: value}
    }
}

impl std::fmt::Display for Tuple {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "(")?;
        for (i, term) in self.terms.iter().enumerate() {
            if i > 0 {
                write!(f, ",")?;
            }
            write!(f, "{}", term)?;
        }
        write!(f, ")")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
        "=" | "infixl" | "infixr" | "data" | "where" | "let"  => Err(format!("{} is reserved symbol", symbol.as_ref())),
        _ => Ok(()),
    }
}

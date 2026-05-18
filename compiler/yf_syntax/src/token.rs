pub enum Token {
    Identifier(Ident),
    Literal(Lit),
    Symbol(char),
}

pub struct Ident {
    pub name: String,
}

pub enum Lit {
    Numeric(Numeric),
    Str(Str),
}

pub struct Numeric {
    pub val: String,
}

pub struct Str {
    pub val: String,
}

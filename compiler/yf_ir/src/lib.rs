pub struct Block {
    pub label: String,
    pub inst: Vec<Inst>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Inst {
    Alloc,
    Load,
    Store,
    Op,
    Goto,
    Branch,
    Call,
    Ret,
}

pub struct AllocInst {
    pub var: String,
    pub ty: String,
}

pub struct LoadInst {
    pub src_var: String,
    pub dst_var: String,
}

pub struct StoreInst {
    pub src_var: String,
    pub dst_var: String,
}

pub struct OpInst {
    pub rhs_var: String,
    pub op: String,
    pub lhs_var: String,
    pub var: String,
}

pub struct GotoInst {
    pub label: String,
}

pub struct Branch {
    pub cond_var: String,
    pub t_label: String,
    pub f_label: String,
}

pub struct Call {
    pub label: String,
}

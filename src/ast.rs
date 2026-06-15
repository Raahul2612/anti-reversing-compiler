/// AST representation for a simplified C subset.
/// Supports functions, variables, control flow, expressions, and string literals.

#[derive(Debug, Clone)]
pub struct Program {
    pub includes: Vec<String>,
    pub globals: Vec<TopLevel>,
}

#[derive(Debug, Clone)]
pub enum TopLevel {
    FunctionDef(FunctionDef),
    GlobalVar(VarDecl),
    RawDecl(String),
}

#[derive(Debug, Clone)]
pub struct FunctionDef {
    pub return_type: CType,
    pub name: String,
    pub params: Vec<Param>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub ty: CType,
    pub name: String,
}

#[derive(Debug, Clone)]
pub enum CType {
    Void,
    Int,
    Char,
    CharPtr,
    UnsignedChar,
    UnsignedCharPtr,
    IntPtr,
    Long,
    Custom(String),
}

impl CType {
    pub fn to_c_string(&self) -> String {
        match self {
            CType::Void => "void".to_string(),
            CType::Int => "int".to_string(),
            CType::Char => "char".to_string(),
            CType::CharPtr => "char*".to_string(),
            CType::UnsignedChar => "unsigned char".to_string(),
            CType::UnsignedCharPtr => "unsigned char*".to_string(),
            CType::IntPtr => "int*".to_string(),
            CType::Long => "long".to_string(),
            CType::Custom(s) => s.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Statement {
    VarDecl(VarDecl),
    Assign(AssignStmt),
    If(IfStmt),
    While(WhileStmt),
    For(ForStmt),
    Return(Option<Expression>),
    ExprStmt(Expression),
    Block(Vec<Statement>),
    Switch(SwitchStmt),
    Break,
    Continue,
    Raw(String),
}

#[derive(Debug, Clone)]
pub struct VarDecl {
    pub ty: CType,
    pub name: String,
    pub init: Option<Expression>,
}

#[derive(Debug, Clone)]
pub struct AssignStmt {
    pub target: Expression,
    pub value: Expression,
}

#[derive(Debug, Clone)]
pub struct IfStmt {
    pub condition: Expression,
    pub then_body: Vec<Statement>,
    pub else_body: Option<Vec<Statement>>,
}

#[derive(Debug, Clone)]
pub struct WhileStmt {
    pub condition: Expression,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct ForStmt {
    pub init: Option<Box<Statement>>,
    pub condition: Option<Expression>,
    pub update: Option<Expression>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct SwitchStmt {
    pub expr: Expression,
    pub cases: Vec<SwitchCase>,
    pub default: Option<Vec<Statement>>,
}

#[derive(Debug, Clone)]
pub struct SwitchCase {
    pub value: Expression,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub enum Expression {
    IntLit(i64),
    StringLit(String),
    CharLit(char),
    Ident(String),
    BinaryOp(Box<Expression>, BinOp, Box<Expression>),
    UnaryOp(UnaryOp, Box<Expression>),
    FuncCall(String, Vec<Expression>),
    ArrayAccess(Box<Expression>, Box<Expression>),
    Cast(CType, Box<Expression>),
    SizeOf(String),
    ArrayInit(Vec<Expression>),
    Deref(Box<Expression>),
    AddrOf(Box<Expression>),
    Raw(String),
}

#[derive(Debug, Clone)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Neq,
    Lt,
    Gt,
    Le,
    Ge,
    And,
    Or,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

impl BinOp {
    pub fn to_c_string(&self) -> &str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Mod => "%",
            BinOp::Eq => "==",
            BinOp::Neq => "!=",
            BinOp::Lt => "<",
            BinOp::Gt => ">",
            BinOp::Le => "<=",
            BinOp::Ge => ">=",
            BinOp::And => "&&",
            BinOp::Or => "||",
            BinOp::BitAnd => "&",
            BinOp::BitOr => "|",
            BinOp::BitXor => "^",
            BinOp::Shl => "<<",
            BinOp::Shr => ">>",
        }
    }
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    Neg,
    Not,
    BitNot,
}

impl UnaryOp {
    pub fn to_c_string(&self) -> &str {
        match self {
            UnaryOp::Neg => "-",
            UnaryOp::Not => "!",
            UnaryOp::BitNot => "~",
        }
    }
}

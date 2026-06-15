/// Hand-written recursive descent parser for a simplified C subset.
/// Tokenizes and parses C source into our AST representation.

use crate::ast::*;

// ─── Tokenizer ───────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    IntLiteral(i64),
    StringLiteral(String),
    CharLiteral(char),
    Ident(String),
    // Keywords
    If,
    Else,
    While,
    For,
    Return,
    Int,
    Char,
    Void,
    Unsigned,
    Long,
    Switch,
    Case,
    Default,
    Break,
    Continue,
    Sizeof,
    Struct,
    // Punctuation
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Semicolon,
    Comma,
    Colon,
    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Ampersand,
    Pipe,
    Caret,
    Tilde,
    Bang,
    Eq,
    EqEq,
    Neq,
    Lt,
    Gt,
    Le,
    Ge,
    AndAnd,
    PipePipe,
    Shl,
    Shr,
    PlusPlus,
    MinusMinus,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    Arrow,
    Dot,
    // Preprocessor
    Hash,
    Include,
    Define,
    // Special
    Eof,
}

pub struct Tokenizer {
    input: Vec<char>,
    pos: usize,
    pub line: usize,
}

impl Tokenizer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            pos: 0,
            line: 1,
        }
    }

    fn peek(&self) -> char {
        if self.pos < self.input.len() {
            self.input[self.pos]
        } else {
            '\0'
        }
    }

    fn peek_next(&self) -> char {
        if self.pos + 1 < self.input.len() {
            self.input[self.pos + 1]
        } else {
            '\0'
        }
    }

    fn advance(&mut self) -> char {
        let c = self.peek();
        if c == '\n' {
            self.line += 1;
        }
        self.pos += 1;
        c
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.input.len() && self.peek().is_ascii_whitespace() {
            self.advance();
        }
    }

    fn skip_line_comment(&mut self) {
        while self.pos < self.input.len() && self.peek() != '\n' {
            self.advance();
        }
    }

    fn skip_block_comment(&mut self) {
        self.advance(); // /
        self.advance(); // *
        while self.pos + 1 < self.input.len() {
            if self.peek() == '*' && self.peek_next() == '/' {
                self.advance();
                self.advance();
                return;
            }
            self.advance();
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        loop {
            self.skip_whitespace();
            if self.pos >= self.input.len() {
                tokens.push(Token::Eof);
                break;
            }
            let c = self.peek();

            // Skip comments
            if c == '/' && self.peek_next() == '/' {
                self.skip_line_comment();
                continue;
            }
            if c == '/' && self.peek_next() == '*' {
                self.skip_block_comment();
                continue;
            }

            // Preprocessor directives
            if c == '#' {
                self.advance();
                self.skip_whitespace();
                let mut word = String::new();
                while self.pos < self.input.len() && self.peek().is_ascii_alphanumeric() {
                    word.push(self.advance());
                }
                if word == "include" {
                    self.skip_whitespace();
                    let mut inc = String::new();
                    if self.peek() == '<' {
                        inc.push(self.advance());
                        while self.pos < self.input.len() && self.peek() != '>' {
                            inc.push(self.advance());
                        }
                        if self.peek() == '>' {
                            inc.push(self.advance());
                        }
                    } else if self.peek() == '"' {
                        inc.push(self.advance());
                        while self.pos < self.input.len() && self.peek() != '"' {
                            inc.push(self.advance());
                        }
                        if self.peek() == '"' {
                            inc.push(self.advance());
                        }
                    }
                    // Store as raw include token pair
                    tokens.push(Token::Hash);
                    tokens.push(Token::Include);
                    tokens.push(Token::StringLiteral(inc));
                    continue;
                } else if word == "define" {
                    // Read the rest of the line as a raw define
                    let mut def_line = String::new();
                    while self.pos < self.input.len() && self.peek() != '\n' {
                        def_line.push(self.advance());
                    }
                    tokens.push(Token::Hash);
                    tokens.push(Token::Define);
                    tokens.push(Token::StringLiteral(def_line.trim().to_string()));
                    continue;
                }
                // Unknown preprocessor, skip rest of line
                while self.pos < self.input.len() && self.peek() != '\n' {
                    self.advance();
                }
                continue;
            }

            // String literal
            if c == '"' {
                self.advance();
                let mut s = String::new();
                while self.pos < self.input.len() && self.peek() != '"' {
                    if self.peek() == '\\' {
                        self.advance();
                        match self.advance() {
                            'n' => s.push('\n'),
                            't' => s.push('\t'),
                            '\\' => s.push('\\'),
                            '"' => s.push('"'),
                            '0' => s.push('\0'),
                            'r' => s.push('\r'),
                            'x' => {
                                let mut hex = String::new();
                                for _ in 0..2 {
                                    if self.peek().is_ascii_hexdigit() {
                                        hex.push(self.advance());
                                    }
                                }
                                if let Ok(val) = u8::from_str_radix(&hex, 16) {
                                    s.push(val as char);
                                }
                            }
                            other => {
                                s.push('\\');
                                s.push(other);
                            }
                        }
                    } else {
                        s.push(self.advance());
                    }
                }
                if self.peek() == '"' {
                    self.advance();
                }
                tokens.push(Token::StringLiteral(s));
                continue;
            }

            // Char literal
            if c == '\'' {
                self.advance();
                let ch = if self.peek() == '\\' {
                    self.advance();
                    match self.advance() {
                        'n' => '\n',
                        't' => '\t',
                        '\\' => '\\',
                        '\'' => '\'',
                        '0' => '\0',
                        other => other,
                    }
                } else {
                    self.advance()
                };
                if self.peek() == '\'' {
                    self.advance();
                }
                tokens.push(Token::CharLiteral(ch));
                continue;
            }

            // Number
            if c.is_ascii_digit() {
                let mut num = String::new();
                if c == '0' && (self.peek_next() == 'x' || self.peek_next() == 'X') {
                    num.push(self.advance()); // 0
                    num.push(self.advance()); // x
                    while self.pos < self.input.len() && self.peek().is_ascii_hexdigit() {
                        num.push(self.advance());
                    }
                    let val = i64::from_str_radix(&num[2..], 16).unwrap_or(0);
                    tokens.push(Token::IntLiteral(val));
                } else {
                    while self.pos < self.input.len() && self.peek().is_ascii_digit() {
                        num.push(self.advance());
                    }
                    // Skip suffixes like L, U, LL
                    while self.pos < self.input.len()
                        && (self.peek() == 'L'
                            || self.peek() == 'l'
                            || self.peek() == 'U'
                            || self.peek() == 'u')
                    {
                        self.advance();
                    }
                    let val: i64 = num.parse().unwrap_or(0);
                    tokens.push(Token::IntLiteral(val));
                }
                continue;
            }

            // Identifier or keyword
            if c.is_ascii_alphabetic() || c == '_' {
                let mut ident = String::new();
                while self.pos < self.input.len()
                    && (self.peek().is_ascii_alphanumeric() || self.peek() == '_')
                {
                    ident.push(self.advance());
                }
                let tok = match ident.as_str() {
                    "if" => Token::If,
                    "else" => Token::Else,
                    "while" => Token::While,
                    "for" => Token::For,
                    "return" => Token::Return,
                    "int" => Token::Int,
                    "char" => Token::Char,
                    "void" => Token::Void,
                    "unsigned" => Token::Unsigned,
                    "long" => Token::Long,
                    "switch" => Token::Switch,
                    "case" => Token::Case,
                    "default" => Token::Default,
                    "break" => Token::Break,
                    "continue" => Token::Continue,
                    "sizeof" => Token::Sizeof,
                    "struct" => Token::Struct,
                    _ => Token::Ident(ident),
                };
                tokens.push(tok);
                continue;
            }

            // Operators and punctuation
            self.advance();
            match c {
                '(' => tokens.push(Token::LParen),
                ')' => tokens.push(Token::RParen),
                '{' => tokens.push(Token::LBrace),
                '}' => tokens.push(Token::RBrace),
                '[' => tokens.push(Token::LBracket),
                ']' => tokens.push(Token::RBracket),
                ';' => tokens.push(Token::Semicolon),
                ',' => tokens.push(Token::Comma),
                ':' => tokens.push(Token::Colon),
                '~' => tokens.push(Token::Tilde),
                '.' => tokens.push(Token::Dot),
                '+' => {
                    if self.peek() == '+' {
                        self.advance();
                        tokens.push(Token::PlusPlus);
                    } else if self.peek() == '=' {
                        self.advance();
                        tokens.push(Token::PlusEq);
                    } else {
                        tokens.push(Token::Plus);
                    }
                }
                '-' => {
                    if self.peek() == '-' {
                        self.advance();
                        tokens.push(Token::MinusMinus);
                    } else if self.peek() == '>' {
                        self.advance();
                        tokens.push(Token::Arrow);
                    } else if self.peek() == '=' {
                        self.advance();
                        tokens.push(Token::MinusEq);
                    } else {
                        tokens.push(Token::Minus);
                    }
                }
                '*' => {
                    if self.peek() == '=' {
                        self.advance();
                        tokens.push(Token::StarEq);
                    } else {
                        tokens.push(Token::Star);
                    }
                }
                '/' => {
                    if self.peek() == '=' {
                        self.advance();
                        tokens.push(Token::SlashEq);
                    } else {
                        tokens.push(Token::Slash);
                    }
                }
                '%' => tokens.push(Token::Percent),
                '&' => {
                    if self.peek() == '&' {
                        self.advance();
                        tokens.push(Token::AndAnd);
                    } else {
                        tokens.push(Token::Ampersand);
                    }
                }
                '|' => {
                    if self.peek() == '|' {
                        self.advance();
                        tokens.push(Token::PipePipe);
                    } else {
                        tokens.push(Token::Pipe);
                    }
                }
                '^' => tokens.push(Token::Caret),
                '!' => {
                    if self.peek() == '=' {
                        self.advance();
                        tokens.push(Token::Neq);
                    } else {
                        tokens.push(Token::Bang);
                    }
                }
                '=' => {
                    if self.peek() == '=' {
                        self.advance();
                        tokens.push(Token::EqEq);
                    } else {
                        tokens.push(Token::Eq);
                    }
                }
                '<' => {
                    if self.peek() == '=' {
                        self.advance();
                        tokens.push(Token::Le);
                    } else if self.peek() == '<' {
                        self.advance();
                        tokens.push(Token::Shl);
                    } else {
                        tokens.push(Token::Lt);
                    }
                }
                '>' => {
                    if self.peek() == '=' {
                        self.advance();
                        tokens.push(Token::Ge);
                    } else if self.peek() == '>' {
                        self.advance();
                        tokens.push(Token::Shr);
                    } else {
                        tokens.push(Token::Gt);
                    }
                }
                _ => {} // skip unknown
            }
        }
        tokens
    }
}

// ─── Parser ──────────────────────────────────────────────────

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        if self.pos < self.tokens.len() {
            &self.tokens[self.pos]
        } else {
            &Token::Eof
        }
    }

    fn advance(&mut self) -> Token {
        let tok = self.tokens[self.pos].clone();
        self.pos += 1;
        tok
    }

    fn expect(&mut self, expected: &Token) {
        if self.peek() == expected {
            self.advance();
        }
        // Silently skip if not matched — lenient parser
    }

    fn at_eof(&self) -> bool {
        matches!(self.peek(), Token::Eof)
    }

    /// Parse a full C program
    pub fn parse_program(&mut self) -> Program {
        let mut includes = Vec::new();
        let mut globals = Vec::new();

        while !self.at_eof() {
            // #include
            if matches!(self.peek(), Token::Hash) {
                self.advance(); // #
                if matches!(self.peek(), Token::Include) {
                    self.advance(); // include
                    if let Token::StringLiteral(s) = self.advance() {
                        includes.push(s);
                    }
                    continue;
                } else if matches!(self.peek(), Token::Define) {
                    self.advance(); // define
                    if let Token::StringLiteral(s) = self.advance() {
                        globals.push(TopLevel::RawDecl(format!("#define {}", s)));
                    }
                    continue;
                }
            }

            // Try to parse a type
            if self.is_type_start() {
                let ty = self.parse_type();
                if let Token::Ident(name) = self.peek().clone() {
                    self.advance();
                    // Function definition
                    if matches!(self.peek(), Token::LParen) {
                        let params = self.parse_param_list();
                        if matches!(self.peek(), Token::LBrace) {
                            let body = self.parse_block_stmts();
                            globals.push(TopLevel::FunctionDef(FunctionDef {
                                return_type: ty,
                                name,
                                params,
                                body,
                            }));
                        } else {
                            // Function declaration (skip)
                            self.expect(&Token::Semicolon);
                        }
                    } else {
                        // Global variable
                        let init = if matches!(self.peek(), Token::Eq) {
                            self.advance();
                            Some(self.parse_expression())
                        } else {
                            None
                        };
                        self.expect(&Token::Semicolon);
                        globals.push(TopLevel::GlobalVar(VarDecl { ty, name, init }));
                    }
                } else {
                    // skip token
                    self.advance();
                }
            } else {
                // skip unrecognized token
                self.advance();
            }
        }

        Program { includes, globals }
    }

    fn is_type_start(&self) -> bool {
        matches!(
            self.peek(),
            Token::Int
                | Token::Char
                | Token::Void
                | Token::Unsigned
                | Token::Long
                | Token::Struct
        ) || matches!(self.peek(), Token::Ident(_))
            && self.is_likely_type()
    }

    fn is_likely_type(&self) -> bool {
        // Check if current ident followed by another ident or * — likely a type
        if let Token::Ident(_) = self.peek() {
            if self.pos + 1 < self.tokens.len() {
                matches!(
                    self.tokens[self.pos + 1],
                    Token::Ident(_) | Token::Star | Token::LParen
                )
            } else {
                false
            }
        } else {
            false
        }
    }

    fn parse_type(&mut self) -> CType {
        let base = match self.peek() {
            Token::Void => {
                self.advance();
                CType::Void
            }
            Token::Int => {
                self.advance();
                CType::Int
            }
            Token::Long => {
                self.advance();
                CType::Long
            }
            Token::Char => {
                self.advance();
                CType::Char
            }
            Token::Unsigned => {
                self.advance();
                if matches!(self.peek(), Token::Char) {
                    self.advance();
                    if matches!(self.peek(), Token::Star) {
                        self.advance();
                        return CType::UnsignedCharPtr;
                    }
                    return CType::UnsignedChar;
                }
                if matches!(self.peek(), Token::Int) {
                    self.advance();
                }
                CType::Custom("unsigned int".to_string())
            }
            Token::Struct => {
                self.advance();
                if let Token::Ident(name) = self.advance() {
                    CType::Custom(format!("struct {}", name))
                } else {
                    CType::Custom("struct".to_string())
                }
            }
            Token::Ident(name) => {
                let name = name.clone();
                self.advance();
                CType::Custom(name)
            }
            _ => {
                self.advance();
                CType::Int
            }
        };

        // Pointer
        if matches!(self.peek(), Token::Star) {
            self.advance();
            match base {
                CType::Char => return CType::CharPtr,
                CType::Int => return CType::IntPtr,
                CType::UnsignedChar => return CType::UnsignedCharPtr,
                _ => return CType::Custom(format!("{}*", base.to_c_string())),
            }
        }

        base
    }

    fn parse_param_list(&mut self) -> Vec<Param> {
        self.expect(&Token::LParen);
        let mut params = Vec::new();
        while !matches!(self.peek(), Token::RParen | Token::Eof) {
            if matches!(self.peek(), Token::Void) && {
                self.pos + 1 < self.tokens.len() && matches!(self.tokens[self.pos + 1], Token::RParen)
            } {
                self.advance(); // skip void in void param list
                break;
            }
            let ty = self.parse_type();
            if let Token::Ident(name) = self.peek().clone() {
                self.advance();
                // Check for array params like `int arr[]`
                if matches!(self.peek(), Token::LBracket) {
                    self.advance();
                    if matches!(self.peek(), Token::RBracket) {
                        self.advance();
                    }
                }
                params.push(Param { ty, name });
            }
            if matches!(self.peek(), Token::Comma) {
                self.advance();
            }
        }
        self.expect(&Token::RParen);
        params
    }

    fn parse_block_stmts(&mut self) -> Vec<Statement> {
        self.expect(&Token::LBrace);
        let mut stmts = Vec::new();
        while !matches!(self.peek(), Token::RBrace | Token::Eof) {
            stmts.push(self.parse_statement());
        }
        self.expect(&Token::RBrace);
        stmts
    }

    fn parse_statement(&mut self) -> Statement {
        match self.peek().clone() {
            Token::If => self.parse_if(),
            Token::While => self.parse_while(),
            Token::For => self.parse_for(),
            Token::Switch => self.parse_switch(),
            Token::Return => self.parse_return(),
            Token::Break => {
                self.advance();
                self.expect(&Token::Semicolon);
                Statement::Break
            }
            Token::Continue => {
                self.advance();
                self.expect(&Token::Semicolon);
                Statement::Continue
            }
            Token::LBrace => {
                let stmts = self.parse_block_stmts();
                Statement::Block(stmts)
            }
            _ => {
                // Try variable declaration or expression statement
                if self.is_type_start() && self.is_var_decl() {
                    self.parse_var_decl()
                } else {
                    self.parse_expr_or_assign_stmt()
                }
            }
        }
    }

    fn is_var_decl(&self) -> bool {
        // Look ahead: type ident (= | ; | [ | ,)
        let mut look = self.pos;
        // Skip type tokens
        while look < self.tokens.len() {
            match &self.tokens[look] {
                Token::Int | Token::Char | Token::Void | Token::Unsigned | Token::Long
                | Token::Struct | Token::Star => {
                    look += 1;
                }
                Token::Ident(_) => {
                    // Could be custom type or variable name
                    if look == self.pos {
                        // This is the type name
                        look += 1;
                        // Check for pointer
                        while look < self.tokens.len() && matches!(self.tokens[look], Token::Star) {
                            look += 1;
                        }
                    }
                    // Now should be at variable name
                    if look < self.tokens.len() && matches!(self.tokens[look], Token::Ident(_)) {
                        return true;
                    }
                    // The ident itself might be the variable — check if followed by = or ;
                    if look < self.tokens.len() {
                        return matches!(
                            self.tokens[look],
                            Token::Eq | Token::Semicolon | Token::LBracket | Token::Comma
                        );
                    }
                    return false;
                }
                _ => break,
            }
        }
        false
    }

    fn parse_var_decl(&mut self) -> Statement {
        let ty = self.parse_type();
        if let Token::Ident(name) = self.peek().clone() {
            self.advance();
            // Array declaration
            if matches!(self.peek(), Token::LBracket) {
                self.advance();
                let mut size_str = String::new();
                while !matches!(self.peek(), Token::RBracket | Token::Eof) {
                    size_str.push_str(&format!("{:?}", self.advance()));
                    // simplified: just skip to ]
                }
                self.expect(&Token::RBracket);
                let init = if matches!(self.peek(), Token::Eq) {
                    self.advance();
                    Some(self.parse_expression())
                } else {
                    None
                };
                self.expect(&Token::Semicolon);
                return Statement::VarDecl(VarDecl {
                    ty: CType::Custom(format!("{}[{}]", ty.to_c_string(), size_str.replace("IntLiteral(", "").replace(')', ""))),
                    name,
                    init,
                });
            }
            let init = if matches!(self.peek(), Token::Eq) {
                self.advance();
                Some(self.parse_expression())
            } else {
                None
            };
            self.expect(&Token::Semicolon);
            Statement::VarDecl(VarDecl { ty, name, init })
        } else {
            // Fallback
            let expr = self.parse_expression();
            self.expect(&Token::Semicolon);
            Statement::ExprStmt(expr)
        }
    }

    fn parse_expr_or_assign_stmt(&mut self) -> Statement {
        let expr = self.parse_expression();
        if matches!(
            self.peek(),
            Token::Eq | Token::PlusEq | Token::MinusEq | Token::StarEq | Token::SlashEq
        ) {
            let op = self.advance();
            let value = self.parse_expression();
            self.expect(&Token::Semicolon);
            let final_value = match op {
                Token::PlusEq => Expression::BinaryOp(
                    Box::new(expr.clone()),
                    BinOp::Add,
                    Box::new(value),
                ),
                Token::MinusEq => Expression::BinaryOp(
                    Box::new(expr.clone()),
                    BinOp::Sub,
                    Box::new(value),
                ),
                Token::StarEq => Expression::BinaryOp(
                    Box::new(expr.clone()),
                    BinOp::Mul,
                    Box::new(value),
                ),
                Token::SlashEq => Expression::BinaryOp(
                    Box::new(expr.clone()),
                    BinOp::Div,
                    Box::new(value),
                ),
                _ => value,
            };
            Statement::Assign(AssignStmt {
                target: expr,
                value: final_value,
            })
        } else {
            self.expect(&Token::Semicolon);
            Statement::ExprStmt(expr)
        }
    }

    fn parse_if(&mut self) -> Statement {
        self.advance(); // if
        self.expect(&Token::LParen);
        let condition = self.parse_expression();
        self.expect(&Token::RParen);
        let then_body = if matches!(self.peek(), Token::LBrace) {
            self.parse_block_stmts()
        } else {
            vec![self.parse_statement()]
        };
        let else_body = if matches!(self.peek(), Token::Else) {
            self.advance();
            if matches!(self.peek(), Token::LBrace) {
                Some(self.parse_block_stmts())
            } else {
                Some(vec![self.parse_statement()])
            }
        } else {
            None
        };
        Statement::If(IfStmt {
            condition,
            then_body,
            else_body,
        })
    }

    fn parse_while(&mut self) -> Statement {
        self.advance(); // while
        self.expect(&Token::LParen);
        let condition = self.parse_expression();
        self.expect(&Token::RParen);
        let body = if matches!(self.peek(), Token::LBrace) {
            self.parse_block_stmts()
        } else {
            vec![self.parse_statement()]
        };
        Statement::While(WhileStmt { condition, body })
    }

    fn parse_for(&mut self) -> Statement {
        self.advance(); // for
        self.expect(&Token::LParen);

        // Init
        let init = if matches!(self.peek(), Token::Semicolon) {
            self.advance();
            None
        } else {
            let s = if self.is_type_start() && self.is_var_decl() {
                self.parse_var_decl()
            } else {
                self.parse_expr_or_assign_stmt()
            };
            Some(Box::new(s))
        };

        // Condition
        let condition = if matches!(self.peek(), Token::Semicolon) {
            None
        } else {
            Some(self.parse_expression())
        };
        self.expect(&Token::Semicolon);

        // Update
        let update = if matches!(self.peek(), Token::RParen) {
            None
        } else {
            Some(self.parse_expression())
        };
        self.expect(&Token::RParen);

        let body = if matches!(self.peek(), Token::LBrace) {
            self.parse_block_stmts()
        } else {
            vec![self.parse_statement()]
        };

        Statement::For(ForStmt {
            init,
            condition,
            update,
            body,
        })
    }

    fn parse_switch(&mut self) -> Statement {
        self.advance(); // switch
        self.expect(&Token::LParen);
        let expr = self.parse_expression();
        self.expect(&Token::RParen);
        self.expect(&Token::LBrace);

        let mut cases = Vec::new();
        let mut default = None;

        while !matches!(self.peek(), Token::RBrace | Token::Eof) {
            if matches!(self.peek(), Token::Case) {
                self.advance();
                let value = self.parse_expression();
                self.expect(&Token::Colon);
                let mut body = Vec::new();
                while !matches!(
                    self.peek(),
                    Token::Case | Token::Default | Token::RBrace | Token::Eof
                ) {
                    body.push(self.parse_statement());
                }
                cases.push(SwitchCase { value, body });
            } else if matches!(self.peek(), Token::Default) {
                self.advance();
                self.expect(&Token::Colon);
                let mut body = Vec::new();
                while !matches!(
                    self.peek(),
                    Token::Case | Token::Default | Token::RBrace | Token::Eof
                ) {
                    body.push(self.parse_statement());
                }
                default = Some(body);
            } else {
                self.advance(); // skip
            }
        }
        self.expect(&Token::RBrace);
        Statement::Switch(SwitchStmt {
            expr,
            cases,
            default,
        })
    }

    fn parse_return(&mut self) -> Statement {
        self.advance(); // return
        if matches!(self.peek(), Token::Semicolon) {
            self.advance();
            Statement::Return(None)
        } else {
            let expr = self.parse_expression();
            self.expect(&Token::Semicolon);
            Statement::Return(Some(expr))
        }
    }

    // ─── Expression Parsing (precedence climbing) ────────────

    fn parse_expression(&mut self) -> Expression {
        self.parse_or_expr()
    }

    fn parse_or_expr(&mut self) -> Expression {
        let mut left = self.parse_and_expr();
        while matches!(self.peek(), Token::PipePipe) {
            self.advance();
            let right = self.parse_and_expr();
            left = Expression::BinaryOp(Box::new(left), BinOp::Or, Box::new(right));
        }
        left
    }

    fn parse_and_expr(&mut self) -> Expression {
        let mut left = self.parse_bitor_expr();
        while matches!(self.peek(), Token::AndAnd) {
            self.advance();
            let right = self.parse_bitor_expr();
            left = Expression::BinaryOp(Box::new(left), BinOp::And, Box::new(right));
        }
        left
    }

    fn parse_bitor_expr(&mut self) -> Expression {
        let mut left = self.parse_bitxor_expr();
        while matches!(self.peek(), Token::Pipe) {
            self.advance();
            let right = self.parse_bitxor_expr();
            left = Expression::BinaryOp(Box::new(left), BinOp::BitOr, Box::new(right));
        }
        left
    }

    fn parse_bitxor_expr(&mut self) -> Expression {
        let mut left = self.parse_bitand_expr();
        while matches!(self.peek(), Token::Caret) {
            self.advance();
            let right = self.parse_bitand_expr();
            left = Expression::BinaryOp(Box::new(left), BinOp::BitXor, Box::new(right));
        }
        left
    }

    fn parse_bitand_expr(&mut self) -> Expression {
        let mut left = self.parse_equality_expr();
        while matches!(self.peek(), Token::Ampersand) {
            self.advance();
            let right = self.parse_equality_expr();
            left = Expression::BinaryOp(Box::new(left), BinOp::BitAnd, Box::new(right));
        }
        left
    }

    fn parse_equality_expr(&mut self) -> Expression {
        let mut left = self.parse_comparison_expr();
        while matches!(self.peek(), Token::EqEq | Token::Neq) {
            let op = match self.advance() {
                Token::EqEq => BinOp::Eq,
                Token::Neq => BinOp::Neq,
                _ => unreachable!(),
            };
            let right = self.parse_comparison_expr();
            left = Expression::BinaryOp(Box::new(left), op, Box::new(right));
        }
        left
    }

    fn parse_comparison_expr(&mut self) -> Expression {
        let mut left = self.parse_shift_expr();
        while matches!(self.peek(), Token::Lt | Token::Gt | Token::Le | Token::Ge) {
            let op = match self.advance() {
                Token::Lt => BinOp::Lt,
                Token::Gt => BinOp::Gt,
                Token::Le => BinOp::Le,
                Token::Ge => BinOp::Ge,
                _ => unreachable!(),
            };
            let right = self.parse_shift_expr();
            left = Expression::BinaryOp(Box::new(left), op, Box::new(right));
        }
        left
    }

    fn parse_shift_expr(&mut self) -> Expression {
        let mut left = self.parse_add_expr();
        while matches!(self.peek(), Token::Shl | Token::Shr) {
            let op = match self.advance() {
                Token::Shl => BinOp::Shl,
                Token::Shr => BinOp::Shr,
                _ => unreachable!(),
            };
            let right = self.parse_add_expr();
            left = Expression::BinaryOp(Box::new(left), op, Box::new(right));
        }
        left
    }

    fn parse_add_expr(&mut self) -> Expression {
        let mut left = self.parse_mul_expr();
        while matches!(self.peek(), Token::Plus | Token::Minus) {
            let op = match self.advance() {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => unreachable!(),
            };
            let right = self.parse_mul_expr();
            left = Expression::BinaryOp(Box::new(left), op, Box::new(right));
        }
        left
    }

    fn parse_mul_expr(&mut self) -> Expression {
        let mut left = self.parse_unary_expr();
        while matches!(self.peek(), Token::Star | Token::Slash | Token::Percent) {
            let op = match self.advance() {
                Token::Star => BinOp::Mul,
                Token::Slash => BinOp::Div,
                Token::Percent => BinOp::Mod,
                _ => unreachable!(),
            };
            let right = self.parse_unary_expr();
            left = Expression::BinaryOp(Box::new(left), op, Box::new(right));
        }
        left
    }

    fn parse_unary_expr(&mut self) -> Expression {
        match self.peek().clone() {
            Token::Minus => {
                self.advance();
                let expr = self.parse_unary_expr();
                Expression::UnaryOp(UnaryOp::Neg, Box::new(expr))
            }
            Token::Bang => {
                self.advance();
                let expr = self.parse_unary_expr();
                Expression::UnaryOp(UnaryOp::Not, Box::new(expr))
            }
            Token::Tilde => {
                self.advance();
                let expr = self.parse_unary_expr();
                Expression::UnaryOp(UnaryOp::BitNot, Box::new(expr))
            }
            Token::Star => {
                self.advance();
                let expr = self.parse_unary_expr();
                Expression::Deref(Box::new(expr))
            }
            Token::Ampersand => {
                self.advance();
                let expr = self.parse_unary_expr();
                Expression::AddrOf(Box::new(expr))
            }
            Token::PlusPlus => {
                self.advance();
                let expr = self.parse_postfix_expr();
                Expression::Raw(format!("++{}", expr_to_raw(&expr)))
            }
            Token::MinusMinus => {
                self.advance();
                let expr = self.parse_postfix_expr();
                Expression::Raw(format!("--{}", expr_to_raw(&expr)))
            }
            Token::LParen => {
                // Check for cast: (type)expr
                if self.is_cast() {
                    self.advance(); // (
                    let ty = self.parse_type();
                    self.expect(&Token::RParen);
                    let expr = self.parse_unary_expr();
                    Expression::Cast(ty, Box::new(expr))
                } else {
                    self.parse_postfix_expr()
                }
            }
            Token::Sizeof => {
                self.advance();
                self.expect(&Token::LParen);
                let mut type_str = String::new();
                while !matches!(self.peek(), Token::RParen | Token::Eof) {
                    match self.advance() {
                        Token::Ident(s) => type_str.push_str(&s),
                        Token::Int => type_str.push_str("int"),
                        Token::Char => type_str.push_str("char"),
                        Token::Star => type_str.push('*'),
                        Token::Unsigned => type_str.push_str("unsigned "),
                        _ => {}
                    }
                }
                self.expect(&Token::RParen);
                Expression::SizeOf(type_str)
            }
            _ => self.parse_postfix_expr(),
        }
    }

    fn is_cast(&self) -> bool {
        // (type) pattern
        if !matches!(self.peek(), Token::LParen) {
            return false;
        }
        if self.pos + 1 >= self.tokens.len() {
            return false;
        }
        matches!(
            self.tokens[self.pos + 1],
            Token::Int | Token::Char | Token::Void | Token::Unsigned | Token::Long
        )
    }

    fn parse_postfix_expr(&mut self) -> Expression {
        let mut expr = self.parse_primary_expr();
        loop {
            match self.peek() {
                Token::LParen => {
                    // Function call
                    if let Expression::Ident(name) = &expr {
                        let name = name.clone();
                        let args = self.parse_arg_list();
                        expr = Expression::FuncCall(name, args);
                    } else {
                        break;
                    }
                }
                Token::LBracket => {
                    self.advance();
                    let index = self.parse_expression();
                    self.expect(&Token::RBracket);
                    expr = Expression::ArrayAccess(Box::new(expr), Box::new(index));
                }
                Token::PlusPlus => {
                    self.advance();
                    expr = Expression::Raw(format!("{}++", expr_to_raw(&expr)));
                }
                Token::MinusMinus => {
                    self.advance();
                    expr = Expression::Raw(format!("{}--", expr_to_raw(&expr)));
                }
                Token::Arrow => {
                    self.advance();
                    if let Token::Ident(field) = self.advance() {
                        expr = Expression::Raw(format!("{}->{}", expr_to_raw(&expr), field));
                    }
                }
                Token::Dot => {
                    self.advance();
                    if let Token::Ident(field) = self.advance() {
                        expr = Expression::Raw(format!("{}.{}", expr_to_raw(&expr), field));
                    }
                }
                _ => break,
            }
        }
        expr
    }

    fn parse_primary_expr(&mut self) -> Expression {
        match self.peek().clone() {
            Token::IntLiteral(n) => {
                self.advance();
                Expression::IntLit(n)
            }
            Token::StringLiteral(s) => {
                self.advance();
                Expression::StringLit(s)
            }
            Token::CharLiteral(c) => {
                self.advance();
                Expression::CharLit(c)
            }
            Token::Ident(name) => {
                self.advance();
                Expression::Ident(name)
            }
            Token::LParen => {
                self.advance();
                let expr = self.parse_expression();
                self.expect(&Token::RParen);
                expr
            }
            Token::LBrace => {
                // Array initializer { ... }
                self.advance();
                let mut elems = Vec::new();
                while !matches!(self.peek(), Token::RBrace | Token::Eof) {
                    elems.push(self.parse_expression());
                    if matches!(self.peek(), Token::Comma) {
                        self.advance();
                    }
                }
                self.expect(&Token::RBrace);
                Expression::ArrayInit(elems)
            }
            _ => {
                self.advance();
                Expression::IntLit(0)
            }
        }
    }

    fn parse_arg_list(&mut self) -> Vec<Expression> {
        self.expect(&Token::LParen);
        let mut args = Vec::new();
        while !matches!(self.peek(), Token::RParen | Token::Eof) {
            args.push(self.parse_expression());
            if matches!(self.peek(), Token::Comma) {
                self.advance();
            }
        }
        self.expect(&Token::RParen);
        args
    }
}

// Helper: convert an expression back to raw C string (for postfix operators etc.)
fn expr_to_raw(expr: &Expression) -> String {
    use crate::codegen::CodeGenerator;
    let mut gen = CodeGenerator::new();
    gen.emit_expression(expr);
    gen.get_output().trim().to_string()
}

/// Convenience function to parse C source code into a Program AST.
pub fn parse_c(source: &str) -> Program {
    let mut tokenizer = Tokenizer::new(source);
    let tokens = tokenizer.tokenize();
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}

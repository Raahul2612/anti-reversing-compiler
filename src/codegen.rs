/// Code generator: walks the AST and emits valid C source code.

use crate::ast::*;

pub struct CodeGenerator {
    output: String,
    indent: usize,
}

impl CodeGenerator {
    pub fn new() -> Self {
        Self {
            output: String::new(),
            indent: 0,
        }
    }

    pub fn generate(&mut self, program: &Program) -> String {
        // Emit includes
        for inc in &program.includes {
            self.emit_line(&format!("#include {}", inc));
        }
        if !program.includes.is_empty() {
            self.emit_line("");
        }

        // Emit globals
        for item in &program.globals {
            match item {
                TopLevel::FunctionDef(func) => self.emit_function(func),
                TopLevel::GlobalVar(var) => self.emit_global_var(var),
                TopLevel::RawDecl(raw) => {
                    self.emit_line(raw);
                }
            }
            self.emit_line("");
        }

        self.output.clone()
    }

    pub fn get_output(&self) -> &str {
        &self.output
    }

    fn emit_line(&mut self, line: &str) {
        if line.is_empty() {
            self.output.push('\n');
        } else {
            let indent_str = "    ".repeat(self.indent);
            self.output.push_str(&indent_str);
            self.output.push_str(line);
            self.output.push('\n');
        }
    }

    fn emit_raw(&mut self, s: &str) {
        self.output.push_str(s);
    }

    fn emit_function(&mut self, func: &FunctionDef) {
        let params: Vec<String> = func
            .params
            .iter()
            .map(|p| format!("{} {}", p.ty.to_c_string(), p.name))
            .collect();
        self.emit_line(&format!(
            "{} {}({}) {{",
            func.return_type.to_c_string(),
            func.name,
            params.join(", ")
        ));
        self.indent += 1;
        for stmt in &func.body {
            self.emit_statement(stmt);
        }
        self.indent -= 1;
        self.emit_line("}");
    }

    fn emit_global_var(&mut self, var: &VarDecl) {
        let (type_str, array_suffix) = Self::split_array_type(&var.ty.to_c_string());
        if let Some(init) = &var.init {
            let mut init_str = String::new();
            self.emit_expr_to_string(init, &mut init_str);
            self.emit_line(&format!(
                "{} {}{} = {};",
                type_str,
                var.name,
                array_suffix,
                init_str
            ));
        } else {
            self.emit_line(&format!("{} {}{};", type_str, var.name, array_suffix));
        }
    }

    /// Split a type string like "unsigned char[]" into ("unsigned char", "[]").
    /// This is needed because C array declarations require `type name[]` syntax.
    fn split_array_type(type_str: &str) -> (String, String) {
        if type_str.ends_with("[]") {
            (type_str[..type_str.len() - 2].to_string(), "[]".to_string())
        } else {
            (type_str.to_string(), String::new())
        }
    }

    fn emit_statement(&mut self, stmt: &Statement) {
        match stmt {
            Statement::VarDecl(var) => {
                let (type_str, array_suffix) = Self::split_array_type(&var.ty.to_c_string());
                if let Some(init) = &var.init {
                    let mut init_str = String::new();
                    self.emit_expr_to_string(init, &mut init_str);
                    self.emit_line(&format!(
                        "{} {}{} = {};",
                        type_str,
                        var.name,
                        array_suffix,
                        init_str
                    ));
                } else {
                    self.emit_line(&format!("{} {}{};", type_str, var.name, array_suffix));
                }
            }
            Statement::Assign(assign) => {
                let mut target = String::new();
                self.emit_expr_to_string(&assign.target, &mut target);
                let mut value = String::new();
                self.emit_expr_to_string(&assign.value, &mut value);
                self.emit_line(&format!("{} = {};", target, value));
            }
            Statement::If(if_stmt) => {
                let mut cond = String::new();
                self.emit_expr_to_string(&if_stmt.condition, &mut cond);
                self.emit_line(&format!("if ({}) {{", cond));
                self.indent += 1;
                for s in &if_stmt.then_body {
                    self.emit_statement(s);
                }
                self.indent -= 1;
                if let Some(else_body) = &if_stmt.else_body {
                    self.emit_line("} else {");
                    self.indent += 1;
                    for s in else_body {
                        self.emit_statement(s);
                    }
                    self.indent -= 1;
                }
                self.emit_line("}");
            }
            Statement::While(while_stmt) => {
                let mut cond = String::new();
                self.emit_expr_to_string(&while_stmt.condition, &mut cond);
                self.emit_line(&format!("while ({}) {{", cond));
                self.indent += 1;
                for s in &while_stmt.body {
                    self.emit_statement(s);
                }
                self.indent -= 1;
                self.emit_line("}");
            }
            Statement::For(for_stmt) => {
                let mut init_str = String::new();
                if let Some(init) = &for_stmt.init {
                    self.emit_stmt_inline(init, &mut init_str);
                }
                let mut cond_str = String::new();
                if let Some(cond) = &for_stmt.condition {
                    self.emit_expr_to_string(cond, &mut cond_str);
                }
                let mut update_str = String::new();
                if let Some(update) = &for_stmt.update {
                    self.emit_expr_to_string(update, &mut update_str);
                }
                self.emit_line(&format!(
                    "for ({}; {}; {}) {{",
                    init_str.trim_end_matches(';').trim(),
                    cond_str,
                    update_str
                ));
                self.indent += 1;
                for s in &for_stmt.body {
                    self.emit_statement(s);
                }
                self.indent -= 1;
                self.emit_line("}");
            }
            Statement::Return(expr) => {
                if let Some(e) = expr {
                    let mut val = String::new();
                    self.emit_expr_to_string(e, &mut val);
                    self.emit_line(&format!("return {};", val));
                } else {
                    self.emit_line("return;");
                }
            }
            Statement::ExprStmt(expr) => {
                let mut val = String::new();
                self.emit_expr_to_string(expr, &mut val);
                self.emit_line(&format!("{};", val));
            }
            Statement::Block(stmts) => {
                self.emit_line("{");
                self.indent += 1;
                for s in stmts {
                    self.emit_statement(s);
                }
                self.indent -= 1;
                self.emit_line("}");
            }
            Statement::Switch(switch) => {
                let mut expr = String::new();
                self.emit_expr_to_string(&switch.expr, &mut expr);
                self.emit_line(&format!("switch ({}) {{", expr));
                self.indent += 1;
                for case in &switch.cases {
                    let mut val = String::new();
                    self.emit_expr_to_string(&case.value, &mut val);
                    self.emit_line(&format!("case {}:", val));
                    self.indent += 1;
                    for s in &case.body {
                        self.emit_statement(s);
                    }
                    self.indent -= 1;
                }
                if let Some(default) = &switch.default {
                    self.emit_line("default:");
                    self.indent += 1;
                    for s in default {
                        self.emit_statement(s);
                    }
                    self.indent -= 1;
                }
                self.indent -= 1;
                self.emit_line("}");
            }
            Statement::Break => {
                self.emit_line("break;");
            }
            Statement::Continue => {
                self.emit_line("continue;");
            }
            Statement::Raw(raw) => {
                self.emit_line(raw);
            }
        }
    }

    fn emit_stmt_inline(&self, stmt: &Statement, out: &mut String) {
        match stmt {
            Statement::VarDecl(var) => {
                out.push_str(&format!("{} {}", var.ty.to_c_string(), var.name));
                if let Some(init) = &var.init {
                    out.push_str(" = ");
                    self.emit_expr_to_string(init, out);
                }
                out.push(';');
            }
            Statement::Assign(assign) => {
                self.emit_expr_to_string(&assign.target, out);
                out.push_str(" = ");
                self.emit_expr_to_string(&assign.value, out);
                out.push(';');
            }
            Statement::ExprStmt(expr) => {
                self.emit_expr_to_string(expr, out);
                out.push(';');
            }
            _ => {}
        }
    }

    pub fn emit_expression(&mut self, expr: &Expression) {
        let mut s = String::new();
        self.emit_expr_to_string(expr, &mut s);
        self.emit_raw(&s);
    }

    fn emit_expr_to_string(&self, expr: &Expression, out: &mut String) {
        match expr {
            Expression::IntLit(n) => out.push_str(&n.to_string()),
            Expression::StringLit(s) => {
                out.push('"');
                for c in s.chars() {
                    match c {
                        '\n' => out.push_str("\\n"),
                        '\t' => out.push_str("\\t"),
                        '\r' => out.push_str("\\r"),
                        '\\' => out.push_str("\\\\"),
                        '"' => out.push_str("\\\""),
                        '\0' => out.push_str("\\0"),
                        c if c.is_ascii_graphic() || c == ' ' => out.push(c),
                        c => out.push_str(&format!("\\x{:02x}", c as u32)),
                    }
                }
                out.push('"');
            }
            Expression::CharLit(c) => {
                out.push('\'');
                match c {
                    '\n' => out.push_str("\\n"),
                    '\t' => out.push_str("\\t"),
                    '\\' => out.push_str("\\\\"),
                    '\'' => out.push_str("\\'"),
                    '\0' => out.push_str("\\0"),
                    c => out.push(*c),
                }
                out.push('\'');
            }
            Expression::Ident(name) => out.push_str(name),
            Expression::BinaryOp(left, op, right) => {
                out.push('(');
                self.emit_expr_to_string(left, out);
                out.push(' ');
                out.push_str(op.to_c_string());
                out.push(' ');
                self.emit_expr_to_string(right, out);
                out.push(')');
            }
            Expression::UnaryOp(op, expr) => {
                out.push_str(op.to_c_string());
                out.push('(');
                self.emit_expr_to_string(expr, out);
                out.push(')');
            }
            Expression::FuncCall(name, args) => {
                out.push_str(name);
                out.push('(');
                for (i, arg) in args.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    self.emit_expr_to_string(arg, out);
                }
                out.push(')');
            }
            Expression::ArrayAccess(arr, idx) => {
                self.emit_expr_to_string(arr, out);
                out.push('[');
                self.emit_expr_to_string(idx, out);
                out.push(']');
            }
            Expression::Cast(ty, expr) => {
                out.push('(');
                out.push_str(&ty.to_c_string());
                out.push(')');
                self.emit_expr_to_string(expr, out);
            }
            Expression::SizeOf(ty) => {
                out.push_str(&format!("sizeof({})", ty));
            }
            Expression::ArrayInit(elems) => {
                out.push('{');
                for (i, elem) in elems.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    self.emit_expr_to_string(elem, out);
                }
                out.push('}');
            }
            Expression::Deref(expr) => {
                out.push_str("*(");
                self.emit_expr_to_string(expr, out);
                out.push(')');
            }
            Expression::AddrOf(expr) => {
                out.push_str("&(");
                self.emit_expr_to_string(expr, out);
                out.push(')');
            }
            Expression::Raw(s) => out.push_str(s),
        }
    }
}

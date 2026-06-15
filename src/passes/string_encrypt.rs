/// String Encryption Pass
///
/// Detects all string literals in the AST, encrypts them with XOR,
/// and replaces them with calls to a runtime decryption function.

use crate::ast::*;
use crate::passes::ObfuscationPass;
use rand::Rng;

pub struct StringEncryptPass;

impl ObfuscationPass for StringEncryptPass {
    fn name(&self) -> &str {
        "String Encryption"
    }

    fn apply(&self, program: &mut Program) {
        let mut encrypted_strings: Vec<EncryptedString> = Vec::new();
        let mut counter: usize = 0;

        // Walk all functions and encrypt strings
        for item in &mut program.globals {
            if let TopLevel::FunctionDef(func) = item {
                for stmt in &mut func.body {
                    Self::encrypt_in_statement(stmt, &mut encrypted_strings, &mut counter);
                }
            }
        }

        if encrypted_strings.is_empty() {
            return;
        }

        // Add #include <string.h> if not present
        if !program.includes.iter().any(|i| i.contains("string.h")) {
            program.includes.push("<string.h>".to_string());
        }

        // Insert the decryption function at the top of globals
        // Ensure #include <stdlib.h> for malloc
        if !program.includes.iter().any(|i| i.contains("stdlib.h")) {
            program.includes.push("<stdlib.h>".to_string());
        }

        let decrypt_func = TopLevel::RawDecl(
            r#"static char* __anti_rev_decrypt(const unsigned char* data, int len, unsigned char key) {
    char* buf = (char*)malloc(len + 1);
    int i;
    for (i = 0; i < len; i++) {
        buf[i] = data[i] ^ key;
    }
    buf[i] = '\0';
    return buf;
}"#
            .to_string(),
        );

        // Insert encrypted data arrays and the decryption function
        let mut new_globals = vec![decrypt_func];
        for es in &encrypted_strings {
            let bytes_str: Vec<String> = es.encrypted_bytes.iter().map(|b| format!("0x{:02x}", b)).collect();
            new_globals.push(TopLevel::RawDecl(format!(
                "static const unsigned char {}[] = {{{}}};",
                es.array_name,
                bytes_str.join(", ")
            )));
        }

        // Prepend new globals before existing ones
        new_globals.extend(program.globals.drain(..));
        program.globals = new_globals;
    }
}

#[allow(dead_code)]
struct EncryptedString {
    array_name: String,
    encrypted_bytes: Vec<u8>,
    key: u8,
    len: usize,
}

impl StringEncryptPass {
    fn encrypt_in_statement(
        stmt: &mut Statement,
        encrypted: &mut Vec<EncryptedString>,
        counter: &mut usize,
    ) {
        match stmt {
            Statement::VarDecl(var) => {
                if let Some(init) = &mut var.init {
                    Self::encrypt_in_expression(init, encrypted, counter);
                }
            }
            Statement::Assign(assign) => {
                Self::encrypt_in_expression(&mut assign.value, encrypted, counter);
            }
            Statement::If(if_stmt) => {
                Self::encrypt_in_expression(&mut if_stmt.condition, encrypted, counter);
                for s in &mut if_stmt.then_body {
                    Self::encrypt_in_statement(s, encrypted, counter);
                }
                if let Some(else_body) = &mut if_stmt.else_body {
                    for s in else_body {
                        Self::encrypt_in_statement(s, encrypted, counter);
                    }
                }
            }
            Statement::While(w) => {
                Self::encrypt_in_expression(&mut w.condition, encrypted, counter);
                for s in &mut w.body {
                    Self::encrypt_in_statement(s, encrypted, counter);
                }
            }
            Statement::For(f) => {
                if let Some(init) = &mut f.init {
                    Self::encrypt_in_statement(init, encrypted, counter);
                }
                if let Some(cond) = &mut f.condition {
                    Self::encrypt_in_expression(cond, encrypted, counter);
                }
                if let Some(update) = &mut f.update {
                    Self::encrypt_in_expression(update, encrypted, counter);
                }
                for s in &mut f.body {
                    Self::encrypt_in_statement(s, encrypted, counter);
                }
            }
            Statement::Return(Some(expr)) => {
                Self::encrypt_in_expression(expr, encrypted, counter);
            }
            Statement::ExprStmt(expr) => {
                Self::encrypt_in_expression(expr, encrypted, counter);
            }
            Statement::Block(stmts) => {
                for s in stmts {
                    Self::encrypt_in_statement(s, encrypted, counter);
                }
            }
            Statement::Switch(sw) => {
                Self::encrypt_in_expression(&mut sw.expr, encrypted, counter);
                for case in &mut sw.cases {
                    for s in &mut case.body {
                        Self::encrypt_in_statement(s, encrypted, counter);
                    }
                }
                if let Some(default) = &mut sw.default {
                    for s in default {
                        Self::encrypt_in_statement(s, encrypted, counter);
                    }
                }
            }
            _ => {}
        }
    }

    fn encrypt_in_expression(
        expr: &mut Expression,
        encrypted: &mut Vec<EncryptedString>,
        counter: &mut usize,
    ) {
        match expr {
            Expression::StringLit(s) => {
                let mut rng = rand::thread_rng();
                let key: u8 = rng.gen_range(1..=255);
                let bytes: Vec<u8> = s.bytes().map(|b| b ^ key).collect();
                let len = bytes.len();
                let array_name = format!("__enc_str_{}", counter);
                *counter += 1;

                encrypted.push(EncryptedString {
                    array_name: array_name.clone(),
                    encrypted_bytes: bytes,
                    key,
                    len,
                });

                // Replace the string literal with a call to the decryption function
                *expr = Expression::FuncCall(
                    "__anti_rev_decrypt".to_string(),
                    vec![
                        Expression::Ident(array_name),
                        Expression::IntLit(len as i64),
                        Expression::IntLit(key as i64),
                    ],
                );
            }
            Expression::BinaryOp(left, _, right) => {
                Self::encrypt_in_expression(left, encrypted, counter);
                Self::encrypt_in_expression(right, encrypted, counter);
            }
            Expression::UnaryOp(_, inner) => {
                Self::encrypt_in_expression(inner, encrypted, counter);
            }
            Expression::FuncCall(_, args) => {
                for arg in args {
                    Self::encrypt_in_expression(arg, encrypted, counter);
                }
            }
            Expression::ArrayAccess(arr, idx) => {
                Self::encrypt_in_expression(arr, encrypted, counter);
                Self::encrypt_in_expression(idx, encrypted, counter);
            }
            Expression::Cast(_, inner) => {
                Self::encrypt_in_expression(inner, encrypted, counter);
            }
            Expression::Deref(inner) | Expression::AddrOf(inner) => {
                Self::encrypt_in_expression(inner, encrypted, counter);
            }
            _ => {}
        }
    }
}

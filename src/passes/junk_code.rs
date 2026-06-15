/// Junk Code / Dead Code Injection Pass
///
/// Adds random unused functions, fake conditional branches, and
/// unused variable declarations to increase program complexity
/// and make reverse engineering harder.

use crate::ast::*;
use crate::passes::ObfuscationPass;
use rand::Rng;

pub struct JunkCodePass;

impl ObfuscationPass for JunkCodePass {
    fn name(&self) -> &str {
        "Dead Code / Junk Code Injection"
    }

    fn apply(&self, program: &mut Program) {
        let mut rng = rand::thread_rng();

        // Generate 3-5 random junk functions
        let num_junk_funcs = rng.gen_range(3..=5);
        let mut junk_funcs = Vec::new();
        for i in 0..num_junk_funcs {
            junk_funcs.push(self.generate_junk_function(i, &mut rng));
        }

        // Insert junk statements into existing functions
        for item in &mut program.globals {
            if let TopLevel::FunctionDef(func) = item {
                self.inject_junk_statements(&mut func.body, &mut rng);
            }
        }

        // Add junk functions to program (interspersed with existing code)
        let original_len = program.globals.len();
        for (i, junk) in junk_funcs.into_iter().enumerate() {
            let pos = if original_len > 0 {
                rng.gen_range(0..=program.globals.len())
            } else {
                i
            };
            program.globals.insert(pos, TopLevel::FunctionDef(junk));
        }
    }
}

impl JunkCodePass {
    fn generate_junk_function(&self, idx: usize, rng: &mut impl Rng) -> FunctionDef {
        let prefixes = [
            "internal_validate", "check_integrity", "compute_hash",
            "process_buffer", "transform_data", "verify_checksum",
            "decode_payload", "encrypt_block", "analyze_input",
            "sanitize_value",
        ];
        let name = format!("__{}_{}",
            prefixes[rng.gen_range(0..prefixes.len())],
            idx
        );

        let return_type = if rng.gen_bool(0.5) { CType::Int } else { CType::Void };
        let num_params = rng.gen_range(1..=3);
        let params: Vec<Param> = (0..num_params)
            .map(|j| Param {
                ty: CType::Int,
                name: format!("__p{}", j),
            })
            .collect();

        let mut body = Vec::new();

        // Add some local variables
        for j in 0..rng.gen_range(2..=4) {
            body.push(Statement::VarDecl(VarDecl {
                ty: CType::Int,
                name: format!("__local_{}", j),
                init: Some(Expression::BinaryOp(
                    Box::new(Expression::Ident(format!("__p0"))),
                    match rng.gen_range(0..4) {
                        0 => BinOp::Add,
                        1 => BinOp::Mul,
                        2 => BinOp::BitXor,
                        _ => BinOp::Sub,
                    },
                    Box::new(Expression::IntLit(rng.gen_range(1..=255))),
                )),
            }));
        }

        // Add some fake loops
        let loop_var = "__jnk_i".to_string();
        body.push(Statement::VarDecl(VarDecl {
            ty: CType::Int,
            name: loop_var.clone(),
            init: None,
        }));
        body.push(Statement::For(ForStmt {
            init: Some(Box::new(Statement::Assign(AssignStmt {
                target: Expression::Ident(loop_var.clone()),
                value: Expression::IntLit(0),
            }))),
            condition: Some(Expression::BinaryOp(
                Box::new(Expression::Ident(loop_var.clone())),
                BinOp::Lt,
                Box::new(Expression::IntLit(rng.gen_range(5..20))),
            )),
            update: Some(Expression::Raw(format!("{}++", loop_var))),
            body: vec![
                Statement::Assign(AssignStmt {
                    target: Expression::Ident("__local_0".to_string()),
                    value: Expression::BinaryOp(
                        Box::new(Expression::Ident("__local_0".to_string())),
                        BinOp::BitXor,
                        Box::new(Expression::Ident(loop_var.clone())),
                    ),
                }),
            ],
        }));

        // Add an if with dead branch
        body.push(Statement::If(IfStmt {
            condition: Expression::BinaryOp(
                Box::new(Expression::Ident("__local_0".to_string())),
                BinOp::Gt,
                Box::new(Expression::IntLit(rng.gen_range(10000..99999))),
            ),
            then_body: vec![Statement::Assign(AssignStmt {
                target: Expression::Ident("__local_0".to_string()),
                value: Expression::BinaryOp(
                    Box::new(Expression::Ident("__local_0".to_string())),
                    BinOp::Mul,
                    Box::new(Expression::IntLit(rng.gen_range(2..10))),
                ),
            })],
            else_body: Some(vec![Statement::Assign(AssignStmt {
                target: Expression::Ident("__local_0".to_string()),
                value: Expression::BinaryOp(
                    Box::new(Expression::Ident("__local_0".to_string())),
                    BinOp::Add,
                    Box::new(Expression::IntLit(rng.gen_range(1..100))),
                ),
            })]),
        }));

        // Return statement
        match return_type {
            CType::Int => {
                body.push(Statement::Return(Some(Expression::Ident("__local_0".to_string()))));
            }
            _ => {
                body.push(Statement::Return(None));
            }
        }

        FunctionDef {
            return_type,
            name,
            params,
            body,
        }
    }

    fn inject_junk_statements(&self, stmts: &mut Vec<Statement>, rng: &mut impl Rng) {
        let mut new_stmts = Vec::new();
        let junk_var_counter = rng.gen_range(100..999);

        // Insert a few dead variables at the start
        for j in 0..rng.gen_range(1..=3) {
            new_stmts.push(Statement::Raw(format!(
                "volatile int __dead_{}_{} = {};",
                junk_var_counter,
                j,
                rng.gen_range(0..65535)
            )));
        }

        for stmt in stmts.drain(..) {
            new_stmts.push(stmt);

            // 20% chance to inject a dead branch after each statement
            if rng.gen_bool(0.2) {
                new_stmts.push(Statement::If(IfStmt {
                    condition: Expression::BinaryOp(
                        Box::new(Expression::IntLit(0)),
                        BinOp::Eq,
                        Box::new(Expression::IntLit(1)),
                    ),
                    then_body: vec![Statement::Raw(format!(
                        "volatile int __neverreach_{} = {};",
                        rng.gen_range(10000..99999),
                        rng.gen_range(0..1000)
                    ))],
                    else_body: None,
                }));
            }
        }

        *stmts = new_stmts;
    }
}

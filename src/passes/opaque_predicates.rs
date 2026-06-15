/// Opaque Predicate Injection Pass
///
/// Inserts mathematical conditions that always evaluate to the same value
/// (true or false) to confuse static analysis. The added conditions use
/// modular arithmetic identities that are non-obvious to decompilers.

use crate::ast::*;
use crate::passes::ObfuscationPass;
use rand::Rng;

pub struct OpaquePredicatePass;

impl ObfuscationPass for OpaquePredicatePass {
    fn name(&self) -> &str {
        "Opaque Predicate Injection"
    }

    fn apply(&self, program: &mut Program) {
        for item in &mut program.globals {
            if let TopLevel::FunctionDef(func) = item {
                let mut new_body = Vec::new();
                // Insert opaque variable at the top of the function
                let opaque_var = format!("__opq_{}", func.name);
                new_body.push(Statement::VarDecl(VarDecl {
                    ty: CType::Int,
                    name: opaque_var.clone(),
                    init: Some(Expression::FuncCall(
                        "rand".to_string(),
                        vec![],
                    )),
                }));

                for stmt in &func.body {
                    self.inject_predicates(stmt, &opaque_var, &mut new_body);
                }
                func.body = new_body;
            }
        }

        // Make sure stdlib.h is included for rand()
        if !program.includes.iter().any(|i| i.contains("stdlib.h")) {
            program.includes.push("<stdlib.h>".to_string());
        }
    }
}

impl OpaquePredicatePass {
    fn inject_predicates(
        &self,
        stmt: &Statement,
        opaque_var: &str,
        out: &mut Vec<Statement>,
    ) {
        let mut rng = rand::thread_rng();

        // Only inject predicates around some statements (30% chance)
        if rng.gen_bool(0.3) && self.is_wrappable(stmt) {
            let predicate = self.generate_opaque_true(opaque_var, &mut rng);
            let junk = self.generate_junk_statement(&mut rng);

            out.push(Statement::If(IfStmt {
                condition: predicate,
                then_body: vec![stmt.clone()],
                else_body: Some(vec![junk]),
            }));
        } else {
            out.push(stmt.clone());
        }
    }

    fn is_wrappable(&self, stmt: &Statement) -> bool {
        // Note: VarDecl is excluded because wrapping it in if/else
        // creates a local scope that hides the variable from subsequent code.
        matches!(
            stmt,
            Statement::ExprStmt(_)
                | Statement::Assign(_)
        )
    }

    /// Generate an expression that always evaluates to true.
    fn generate_opaque_true(&self, var: &str, rng: &mut impl Rng) -> Expression {
        let patterns: Vec<Box<dyn Fn(&str) -> Expression>> = vec![
            // (x*x + x) % 2 == 0  — always true (x*(x+1) is always even)
            Box::new(|v: &str| {
                Expression::BinaryOp(
                    Box::new(Expression::BinaryOp(
                        Box::new(Expression::BinaryOp(
                            Box::new(Expression::BinaryOp(
                                Box::new(Expression::Ident(v.to_string())),
                                BinOp::Mul,
                                Box::new(Expression::Ident(v.to_string())),
                            )),
                            BinOp::Add,
                            Box::new(Expression::Ident(v.to_string())),
                        )),
                        BinOp::Mod,
                        Box::new(Expression::IntLit(2)),
                    )),
                    BinOp::Eq,
                    Box::new(Expression::IntLit(0)),
                )
            }),
            // (x | 1) != 0  — always true
            Box::new(|v: &str| {
                Expression::BinaryOp(
                    Box::new(Expression::BinaryOp(
                        Box::new(Expression::Ident(v.to_string())),
                        BinOp::BitOr,
                        Box::new(Expression::IntLit(1)),
                    )),
                    BinOp::Neq,
                    Box::new(Expression::IntLit(0)),
                )
            }),
            // (7 * x * x - 1) % 2 != 0 — always true (7x² is always even+1 or odd)
            Box::new(|v: &str| {
                Expression::BinaryOp(
                    Box::new(Expression::BinaryOp(
                        Box::new(Expression::BinaryOp(
                            Box::new(Expression::BinaryOp(
                                Box::new(Expression::IntLit(7)),
                                BinOp::Mul,
                                Box::new(Expression::BinaryOp(
                                    Box::new(Expression::Ident(v.to_string())),
                                    BinOp::Mul,
                                    Box::new(Expression::Ident(v.to_string())),
                                )),
                            )),
                            BinOp::Sub,
                            Box::new(Expression::IntLit(1)),
                        )),
                        BinOp::Mod,
                        Box::new(Expression::IntLit(2)),
                    )),
                    BinOp::Eq,
                    Box::new(Expression::IntLit(0)),
                )
            }),
            // ((x * x) % 4) != 3 — always true (squares mod 4 are 0 or 1, never 3)
            Box::new(|v: &str| {
                Expression::BinaryOp(
                    Box::new(Expression::BinaryOp(
                        Box::new(Expression::BinaryOp(
                            Box::new(Expression::Ident(v.to_string())),
                            BinOp::Mul,
                            Box::new(Expression::Ident(v.to_string())),
                        )),
                        BinOp::Mod,
                        Box::new(Expression::IntLit(4)),
                    )),
                    BinOp::Neq,
                    Box::new(Expression::IntLit(3)),
                )
            }),
        ];

        let choice = rng.gen_range(0..patterns.len());
        patterns[choice](var)
    }

    fn generate_junk_statement(&self, rng: &mut impl Rng) -> Statement {
        let junk_ops = vec![
            Statement::ExprStmt(Expression::FuncCall(
                "rand".to_string(),
                vec![],
            )),
            Statement::Raw(format!("volatile int __dead_{} = {};",
                rng.gen_range(1000..9999),
                rng.gen_range(0..1000)
            )),
        ];
        junk_ops[rng.gen_range(0..junk_ops.len())].clone()
    }
}

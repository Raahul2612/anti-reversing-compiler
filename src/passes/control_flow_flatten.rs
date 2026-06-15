/// Control Flow Flattening Pass
///
/// Converts sequential control flow into a state-machine dispatcher
/// using a while(1) { switch(state) { ... } } pattern.
/// This makes static analysis and decompilation significantly harder.

use crate::ast::*;
use crate::passes::ObfuscationPass;
use rand::seq::SliceRandom;
use rand::Rng;

pub struct ControlFlowFlattenPass;

impl ObfuscationPass for ControlFlowFlattenPass {
    fn name(&self) -> &str {
        "Control Flow Flattening"
    }

    fn apply(&self, program: &mut Program) {
        for item in &mut program.globals {
            if let TopLevel::FunctionDef(func) = item {
                if func.body.len() >= 2 {
                    func.body = self.flatten_body(&func.body);
                }
            }
        }
    }
}

impl ControlFlowFlattenPass {
    /// Check if a VarDecl is an array type or has an array initializer.
    /// These need special handling: they must be hoisted WITH their initializer.
    fn is_array_decl(decl: &VarDecl) -> bool {
        let type_str = decl.ty.to_c_string();
        if type_str.contains('[') {
            return true;
        }
        if let Some(Expression::ArrayInit(_)) = &decl.init {
            return true;
        }
        false
    }

    fn flatten_body(&self, stmts: &[Statement]) -> Vec<Statement> {
        let mut rng = rand::thread_rng();

        // First pass: extract VarDecl statements and hoist them.
        // - Array VarDecls: hoisted WITH their initializer (C needs init for size)
        // - Other VarDecls: hoisted WITHOUT init; init becomes assignment in case block
        let mut hoisted_decls: Vec<Statement> = Vec::new();
        let mut processed_stmts: Vec<Statement> = Vec::new();

        for stmt in stmts {
            match stmt {
                Statement::VarDecl(decl) => {
                    if Self::is_array_decl(decl) {
                        // Hoist array declarations fully (with init) — don't add assignment
                        hoisted_decls.push(stmt.clone());
                    } else {
                        // Hoist scalar declaration (without init) to the top
                        hoisted_decls.push(Statement::VarDecl(VarDecl {
                            ty: decl.ty.clone(),
                            name: decl.name.clone(),
                            init: None,
                        }));
                        // If there was an initializer, convert to an assignment
                        if let Some(init) = &decl.init {
                            processed_stmts.push(Statement::Assign(AssignStmt {
                                target: Expression::Ident(decl.name.clone()),
                                value: init.clone(),
                            }));
                        }
                    }
                }
                _ => {
                    processed_stmts.push(stmt.clone());
                }
            }
        }

        // Split processed statements into basic blocks
        let mut blocks: Vec<Vec<Statement>> = Vec::new();
        let mut current_block: Vec<Statement> = Vec::new();

        for stmt in &processed_stmts {
            match stmt {
                Statement::If(_) | Statement::While(_) | Statement::For(_) => {
                    // End current block and start a new one for branching
                    if !current_block.is_empty() {
                        blocks.push(current_block.clone());
                        current_block.clear();
                    }
                    blocks.push(vec![stmt.clone()]);
                }
                _ => {
                    current_block.push(stmt.clone());
                    // Create small blocks for more obfuscation
                    if current_block.len() >= 2 {
                        blocks.push(current_block.clone());
                        current_block.clear();
                    }
                }
            }
        }
        if !current_block.is_empty() {
            blocks.push(current_block);
        }

        if blocks.len() < 2 {
            // Not enough blocks; return with hoisted decls + original stmts
            let mut result = hoisted_decls;
            result.extend(processed_stmts);
            return result;
        }

        // Generate unique random state numbers
        let num_states = blocks.len() + 1; // +1 for exit state
        let mut state_ids: Vec<i64> = Vec::new();
        let mut used: std::collections::HashSet<i64> = std::collections::HashSet::new();
        while state_ids.len() < num_states {
            let id = rng.gen_range(100..10000);
            if used.insert(id) {
                state_ids.push(id);
            }
        }

        let exit_state = *state_ids.last().unwrap();

        // Build the flattened body
        // int __cff_state = initial_state;
        let state_var = Statement::VarDecl(VarDecl {
            ty: CType::Int,
            name: "__cff_state".to_string(),
            init: Some(Expression::IntLit(state_ids[0])),
        });

        // Build switch cases
        let mut cases: Vec<SwitchCase> = Vec::new();
        for (i, block) in blocks.iter().enumerate() {
            let next_state = if i + 1 < blocks.len() {
                state_ids[i + 1]
            } else {
                exit_state
            };

            let mut case_body = block.clone();
            // Set next state
            case_body.push(Statement::Assign(AssignStmt {
                target: Expression::Ident("__cff_state".to_string()),
                value: Expression::IntLit(next_state),
            }));
            case_body.push(Statement::Break);

            cases.push(SwitchCase {
                value: Expression::IntLit(state_ids[i]),
                body: case_body,
            });
        }

        // Shuffle the cases to further obfuscate
        cases.shuffle(&mut rng);

        // Exit state: break out of the while
        cases.push(SwitchCase {
            value: Expression::IntLit(exit_state),
            body: vec![
                Statement::Raw("goto __cff_exit;".to_string()),
            ],
        });

        // Build the dispatcher: while(1) { switch(__cff_state) { ... } }
        let switch_stmt = Statement::Switch(SwitchStmt {
            expr: Expression::Ident("__cff_state".to_string()),
            cases,
            default: None,
        });

        let while_loop = Statement::While(WhileStmt {
            condition: Expression::IntLit(1),
            body: vec![switch_stmt],
        });

        // Result: hoisted decls, then __cff_state, then the dispatcher
        let mut result = hoisted_decls;
        result.push(state_var);
        result.push(while_loop);
        result.push(Statement::Raw("__cff_exit: ;".to_string()));
        result
    }
}

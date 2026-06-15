/// Pipeline: orchestrates the sequence of obfuscation passes applied to the AST.

use crate::ast::Program;
use crate::passes::ObfuscationPass;

pub struct Pipeline {
    passes: Vec<Box<dyn ObfuscationPass>>,
}

impl Pipeline {
    pub fn new(passes: Vec<Box<dyn ObfuscationPass>>) -> Self {
        Self { passes }
    }

    /// Run all registered passes on the program, in order.
    pub fn run(&self, program: &mut Program) {
        for pass in &self.passes {
            println!("  [PASS] Applying: {}", pass.name());
            pass.apply(program);
        }
    }

    /// Return the names of all registered passes.
    pub fn pass_names(&self) -> Vec<&str> {
        self.passes.iter().map(|p| p.name()).collect()
    }
}

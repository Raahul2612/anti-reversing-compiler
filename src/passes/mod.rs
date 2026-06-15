/// Obfuscation passes module.
/// Each pass implements the ObfuscationPass trait and transforms the AST.

pub mod string_encrypt;
pub mod control_flow_flatten;
pub mod opaque_predicates;
pub mod anti_debug;
pub mod junk_code;

use crate::ast::Program;

/// Trait that all obfuscation passes must implement.
pub trait ObfuscationPass {
    /// Human-readable name of this pass.
    fn name(&self) -> &str;
    /// Apply the transformation to the program AST.
    fn apply(&self, program: &mut Program);
}

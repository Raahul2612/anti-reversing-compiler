/// Builder pattern for constructing an obfuscation pipeline.
/// Provides a fluent API to select which passes to include.

use crate::passes::ObfuscationPass;
use crate::passes::string_encrypt::StringEncryptPass;
use crate::passes::control_flow_flatten::ControlFlowFlattenPass;
use crate::passes::opaque_predicates::OpaquePredicatePass;
use crate::passes::anti_debug::AntiDebugPass;
use crate::passes::junk_code::JunkCodePass;
use crate::pipeline::Pipeline;

pub struct PipelineBuilder {
    passes: Vec<Box<dyn ObfuscationPass>>,
}

impl PipelineBuilder {
    pub fn new() -> Self {
        Self { passes: Vec::new() }
    }

    /// Add the string encryption pass.
    pub fn with_string_encryption(mut self) -> Self {
        self.passes.push(Box::new(StringEncryptPass));
        self
    }

    /// Add the control flow flattening pass.
    pub fn with_control_flow_flattening(mut self) -> Self {
        self.passes.push(Box::new(ControlFlowFlattenPass));
        self
    }

    /// Add the opaque predicate injection pass.
    pub fn with_opaque_predicates(mut self) -> Self {
        self.passes.push(Box::new(OpaquePredicatePass));
        self
    }

    /// Add the anti-debugging pass.
    pub fn with_anti_debug(mut self) -> Self {
        self.passes.push(Box::new(AntiDebugPass));
        self
    }

    /// Add the junk code injection pass.
    pub fn with_junk_code(mut self) -> Self {
        self.passes.push(Box::new(JunkCodePass));
        self
    }

    /// Add all available obfuscation passes.
    pub fn with_all_passes(self) -> Self {
        self.with_string_encryption()
            .with_control_flow_flattening()
            .with_opaque_predicates()
            .with_anti_debug()
            .with_junk_code()
    }

    /// Build the pipeline.
    pub fn build(self) -> Pipeline {
        Pipeline::new(self.passes)
    }
}

impl Default for PipelineBuilder {
    fn default() -> Self {
        Self::new()
    }
}

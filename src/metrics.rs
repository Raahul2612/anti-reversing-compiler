/// Obfuscation Metrics Analyzer
///
/// Computes software complexity metrics before and after obfuscation:
/// - Cyclomatic Complexity
/// - CFG node count (number of statements)
/// - String entropy (Shannon entropy of all string literals)
/// - Number of basic blocks
/// - Total functions
/// - Total lines of code (estimated)

use crate::ast::*;
use std::fmt;

#[derive(Debug, Clone)]
pub struct MetricsReport {
    pub cyclomatic_complexity: usize,
    pub cfg_node_count: usize,
    pub string_entropy: f64,
    pub basic_block_count: usize,
    pub function_count: usize,
    pub total_statements: usize,
    pub string_literal_count: usize,
}

impl MetricsReport {
    pub fn compute(program: &Program) -> Self {
        let mut report = MetricsReport {
            cyclomatic_complexity: 1, // starts at 1
            cfg_node_count: 0,
            string_entropy: 0.0,
            basic_block_count: 0,
            function_count: 0,
            total_statements: 0,
            string_literal_count: 0,
        };

        let mut all_strings = String::new();

        for item in &program.globals {
            match item {
                TopLevel::FunctionDef(func) => {
                    report.function_count += 1;
                    report.basic_block_count += 1; // Entry block
                    for stmt in &func.body {
                        report.analyze_statement(stmt, &mut all_strings);
                    }
                }
                TopLevel::GlobalVar(var) => {
                    report.cfg_node_count += 1;
                    report.total_statements += 1;
                    if let Some(init) = &var.init {
                        report.collect_strings(init, &mut all_strings);
                    }
                }
                TopLevel::RawDecl(_) => {
                    report.cfg_node_count += 1;
                    report.total_statements += 1;
                }
            }
        }

        // Compute Shannon entropy of all string content
        report.string_entropy = Self::shannon_entropy(&all_strings);

        report
    }

    fn analyze_statement(&mut self, stmt: &Statement, strings: &mut String) {
        self.total_statements += 1;
        self.cfg_node_count += 1;

        match stmt {
            Statement::If(if_stmt) => {
                self.cyclomatic_complexity += 1;
                self.basic_block_count += 2; // then + else branches
                self.collect_strings(&if_stmt.condition, strings);
                for s in &if_stmt.then_body {
                    self.analyze_statement(s, strings);
                }
                if let Some(else_body) = &if_stmt.else_body {
                    for s in else_body {
                        self.analyze_statement(s, strings);
                    }
                }
            }
            Statement::While(w) => {
                self.cyclomatic_complexity += 1;
                self.basic_block_count += 1;
                self.collect_strings(&w.condition, strings);
                for s in &w.body {
                    self.analyze_statement(s, strings);
                }
            }
            Statement::For(f) => {
                self.cyclomatic_complexity += 1;
                self.basic_block_count += 1;
                if let Some(init) = &f.init {
                    self.analyze_statement(init, strings);
                }
                if let Some(cond) = &f.condition {
                    self.collect_strings(cond, strings);
                }
                if let Some(update) = &f.update {
                    self.collect_strings(update, strings);
                }
                for s in &f.body {
                    self.analyze_statement(s, strings);
                }
            }
            Statement::Switch(sw) => {
                self.cyclomatic_complexity += sw.cases.len();
                self.basic_block_count += sw.cases.len();
                self.collect_strings(&sw.expr, strings);
                for case in &sw.cases {
                    for s in &case.body {
                        self.analyze_statement(s, strings);
                    }
                }
                if let Some(default) = &sw.default {
                    self.basic_block_count += 1;
                    for s in default {
                        self.analyze_statement(s, strings);
                    }
                }
            }
            Statement::Block(stmts) => {
                for s in stmts {
                    self.analyze_statement(s, strings);
                }
            }
            Statement::VarDecl(var) => {
                if let Some(init) = &var.init {
                    self.collect_strings(init, strings);
                }
            }
            Statement::Assign(assign) => {
                self.collect_strings(&assign.value, strings);
            }
            Statement::ExprStmt(expr) => {
                self.collect_strings(expr, strings);
            }
            Statement::Return(Some(expr)) => {
                self.collect_strings(expr, strings);
            }
            _ => {}
        }
    }

    fn collect_strings(&mut self, expr: &Expression, strings: &mut String) {
        match expr {
            Expression::StringLit(s) => {
                self.string_literal_count += 1;
                strings.push_str(s);
            }
            Expression::BinaryOp(left, _, right) => {
                self.collect_strings(left, strings);
                self.collect_strings(right, strings);
            }
            Expression::UnaryOp(_, inner) => {
                self.collect_strings(inner, strings);
            }
            Expression::FuncCall(_, args) => {
                for arg in args {
                    self.collect_strings(arg, strings);
                }
            }
            Expression::ArrayAccess(arr, idx) => {
                self.collect_strings(arr, strings);
                self.collect_strings(idx, strings);
            }
            Expression::Cast(_, inner) | Expression::Deref(inner) | Expression::AddrOf(inner) => {
                self.collect_strings(inner, strings);
            }
            Expression::ArrayInit(elems) => {
                for e in elems {
                    self.collect_strings(e, strings);
                }
            }
            _ => {}
        }
    }

    fn shannon_entropy(data: &str) -> f64 {
        if data.is_empty() {
            return 0.0;
        }
        let mut freq = [0u64; 256];
        let len = data.len() as f64;
        for byte in data.bytes() {
            freq[byte as usize] += 1;
        }
        let mut entropy = 0.0;
        for &count in &freq {
            if count > 0 {
                let p = count as f64 / len;
                entropy -= p * p.log2();
            }
        }
        entropy
    }
}

impl fmt::Display for MetricsReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  Cyclomatic Complexity : {}", self.cyclomatic_complexity)?;
        writeln!(f, "  CFG Node Count        : {}", self.cfg_node_count)?;
        writeln!(f, "  String Entropy        : {:.4} bits/char", self.string_entropy)?;
        writeln!(f, "  Basic Block Count     : {}", self.basic_block_count)?;
        writeln!(f, "  Function Count        : {}", self.function_count)?;
        writeln!(f, "  Total Statements      : {}", self.total_statements)?;
        writeln!(f, "  String Literal Count  : {}", self.string_literal_count)?;
        Ok(())
    }
}

pub fn print_comparison(original: &MetricsReport, obfuscated: &MetricsReport) {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║              OBFUSCATION METRICS REPORT                    ║");
    println!("╠══════════════════════════════════════════════════════════════╣");
    println!("║                                                            ║");
    println!("║  ── Original Program Metrics ──                            ║");
    print_metric_row("Cyclomatic Complexity", original.cyclomatic_complexity, obfuscated.cyclomatic_complexity);
    print_metric_row("CFG Node Count", original.cfg_node_count, obfuscated.cfg_node_count);
    print_metric_row("Basic Block Count", original.basic_block_count, obfuscated.basic_block_count);
    print_metric_row("Function Count", original.function_count, obfuscated.function_count);
    print_metric_row("Total Statements", original.total_statements, obfuscated.total_statements);
    print_metric_row("String Literals", original.string_literal_count, obfuscated.string_literal_count);
    println!("║                                                            ║");
    println!("║  String Entropy (original)  : {:.4} bits/char              ", original.string_entropy);
    println!("║  String Entropy (obfuscated): {:.4} bits/char              ", obfuscated.string_entropy);
    println!("║                                                            ║");

    let cc_increase = if original.cyclomatic_complexity > 0 {
        ((obfuscated.cyclomatic_complexity as f64 - original.cyclomatic_complexity as f64)
            / original.cyclomatic_complexity as f64)
            * 100.0
    } else {
        0.0
    };
    let stmt_increase = if original.total_statements > 0 {
        ((obfuscated.total_statements as f64 - original.total_statements as f64)
            / original.total_statements as f64)
            * 100.0
    } else {
        0.0
    };

    println!("║  ── Complexity Increase ──                                 ║");
    println!("║  Cyclomatic Complexity : +{:.1}%                           ", cc_increase);
    println!("║  Statement Count       : +{:.1}%                           ", stmt_increase);
    println!("║                                                            ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
}

fn print_metric_row(name: &str, original: usize, obfuscated: usize) {
    println!("║  {:25} {:>5} → {:>5}                     ", name, original, obfuscated);
}

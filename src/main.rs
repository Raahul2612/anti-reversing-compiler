/// Anti-Reversing Compiler: CLI Entry Point
///
/// A modular pipeline for C source-to-source obfuscation and security analysis.
///
/// Usage:
///   anti_rev_compiler input.c
///   anti_rev_compiler input.c -o output.c
///   anti_rev_compiler --ctf challenge.c

mod ast;
mod parser;
mod codegen;
mod passes;
mod pipeline;
mod builder;
mod metrics;

use clap::Parser as ClapParser;
use std::fs;
use std::path::PathBuf;

use crate::builder::PipelineBuilder;
use crate::codegen::CodeGenerator;
use crate::metrics::MetricsReport;
use crate::parser::parse_c;

#[derive(ClapParser, Debug)]
#[command(
    name = "anti_rev_compiler",
    about = "Anti-Reversing Compiler: Obfuscate C programs to resist reverse engineering",
    version = "0.1.0",
    author = "Anti-Rev Team"
)]
struct Cli {
    /// Input C source file
    input: String,

    /// Output file path (default: <input>_obfuscated.c)
    #[arg(short, long)]
    output: Option<String>,

    /// CTF challenge generator mode — embeds a hidden flag and maximizes obfuscation
    #[arg(long)]
    ctf: bool,

    /// Disable string encryption pass
    #[arg(long)]
    no_string_encrypt: bool,

    /// Disable control flow flattening pass
    #[arg(long)]
    no_flatten: bool,

    /// Disable opaque predicate injection
    #[arg(long)]
    no_opaque: bool,

    /// Disable anti-debugging checks
    #[arg(long)]
    no_anti_debug: bool,

    /// Disable junk code injection
    #[arg(long)]
    no_junk: bool,
}

fn main() {
    let cli = Cli::parse();

    // Read input file
    let input_path = &cli.input;
    let source = match fs::read_to_string(input_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: Could not read '{}': {}", input_path, e);
            std::process::exit(1);
        }
    };

    // Determine output path
    let output_path = cli.output.unwrap_or_else(|| {
        let path = PathBuf::from(input_path);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let parent = path.parent().unwrap_or_else(|| std::path::Path::new("."));
        parent
            .join(format!("{}_obfuscated.c", stem))
            .to_string_lossy()
            .to_string()
    });

    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║        ANTI-REVERSING COMPILER v0.1.0                      ║");
    println!("║        Source-to-Source C Obfuscation Pipeline              ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
    println!("  Input  : {}", input_path);
    println!("  Output : {}", output_path);
    if cli.ctf {
        println!("  Mode   : CTF Challenge Generator");
    }
    println!();

    // Parse the input C program
    println!("[1/4] Parsing input C program...");
    let mut program = parse_c(&source);

    // CTF mode: embed a hidden flag
    if cli.ctf {
        println!("  [CTF] Embedding hidden flag...");
        embed_ctf_flag(&mut program);
    }

    // Compute original metrics
    println!("[2/4] Computing original metrics...");
    let original_metrics = MetricsReport::compute(&program);

    // Build and run the obfuscation pipeline
    println!("[3/4] Running obfuscation pipeline...");
    let pipeline = if cli.ctf {
        // CTF mode: use all passes
        PipelineBuilder::new()
            .with_all_passes()
            .build()
    } else {
        let mut builder = PipelineBuilder::new();
        if !cli.no_string_encrypt {
            builder = builder.with_string_encryption();
        }
        if !cli.no_flatten {
            builder = builder.with_control_flow_flattening();
        }
        if !cli.no_opaque {
            builder = builder.with_opaque_predicates();
        }
        if !cli.no_anti_debug {
            builder = builder.with_anti_debug();
        }
        if !cli.no_junk {
            builder = builder.with_junk_code();
        }
        builder.build()
    };

    println!("  Active passes: {:?}", pipeline.pass_names());
    pipeline.run(&mut program);

    // Compute obfuscated metrics
    let obfuscated_metrics = MetricsReport::compute(&program);

    // Generate output code
    println!("[4/4] Generating obfuscated C code...");
    let mut codegen = CodeGenerator::new();
    let output_code = codegen.generate(&program);

    // Write output
    match fs::write(&output_path, &output_code) {
        Ok(()) => println!("\n  ✓ Obfuscated code written to: {}", output_path),
        Err(e) => {
            eprintln!("Error: Could not write '{}': {}", output_path, e);
            std::process::exit(1);
        }
    }

    // Print metrics comparison
    println!();
    metrics::print_comparison(&original_metrics, &obfuscated_metrics);

    if cli.ctf {
        println!();
        println!("╔══════════════════════════════════════════════════════════════╗");
        println!("║  CTF Challenge generated successfully!                      ║");
        println!("║  The flag is embedded and obfuscated within the output.     ║");
        println!("║  Challenge difficulty: HARD                                 ║");
        println!("╚══════════════════════════════════════════════════════════════╝");
    }
}

/// Embed a hidden CTF flag into the program for CTF challenge mode.
fn embed_ctf_flag(program: &mut crate::ast::Program) {
    use crate::ast::*;

    // The hidden flag
    let flag = "FLAG{4nt1_r3v3rs1ng_m4st3r_2024}";

    // Create an obfuscated flag-checking function
    let flag_bytes: Vec<Expression> = flag
        .bytes()
        .map(|b| Expression::IntLit(b as i64 ^ 0x42)) // XOR with 0x42
        .collect();

    let flag_func = FunctionDef {
        return_type: CType::Int,
        name: "__verify_license".to_string(),
        params: vec![Param {
            ty: CType::CharPtr,
            name: "key".to_string(),
        }],
        body: vec![
            // unsigned char flag_data[] = { ... };
            Statement::VarDecl(VarDecl {
                ty: CType::Custom("unsigned char[]".to_string()),
                name: "__license_data".to_string(),
                init: Some(Expression::ArrayInit(flag_bytes)),
            }),
            // int len = sizeof(__license_data);
            Statement::VarDecl(VarDecl {
                ty: CType::Int,
                name: "__ld_len".to_string(),
                init: Some(Expression::IntLit(flag.len() as i64)),
            }),
            // int i;
            Statement::VarDecl(VarDecl {
                ty: CType::Int,
                name: "__ld_i".to_string(),
                init: None,
            }),
            // for (i = 0; i < len; i++) { if ((flag_data[i] ^ 0x42) != key[i]) return 0; }
            Statement::For(ForStmt {
                init: Some(Box::new(Statement::Assign(AssignStmt {
                    target: Expression::Ident("__ld_i".to_string()),
                    value: Expression::IntLit(0),
                }))),
                condition: Some(Expression::BinaryOp(
                    Box::new(Expression::Ident("__ld_i".to_string())),
                    BinOp::Lt,
                    Box::new(Expression::Ident("__ld_len".to_string())),
                )),
                update: Some(Expression::Raw("__ld_i++".to_string())),
                body: vec![Statement::If(IfStmt {
                    condition: Expression::BinaryOp(
                        Box::new(Expression::BinaryOp(
                            Box::new(Expression::ArrayAccess(
                                Box::new(Expression::Ident("__license_data".to_string())),
                                Box::new(Expression::Ident("__ld_i".to_string())),
                            )),
                            BinOp::BitXor,
                            Box::new(Expression::IntLit(0x42)),
                        )),
                        BinOp::Neq,
                        Box::new(Expression::ArrayAccess(
                            Box::new(Expression::Ident("key".to_string())),
                            Box::new(Expression::Ident("__ld_i".to_string())),
                        )),
                    ),
                    then_body: vec![Statement::Return(Some(Expression::IntLit(0)))],
                    else_body: None,
                })],
            }),
            Statement::Return(Some(Expression::IntLit(1))),
        ],
    };

    // Insert the flag function before main
    let main_idx = program
        .globals
        .iter()
        .position(|g| matches!(g, TopLevel::FunctionDef(f) if f.name == "main"));

    let insert_pos = main_idx.unwrap_or(program.globals.len());
    program
        .globals
        .insert(insert_pos, TopLevel::FunctionDef(flag_func));
}

# Anti-Reversing Compiler

**A Modular Pipeline for Software Obfuscation and Security Analysis**

A Rust-based source-to-source compiler that takes a C program as input and produces an obfuscated C program designed to resist reverse engineering, static analysis, and debugging.

## Architecture

```
Input C Code
     ↓
  Parser         (Tokenizer + Recursive Descent)
     ↓
  AST             (Simplified C Abstract Syntax Tree)
     ↓
  Obfuscation Pipeline
  ├── String Encryption
  ├── Control Flow Flattening
  ├── Opaque Predicate Injection
  ├── Anti-Debugging Checks
  └── Junk Code Injection
     ↓
  Code Generator  (AST → Valid C Source)
     ↓
  Obfuscated C Output + Metrics Report
```

## Project Structure

```
anti-reversing-compiler/
├── src/
│   ├── main.rs               # CLI entry point
│   ├── ast.rs                 # AST type definitions
│   ├── parser.rs              # Tokenizer + recursive descent parser
│   ├── codegen.rs             # C code generator
│   ├── pipeline.rs            # Pass orchestration
│   ├── builder.rs             # Builder pattern for pipeline
│   ├── metrics.rs             # Complexity metrics analyzer
│   └── passes/
│       ├── mod.rs             # ObfuscationPass trait
│       ├── string_encrypt.rs  # XOR string encryption
│       ├── control_flow_flatten.rs  # State-machine dispatcher
│       ├── opaque_predicates.rs     # Math identity injections
│       ├── anti_debug.rs      # ptrace/timing/procfs checks
│       └── junk_code.rs       # Dead functions & fake branches
├── examples/
│   ├── simple.c               # Example input program
│   └── ctf_input.c            # CTF challenge input
├── Cargo.toml
└── README.md
```

## Quick Start

### Build

```bash
cd anti-reversing-compiler
cargo build --release
```

### Run

```bash
# Basic obfuscation
cargo run -- examples/simple.c -o output.c

# CTF challenge mode (embeds hidden flag + max obfuscation)
cargo run -- --ctf examples/ctf_input.c -o challenge.c

# Selective passes
cargo run -- examples/simple.c --no-anti-debug --no-junk -o output.c
```

### Compile the obfuscated output

```bash
gcc output.c -o output
./output
```

## Obfuscation Passes

### 1. String Encryption
Detects all string literals, encrypts them using XOR with a random key per string, and replaces them with runtime calls to a decryption function. This prevents strings from appearing in the binary's `.rodata` section.

**Before:**
```c
printf("Hello, World!\n");
```

**After:**
```c
static const unsigned char __enc_str_0[] = {0x2b, 0x28, ...};
printf(__anti_rev_decrypt(__enc_str_0, 14, 0x67));
```

### 2. Control Flow Flattening
Converts structured control flow (if/else, loops) into a state-machine with a `while(1) { switch(state) { ... } }` dispatcher. State IDs are randomized and cases are shuffled.

**Before:**
```c
x = 1;
y = x + 2;
if (y > 3) { ... }
```

**After:**
```c
int __cff_state = 547;
while (1) {
    switch (__cff_state) {
        case 832: if (y > 3) { ... } __cff_state = 219; break;
        case 547: x = 1; __cff_state = 832; break;
        case 219: goto __cff_exit;
        ...
    }
}
__cff_exit: ;
```

### 3. Opaque Predicate Injection
Inserts always-true mathematical conditions that wrap existing code in fake branches. Uses identities like:
- `(x*x + x) % 2 == 0` — always true (product of consecutive integers)
- `(x*x) % 4 != 3` — squares mod 4 are never 3
- `(x | 1) != 0` — always true

### 4. Anti-Debugging
Inserts runtime detection for:
- **ptrace self-attach**: `ptrace(PTRACE_TRACEME)` fails if already being traced
- **TracerPid check**: Reads `/proc/self/status` for non-zero TracerPid
- **Timing anomaly**: Measures loop execution time to detect single-stepping

Detection causes an intentional crash via division by zero.

### 5. Junk Code Injection
Adds:
- **Random functions** with realistic names (`__check_integrity_0`, `__compute_hash_1`) containing loops and conditionals
- **Dead variables** marked `volatile` to prevent optimization
- **Unreachable branches** (`if (0 == 1) { ... }`)

## Metrics Report

The compiler outputs a side-by-side metrics comparison:

```
╔══════════════════════════════════════════════════════════════╗
║              OBFUSCATION METRICS REPORT                    ║
╠══════════════════════════════════════════════════════════════╣
║  Cyclomatic Complexity       4 →    27
║  CFG Node Count             18 →   142
║  Basic Block Count           5 →    38
║  Function Count              3 →     8
║  Total Statements           20 →   165
║  String Literals             8 →     0
║
║  String Entropy (original)  : 4.2310 bits/char
║  String Entropy (obfuscated): 0.0000 bits/char
║
║  Cyclomatic Complexity : +575.0%
║  Statement Count       : +725.0%
╚══════════════════════════════════════════════════════════════╝
```

## CTF Challenge Mode

```bash
cargo run -- --ctf examples/ctf_input.c -o challenge.c
```

This mode:
1. Embeds a hidden flag (`FLAG{4nt1_r3v3rs1ng_m4st3r_2024}`) encrypted with XOR
2. Applies **all** obfuscation passes at maximum intensity
3. Generates a `__verify_license` function that checks a key against the encrypted flag
4. Produces a difficult reverse engineering challenge

## CLI Options

| Option | Description |
|--------|-------------|
| `input.c` | Input C source file (required) |
| `-o, --output` | Output file path (default: `<input>_obfuscated.c`) |
| `--ctf` | CTF challenge generator mode |
| `--no-string-encrypt` | Disable string encryption |
| `--no-flatten` | Disable control flow flattening |
| `--no-opaque` | Disable opaque predicates |
| `--no-anti-debug` | Disable anti-debugging checks |
| `--no-junk` | Disable junk code injection |

## Dependencies

- **Rust** 1.70+ (edition 2021)
- **clap** 4.x — CLI argument parsing
- **rand** 0.8.x — Randomization for obfuscation passes

## License

MIT
 

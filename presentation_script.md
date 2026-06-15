# Presentation Script — Anti-Reversing Source-to-Source Compiler

**Course:** 20CYS315 — Automata Theory and Compiler Design  
**Team Size:** 5 Members  
**Estimated Duration:** ~10 minutes

---

## Member 1 — Introduction & Problem Statement

> Good morning everyone. We are presenting our project: **Design and Implementation of an Anti-Reversing Source-to-Source Compiler**.
>
> Let me start with the **problem** we're solving.
>
> When software is compiled and distributed, attackers can reverse engineer the binary to extract sensitive information — API keys, passwords, proprietary algorithms, and business logic. Traditional compilers focus on optimization and produce clean, predictable output that's easy to disassemble and analyze.
>
> Our project addresses this by building a **source-to-source compiler** in Rust. It takes a normal C program as input, applies multiple layers of obfuscation, and outputs a hardened C program that is functionally identical to the original — but extremely difficult to reverse engineer, statically analyze, or debug.
>
> The key principle is: **same behavior, different code** — the obfuscated program runs exactly like the original, but its internal structure is heavily disguised.
>
> Now let me hand over to *[Member 2]* to explain our architecture.

---

## Member 2 — Architecture & Pipeline

> Thank you. Let me walk you through the **architecture** of our compiler.
>
> Our system follows a classic compiler pipeline with an added obfuscation stage:
>
> **Step 1 — Tokenizer (Lexical Analysis):**
> The input C source code is first processed by a hand-written tokenizer. It scans the character stream and produces tokens — keywords like `int`, `if`, `return`, identifiers, operators, string literals, and punctuation.
>
> **Step 2 — Recursive Descent Parser (Syntax Analysis):**
> The token stream is then fed into a recursive descent parser. This parser validates the grammar and builds an **Abstract Syntax Tree**, or AST. Our AST supports functions, variable declarations, control flow statements like if-else, while, for, and switch, as well as complex expressions with proper operator precedence.
>
> **Step 3 — Obfuscation Pipeline:**
> This is the core of our project. The AST is passed through a **modular pipeline** of five independent obfuscation passes. Each pass implements an `ObfuscationPass` trait and transforms the AST in-place. The passes can be selectively enabled or disabled via command-line flags.
>
> **Step 4 — Code Generator:**
> After all passes are applied, the code generator walks the transformed AST and emits valid, compilable C source code.
>
> **Step 5 — Metrics Report:**
> Finally, we compute and display a side-by-side metrics comparison showing how much the obfuscation increased code complexity.
>
> The entire system is written in **Rust** for memory safety and performance. Now *[Member 3]* will explain the five obfuscation passes in detail.

---

## Member 3 — Obfuscation Passes (Part 1: String Encryption & Control Flow Flattening)

> Thank you. Let me explain the first two obfuscation passes.
>
> **Pass 1 — String Encryption:**
> This pass scans the entire AST for string literals — things like `"Hello World"`, `"Access denied"`, or API keys. Each string is encrypted using XOR with a randomly generated key. The original string is replaced with a byte array and a call to a runtime decryption function. This means if someone examines the compiled binary, they won't find any readable strings in the `.rodata` section — all strings are encrypted and only decrypted at runtime.
>
> For example, `printf("Hello, World!")` becomes something like:
> ```c
> static const unsigned char __enc_str_0[] = {0x2b, 0x28, ...};
> printf(__anti_rev_decrypt(__enc_str_0, 14, 0x67));
> ```
>
> **Pass 2 — Control Flow Flattening:**
> This is one of the most powerful techniques. It takes structured control flow — sequential statements, if-else blocks, loops — and converts them into a **state machine**. The flattened code uses a `while(1) { switch(state) { ... } }` dispatcher where each basic block becomes a separate case with a randomized state ID, and the cases are shuffled randomly.
>
> This completely destroys the natural flow of the program in the disassembled output. A reverse engineer sees a giant switch statement with seemingly random jumps instead of clean, sequential logic.
>
> Now *[Member 4]* will cover the remaining three passes.

---

## Member 4 — Obfuscation Passes (Part 2: Opaque Predicates, Anti-Debug, Junk Code)

> Thank you. Let me continue with the remaining three passes.
>
> **Pass 3 — Opaque Predicate Injection:**
> This pass wraps existing code in fake conditional branches that always evaluate to true. We use mathematical identities that are hard for analysis tools to resolve — for example:
> - `(x*x + x) % 2 == 0` — the product of two consecutive integers is always even
> - `(x*x) % 4 != 3` — squares modulo 4 are never 3
> - `(x | 1) != 0` — always true
>
> These conditions confuse decompilers and static analysis tools because they appear to be real branches, but only one path is ever taken.
>
> **Pass 4 — Anti-Debugging Checks:**
> This pass injects runtime detection for three common debugging techniques:
> - **ptrace self-attach** — calls `ptrace(PTRACE_TRACEME)`, which fails if a debugger is already attached
> - **TracerPid check** — reads `/proc/self/status` to detect if a non-zero tracer PID is present
> - **Timing anomaly detection** — measures execution time of a simple loop; if it's abnormally slow (indicating single-stepping in a debugger), the program crashes
>
> If any debugger is detected, the program triggers an intentional crash via division by zero.
>
> **Pass 5 — Dead Code / Junk Code Injection:**
> This pass inflates the program with:
> - Randomly generated functions with realistic names like `__check_integrity_0` and `__compute_hash_1`, containing loops, conditionals, and XOR operations
> - Dead variables declared as `volatile` to prevent compiler optimization from removing them
> - Unreachable branches like `if (0 == 1) { ... }` scattered throughout
>
> This makes the reverse engineer waste time analyzing code that has no real purpose.
>
> Now *[Member 5]* will show the results and demo.

---

## Member 5 — Results, Demo & Conclusion

> Thank you. Let me present our **results** and demonstrate the compiler in action.
>
> We tested our compiler on a sample C program with 4 functions, 33 statements, and 13 string literals.
>
> **Normal obfuscation mode** (4 passes — String Encryption, Control Flow Flattening, Opaque Predicates, Junk Code):
>
> | Metric | Before | After | Increase |
> |---|---|---|---|
> | Cyclomatic Complexity | 7 | 38 | +442.9% |
> | CFG Node Count | 33 | 151 | +357.6% |
> | Basic Block Count | 14 | 57 | +307.1% |
> | Function Count | 4 | 7 | +75% |
> | Total Statements | 33 | 151 | +357.6% |
> | String Literals | 13 | 0 | -100% (all encrypted) |
> | String Entropy | 4.88 bits/char | 0.00 bits/char | Fully hidden |
>
> **CTF Challenge mode** (all 5 passes including Anti-Debugging):
>
> | Metric | Before | After | Increase |
> |---|---|---|---|
> | Cyclomatic Complexity | 9 | 48 | +433.3% |
> | CFG Node Count | 41 | 182 | +343.9% |
> | Basic Block Count | 18 | 72 | +300.0% |
> | Function Count | 5 | 8 | +60% |
> | Total Statements | 41 | 182 | +343.9% |
> | String Literals | 13 | 0 | -100% (all encrypted) |
>
> Most importantly, we verified that the **obfuscated output is functionally identical** to the original — both produce the exact same runtime output, line for line.
>
> Our compiler also features a **CTF Challenge Generator** mode (`--ctf` flag) that embeds a hidden encrypted flag inside the program, producing a ready-to-use reverse engineering challenge rated as **HARD** difficulty.
>
> The CLI supports selective pass control — you can enable or disable any combination of the five passes depending on the desired level of protection.
>
> *[Live Demo]:* Let me run the compiler now. We first compile with `cargo run -- examples/simple.c --no-anti-debug -o output.c` — you can see on screen all four passes being applied. Then we compile the output with GCC and run both the original and obfuscated versions side by side to prove they are identical. Finally, we run CTF mode with `cargo run -- --ctf examples/simple.c -o challenge.c` to show flag embedding.
>
> **In conclusion**, our project successfully demonstrates how compiler design principles — lexical analysis, parsing, AST transformations, and code generation — can be applied to the real-world problem of software protection. The modular, trait-based architecture makes it easy to add new obfuscation passes in the future.
>
> Thank you for your attention. We're happy to take questions.

---

## Quick Reference — Demo Commands

```bash
# Build the compiler
cargo build --release

# Run with all passes (disable anti-debug for safe demo)
cargo run -- examples/simple.c --no-anti-debug -o output.c

# Compile and run the obfuscated output
gcc output.c -o output -w
./output

# Compare with original
gcc examples/simple.c -o original
./original

# CTF challenge mode
cargo run -- --ctf examples/simple.c -o challenge.c
```

---

## Appendix — Actual Demo Output Transcript

> Use this as a reference during the presentation, or display on screen during the live demo.

### 1. Normal Obfuscation Run

```
$ cargo run -- examples/simple.c --no-anti-debug -o output.c
╔══════════════════════════════════════════════════════════════╗
║        ANTI-REVERSING COMPILER v0.1.0                      ║
║        Source-to-Source C Obfuscation Pipeline              ║
╚══════════════════════════════════════════════════════════════╝

  Input  : examples/simple.c
  Output : output.c

[1/4] Parsing input C program...
[2/4] Computing original metrics...
[3/4] Running obfuscation pipeline...
  Active passes: ["String Encryption", "Control Flow Flattening",
                  "Opaque Predicate Injection", "Dead Code / Junk Code Injection"]
  [PASS] Applying: String Encryption
  [PASS] Applying: Control Flow Flattening
  [PASS] Applying: Opaque Predicate Injection
  [PASS] Applying: Dead Code / Junk Code Injection
[4/4] Generating obfuscated C code...

  ✓ Obfuscated code written to: output.c

╔══════════════════════════════════════════════════════════════╗
║              OBFUSCATION METRICS REPORT                    ║
║  Cyclomatic Complexity         7 →    38   (+442.9%)       ║
║  CFG Node Count               33 →   151   (+357.6%)      ║
║  Basic Block Count            14 →    57                   ║
║  Function Count                4 →     7                   ║
║  Total Statements             33 →   151   (+357.6%)       ║
║  String Literals              13 →     0   (all encrypted) ║
║  String Entropy: 4.8831 → 0.0000 bits/char                 ║
╚══════════════════════════════════════════════════════════════╝
```

### 2. Functional Equivalence Proof

```
$ gcc output.c -o output -w && ./output
=== Secure Application v1.0 ===
Welcome, Admin!
Your access has been granted.
Invalid key length.
Access denied.
Processing step 0...
Processing step 1...
Processing step 2...
Processing step 3...
Processing step 4...
Program complete.

$ gcc examples/simple.c -o original && ./original
=== Secure Application v1.0 ===
Welcome, Admin!
Your access has been granted.
Invalid key length.
Access denied.
Processing step 0...
Processing step 1...
Processing step 2...
Processing step 3...
Processing step 4...
Program complete.
```

> **Key talking point:** Both outputs are byte-for-byte identical — the obfuscation is purely structural and preserves all program semantics.

### 3. CTF Challenge Mode

```
$ cargo run -- --ctf examples/simple.c -o challenge.c
╔══════════════════════════════════════════════════════════════╗
║        ANTI-REVERSING COMPILER v0.1.0                      ║
║        Source-to-Source C Obfuscation Pipeline              ║
╚══════════════════════════════════════════════════════════════╝

  Input  : examples/simple.c
  Output : challenge.c
  Mode   : CTF Challenge Generator

  Active passes: ["String Encryption", "Control Flow Flattening",
                  "Opaque Predicate Injection", "Anti-Debugging",
                  "Dead Code / Junk Code Injection"]

╔══════════════════════════════════════════════════════════════╗
║  Cyclomatic Complexity         9 →    48   (+433.3%)       ║
║  Total Statements             41 →   182   (+343.9%)       ║
╚══════════════════════════════════════════════════════════════╝

╔══════════════════════════════════════════════════════════════╗
║  CTF Challenge generated successfully!                      ║
║  The flag is embedded and obfuscated within the output.     ║
║  Challenge difficulty: HARD                                 ║
╚══════════════════════════════════════════════════════════════╝
```

> **Key talking point:** The CTF mode enables all 5 passes (including anti-debugging), embeds a hidden flag, and produces a HARD-rated challenge — demonstrating a real-world application of our compiler for cybersecurity education.

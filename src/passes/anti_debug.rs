/// Anti-Debugging Pass
///
/// Inserts runtime checks that detect debugger attachment:
/// - ptrace(PTRACE_TRACEME) self-attach detection
/// - /proc/self/status TracerPid check
/// - Timing-based anomaly detection using clock()

use crate::ast::*;
use crate::passes::ObfuscationPass;

pub struct AntiDebugPass;

impl ObfuscationPass for AntiDebugPass {
    fn name(&self) -> &str {
        "Anti-Debugging"
    }

    fn apply(&self, program: &mut Program) {
        // Add required includes
        let needed_includes = vec![
            "<sys/ptrace.h>",
            "<time.h>",
        ];
        for inc in needed_includes {
            if !program.includes.iter().any(|i| i.contains(inc.trim_matches(|c| c == '<' || c == '>'))) {
                program.includes.push(inc.to_string());
            }
        }

        // Add the anti-debug check function
        let anti_debug_func = TopLevel::RawDecl(
r#"static void __anti_debug_check(void) {
    /* ptrace-based detection */
    if (ptrace(PTRACE_TRACEME, 0, 0, 0) == -1) {
        /* Already being traced — debugger detected */
        volatile int __trap = 0;
        int __result = 1 / __trap; /* cause crash */
        (void)__result;
    }

    /* /proc/self/status TracerPid check */
    {
        FILE* f = fopen("/proc/self/status", "r");
        if (f) {
            char line[256];
            while (fgets(line, sizeof(line), f)) {
                if (strncmp(line, "TracerPid:", 10) == 0) {
                    int pid = 0;
                    sscanf(line + 10, "%d", &pid);
                    if (pid != 0) {
                        fclose(f);
                        volatile int __trap = 0;
                        int __result = 1 / __trap;
                        (void)__result;
                    }
                }
            }
            fclose(f);
        }
    }

    /* Timing-based detection */
    {
        clock_t __t1 = clock();
        volatile int __sum = 0;
        int __i;
        for (__i = 0; __i < 10000; __i++) {
            __sum += __i;
        }
        clock_t __t2 = clock();
        double __elapsed = (double)(__t2 - __t1) / CLOCKS_PER_SEC;
        /* Normally < 0.001s; in debugger with breakpoints >> 0.1s */
        if (__elapsed > 0.5) {
            volatile int __trap = 0;
            int __result = 1 / __trap;
            (void)__result;
        }
    }
}"#.to_string());

        // Insert the function before other globals
        let mut new_globals = vec![anti_debug_func];
        new_globals.extend(program.globals.drain(..));
        program.globals = new_globals;

        // Insert call to __anti_debug_check() at the beginning of main()
        for item in &mut program.globals {
            if let TopLevel::FunctionDef(func) = item {
                if func.name == "main" {
                    func.body.insert(
                        0,
                        Statement::ExprStmt(Expression::FuncCall(
                            "__anti_debug_check".to_string(),
                            vec![],
                        )),
                    );
                    break;
                }
            }
        }
    }
}

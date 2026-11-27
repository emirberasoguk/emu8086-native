use emu8086_core::assembler::assemble;
use emu8086_core::cpu::Cpu8086;
use emu8086_smart::context::{analyze_source, detect_runtime_panel, AutoPanel};
use emu8086_smart::i18n::Locale;
use emu8086_smart::lsp::{
    analyze_diagnostics, completions, goto_definition, hover_doc, tokenize_line,
};
use std::path::Path;

#[test]
fn corpus_lsp_tokenize_and_diagnostics_parity() {
    let dir = Path::new(
        "/home/emir/.var/app/com.usebottles.bottles/data/bottles/bottles/Emu8086/drive_c/emu8086/examples",
    );
    if !dir.exists() {
        eprintln!("Skipping corpus test: examples directory not found at {:?}", dir);
        return;
    }

    let mut asm_files = Vec::new();
    for entry in std::fs::read_dir(dir).expect("read examples dir") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("asm"))
        {
            asm_files.push(path);
        }
    }
    asm_files.sort();
    assert!(
        asm_files.len() >= 80,
        "Expected at least 80 .asm examples, found {}",
        asm_files.len()
    );

    let mut zero_error_count = 0usize;
    for path in &asm_files {
        let bytes = std::fs::read(path).expect("read asm file");
        let source = String::from_utf8_lossy(&bytes);

        // a) tokenize_line covers every line cleanly with valid UTF-8 byte offsets
        for line in source.lines() {
            let spans = tokenize_line(line);
            let mut prev_end = 0usize;
            for (start, end, _kind) in &spans {
                assert!(*start <= *end, "start > end in {:?}", path);
                assert!(*end <= line.len(), "end > line.len() in {:?}", path);
                assert!(
                    line.is_char_boundary(*start) && line.is_char_boundary(*end),
                    "non-UTF8 boundary in {:?}",
                    path
                );
                assert_eq!(*start, prev_end, "non-contiguous span in {:?}", path);
                prev_end = *end;
            }
            assert_eq!(prev_end, line.len(), "incomplete line coverage in {:?}", path);
        }

        // b) analyze_diagnostics matches emu8086_core::assembler::assemble 1:1
        let diags = analyze_diagnostics(&source);
        let asm_res = assemble(&source);
        assert_eq!(
            diags.len(),
            asm_res.errors.len(),
            "Diagnostic count mismatch in {:?}",
            path
        );
        for (d, e) in diags.iter().zip(asm_res.errors.iter()) {
            assert_eq!(d.line, e.line);
            assert_eq!(d.message, e.message);
        }
        if diags.iter().all(|d| !d.is_error) {
            zero_error_count += 1;
        }
    }

    assert!(
        zero_error_count >= 80,
        "Expected >= 80 valid examples with 0 errors, got {zero_error_count} / {}",
        asm_files.len()
    );
}

#[test]
fn fuzz_malformed_input_resilience() {
    let long_line = "MOV AX, BX ; ".repeat(800); // > 10k chars
    let inputs = [
        "",
        ";",
        "\"abc",
        "'abc",
        "ğüşiöç_🚀_日本語",
        long_line.as_str(),
        "XYZZY AX, BX\nFOOBAR 123\n",
        "M",
        "IN",
        "OUT 999999999999999999999, AL",
    ];

    for input in inputs {
        for line in input.lines() {
            let spans = tokenize_line(line);
            for (s, e, _) in spans {
                assert!(s <= e && e <= line.len());
                assert!(line.is_char_boundary(s) && line.is_char_boundary(e));
            }
        }
        let _ = analyze_diagnostics(input);
        let _ = completions(input, "M", Locale::En);
        let _ = completions(input, "", Locale::Tr);
        let _ = hover_doc(input, Locale::En);
        let _ = goto_definition(input, "nonexistent");
    }
}

#[test]
fn lsp_feature_matrix() {
    let src = r#"
PORT EQU 199
msg DB 'Hello', 0
val DW 42

start:
    MOV AX, val
    CALL helper
    my_macro
    HLT

helper PROC
    RET
helper ENDP

my_macro MACRO
    NOP
ENDM
"#;

    // Completions: prefix filtering & ranking (symbols + instructions + registers)
    let c_mov = completions(src, "MO", Locale::En);
    assert!(c_mov.iter().any(|c| c.label == "MOV" && c.kind == "instruction"));

    let c_msg = completions(src, "ms", Locale::Tr);
    assert!(c_msg.iter().any(|c| c.label == "msg" && c.kind == "symbol"));

    // Hover docs TR & EN for major instructions and registers
    let insts = [
        "MOV", "ADD", "SUB", "INT", "JMP", "CALL", "RET", "PUSH", "POP", "CMP", "LOOP", "MUL",
        "DIV", "LEA", "XOR", "HLT",
    ];
    for inst in insts {
        assert!(hover_doc(inst, Locale::En).is_some(), "Missing EN hover for {inst}");
        assert!(hover_doc(inst, Locale::Tr).is_some(), "Missing TR hover for {inst}");
    }
    let regs = [
        "AX", "BX", "CX", "DX", "SI", "DI", "BP", "SP", "CS", "DS", "ES", "SS", "IP", "FLAGS",
    ];
    for reg in regs {
        assert!(hover_doc(reg, Locale::En).is_some(), "Missing EN hover for {reg}");
        assert!(hover_doc(reg, Locale::Tr).is_some(), "Missing TR hover for {reg}");
    }

    // Goto definition: label, PROC, MACRO, EQU, DB, DW
    assert_eq!(goto_definition(src, "start"), Some(6));
    assert_eq!(goto_definition(src, "helper"), Some(12));
    assert_eq!(goto_definition(src, "my_macro"), Some(16));
    assert_eq!(goto_definition(src, "PORT"), Some(2));
    assert_eq!(goto_definition(src, "msg"), Some(3));
    assert_eq!(goto_definition(src, "val"), Some(4));
}

#[test]
fn context_analyzer_precision_recall_and_trap_tests() {
    // 1. Screen INT 10h
    assert!(analyze_source("INT 10h").panels.contains(&AutoPanel::Screen));
    // 2. Screen INT 21h
    assert!(analyze_source("INT 21h").panels.contains(&AutoPanel::Screen));
    // 3. Screen B800h
    assert!(analyze_source("MOV AX, 0B800h").panels.contains(&AutoPanel::Screen));
    // 4. Screen VGA A000h
    assert!(analyze_source("MOV AX, 0A000h").panels.contains(&AutoPanel::Screen));
    // 5. Stack PUSH/POP/CALL
    assert!(analyze_source("PUSH AX\nPOP AX").panels.contains(&AutoPanel::Stack));
    // 6. Vars DB/DW
    assert!(analyze_source("x DB 1").panels.contains(&AutoPanel::Vars));
    // 7. FPU FINIT/FLD
    assert!(analyze_source("FINIT\nFLD1").panels.contains(&AutoPanel::Fpu));
    // 8-14. All 7 virtual devices by port
    assert!(analyze_source("OUT 4, AL").panels.contains(&AutoPanel::TrafficLights));
    assert!(analyze_source("OUT 7, AL").panels.contains(&AutoPanel::StepperMotor));
    assert!(analyze_source("OUT 9, AL").panels.contains(&AutoPanel::Robot));
    assert!(analyze_source("IN AL, 110").panels.contains(&AutoPanel::SimpleIo));
    assert!(analyze_source("IN AL, 125").panels.contains(&AutoPanel::Thermometer));
    assert!(analyze_source("OUT 130, AL").panels.contains(&AutoPanel::Printer));
    assert!(analyze_source("OUT 199, AL").panels.contains(&AutoPanel::LedDisplay));

    // 15. #start=led_display# directive preserved
    assert!(analyze_source("#start=led_display#\nNOP")
        .panels
        .contains(&AutoPanel::LedDisplay));

    // 16. Negative/trap test: comments and string literals MUST NOT trigger LedDisplay or Screen
    let trap = r#"
        ; OUT 199, AL
        ; INT 10h
        MSG DB "INT 10h", 0
        MSG2 DB 'INT 21h B800h OUT 199, AL', 0
        NOP
    "#;
    let trap_res = analyze_source(trap);
    assert!(
        !trap_res.panels.contains(&AutoPanel::LedDisplay),
        "Comment/string triggered LedDisplay!"
    );
    assert!(
        !trap_res.panels.contains(&AutoPanel::Screen),
        "Comment/string triggered Screen!"
    );
    assert!(trap_res.panels.contains(&AutoPanel::Vars));
}

#[test]
fn runtime_parity_dynamic_port_detection() {
    let src = r#"
        ORG 100h
        MOV DX, 199
        MOV AL, 42
        OUT DX, AL
        HLT
    "#;

    // Static analyzer cannot see literal port 199 in `OUT DX, AL`
    let static_res = analyze_source(src);
    assert!(!static_res.panels.contains(&AutoPanel::LedDisplay));

    // Run real Cpu8086
    let asm = assemble(src);
    assert!(asm.errors.is_empty(), "Assembly failed: {:?}", asm.errors);

    let mut cpu = Cpu8086::new();
    cpu.load_program(&asm);
    for _ in 0..5 {
        cpu.step();
    }
    assert_eq!(detect_runtime_panel(cpu.regs.dx), Some(AutoPanel::LedDisplay));
}

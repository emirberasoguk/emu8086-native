use emu8086_core::assembler::assemble;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::i18n::Locale;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TokenKind {
    Instruction,
    Register,
    Directive,
    Number,
    String,
    Comment,
    Label,
    Macro,
    Plain,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub line: usize,
    pub col: usize,
    pub message: String,
    pub is_error: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionItem {
    pub label: String,
    pub detail: String,
    pub kind: &'static str,
}

const INSTRUCTIONS: &[&str] = &[
    "MOV", "XCHG", "LEA", "LDS", "LES", "PUSH", "POP", "PUSHA", "POPA", "PUSHF", "POPF", "ADD",
    "ADC", "SUB", "SBB", "INC", "DEC", "NEG", "CMP", "MUL", "IMUL", "DIV", "IDIV", "CBW", "CWD",
    "AND", "OR", "XOR", "NOT", "TEST", "SHL", "SAL", "SHR", "SAR", "ROL", "ROR", "RCL", "RCR",
    "JMP", "JZ", "JE", "JNZ", "JNE", "JC", "JNC", "JB", "JAE", "JA", "JBE", "JL", "JGE", "JG",
    "JLE", "JS", "JNS", "JO", "JNO", "JP", "JNP", "JCXZ", "LOOP", "LOOPE", "LOOPZ", "LOOPNE",
    "LOOPNZ", "CALL", "RET", "RETF", "INT", "INTO", "IRET", "IN", "OUT", "HLT", "NOP", "CLC",
    "STC", "CMC", "CLD", "STD", "CLI", "STI", "REP", "REPE", "REPZ", "REPNE", "REPNZ", "MOVSB",
    "MOVSW", "STOSB", "STOSW", "LODSB", "LODSW", "SCASB", "SCASW", "CMPSB", "CMPSW", "FINIT",
    "FNINIT", "FLD", "FILD", "FST", "FSTP", "FIST", "FISTP", "FADD", "FSUB", "FMUL", "FDIV",
    "FCOM", "FCOMP", "FXCH", "FSQRT", "FSIN", "FCOS", "FLDZ", "FLD1", "FLDPI", "FWAIT",
];

const REGISTERS: &[&str] = &[
    "AX", "BX", "CX", "DX", "AH", "AL", "BH", "BL", "CH", "CL", "DH", "DL", "SI", "DI", "BP",
    "SP", "CS", "DS", "ES", "SS", "IP", "FLAGS",
];

const DIRECTIVES: &[&str] = &[
    "ORG", "DB", "DW", "DD", "EQU", "PROC", "ENDP", "MACRO", "ENDM", "LOCAL", "SEGMENT", "ENDS",
    "ASSUME", "END", "EVEN", "ALIGN", "OFFSET", "PTR", "BYTE", "WORD", "DWORD", "NEAR", "FAR",
    "SHORT", "DUP", "INCLUDE", "MODEL", "STACK", "DATA", "CODE", "STARTUP", "EXIT",
];

const MACROS: &[&str] = &[
    "PRINT",
    "PRINTN",
    "PUTC",
    "PTHIS",
    "GOTOXY",
    "CURSOROFF",
    "CURSORON",
    "CLEAR_SCREEN",
    "GET_STRING",
    "PRINT_STRING",
    "SCAN_NUM",
    "PRINT_NUM",
    "PRINT_NUM_UNS",
    "DEFINE_PRINT_STRING",
    "DEFINE_PTHIS",
    "DEFINE_CLEAR_SCREEN",
    "DEFINE_GET_STRING",
    "DEFINE_SCAN_NUM",
    "DEFINE_PRINT_NUM",
    "DEFINE_PRINT_NUM_UNS",
];

fn is_number_token(upper: &str) -> bool {
    if upper.is_empty() {
        return false;
    }
    if let Some(hex) = upper.strip_prefix("0X") {
        return !hex.is_empty() && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    if let Some(hex) = upper.strip_suffix('H') {
        return upper.as_bytes()[0].is_ascii_digit()
            && !hex.is_empty()
            && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    if let Some(bin) = upper.strip_suffix('B') {
        return !bin.is_empty() && bin.chars().all(|c| c == '0' || c == '1');
    }
    if let Some(oct) = upper.strip_suffix('O').or_else(|| upper.strip_suffix('Q')) {
        return !oct.is_empty() && oct.chars().all(|c| ('0'..='7').contains(&c));
    }
    upper.chars().all(|c| c.is_ascii_digit())
}

pub fn tokenize_line(line: &str) -> Vec<(usize, usize, TokenKind)> {
    let mut spans = Vec::new();
    let bytes = line.as_bytes();
    let n = bytes.len();
    let mut i = 0;

    while i < n {
        let b = bytes[i];

        if b.is_ascii_whitespace() {
            let start = i;
            while i < n && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            spans.push((start, i, TokenKind::Plain));
            continue;
        }

        if b == b';' {
            spans.push((i, n, TokenKind::Comment));
            break;
        }

        if b == b'\'' || b == b'"' {
            let quote = b;
            let start = i;
            i += 1;
            while i < n && bytes[i] != quote {
                i += 1;
            }
            if i < n {
                i += 1;
            }
            spans.push((start, i, TokenKind::String));
            continue;
        }

        if b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'#' {
            let start = i;
            while i < n && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b'.' | b'#')) {
                i += 1;
            }
            let word = &line[start..i];
            let upper = word.to_ascii_uppercase();

            // Check for label `name:`
            if i < n && bytes[i] == b':' && !REGISTERS.contains(&upper.as_str()) {
                i += 1;
                spans.push((start, i, TokenKind::Label));
                continue;
            }

            let kind = if INSTRUCTIONS.contains(&upper.as_str()) {
                TokenKind::Instruction
            } else if REGISTERS.contains(&upper.as_str()) {
                TokenKind::Register
            } else if DIRECTIVES.contains(&upper.as_str())
                || upper.starts_with('.')
                || upper.starts_with('#')
            {
                TokenKind::Directive
            } else if MACROS.contains(&upper.as_str()) {
                TokenKind::Macro
            } else if is_number_token(&upper) {
                TokenKind::Number
            } else {
                TokenKind::Plain
            };
            spans.push((start, i, kind));
            continue;
        }

        // Single punctuation/operator byte (or UTF-8 char)
        let ch_len = line[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        spans.push((i, i + ch_len, TokenKind::Plain));
        i += ch_len;
    }

    spans
}

pub fn analyze_diagnostics(source: &str) -> Vec<Diagnostic> {
    let res = assemble(source);
    res.errors
        .into_iter()
        .map(|e| Diagnostic {
            line: e.line,
            col: e.column.unwrap_or(1),
            message: e.message,
            is_error: !e.severity.eq_ignore_ascii_case("warning"),
        })
        .collect()
}

pub fn completions(source: &str, prefix: &str, locale: Locale) -> Vec<CompletionItem> {
    let pref_upper = prefix.trim().to_ascii_uppercase();
    let mut items: Vec<CompletionItem> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let matches_prefix = |cand: &str| -> bool {
        pref_upper.is_empty() || cand.to_ascii_uppercase().starts_with(&pref_upper)
    };

    // 1. User symbols from source (labels, DB/DW/DD/EQU vars, PROC, MACRO)
    for line in source.lines() {
        let code = line.split(';').next().unwrap_or("").trim();
        if code.is_empty() {
            continue;
        }
        let parts: Vec<&str> = code.split_whitespace().collect();
        if let Some(first) = parts.first() {
            if let Some(lbl) = first.strip_suffix(':') {
                let key = lbl.to_ascii_uppercase();
                if matches_prefix(&key) && seen.insert(key) {
                    items.push(CompletionItem {
                        label: lbl.to_string(),
                        detail: match locale {
                            Locale::Tr => "Etiket",
                            Locale::En => "Label",
                        }
                        .to_string(),
                        kind: "label",
                    });
                }
            } else if parts.len() >= 2 {
                let second_upper = parts[1].to_ascii_uppercase();
                if matches!(
                    second_upper.as_str(),
                    "DB" | "DW" | "DD" | "EQU" | "PROC" | "MACRO"
                ) {
                    let sym = first.trim_end_matches(':');
                    let key = sym.to_ascii_uppercase();
                    if matches_prefix(&key) && seen.insert(key) {
                        items.push(CompletionItem {
                            label: sym.to_string(),
                            detail: second_upper,
                            kind: "symbol",
                        });
                    }
                }
            }
        }
    }

    // 2. Instructions
    for &inst in INSTRUCTIONS {
        if matches_prefix(inst) && seen.insert(inst.to_string()) {
            let detail = hover_doc(inst, locale).unwrap_or_else(|| "8086 instruction".to_string());
            items.push(CompletionItem {
                label: inst.to_string(),
                detail,
                kind: "instruction",
            });
        }
    }

    // 3. Registers
    for &reg in REGISTERS {
        if matches_prefix(reg) && seen.insert(reg.to_string()) {
            let detail = hover_doc(reg, locale).unwrap_or_else(|| "8086 register".to_string());
            items.push(CompletionItem {
                label: reg.to_string(),
                detail,
                kind: "register",
            });
        }
    }

    // 4. Common INT 21h / INT 10h AH subfunctions
    let subfuncs: [(&str, &str, &str); 8] = [
        ("AH=01h", "INT 21h: Karakter oku (anket/yankılı)", "INT 21h: Read char with echo"),
        ("AH=02h", "INT 21h: Karakter yaz (DL)", "INT 21h: Write char (DL)"),
        ("AH=09h", "INT 21h: '$' sonlu metin yaz (DS:DX)", "INT 21h: Print '$'-terminated string (DS:DX)"),
        ("AH=0Ah", "INT 21h: Tamponlu satır oku (DS:DX)", "INT 21h: Buffered line input (DS:DX)"),
        ("AH=4Ch", "INT 21h: Programı sonlandır (AL=çıkış kodu)", "INT 21h: Terminate program (AL=exit code)"),
        ("INT 10h AH=00h", "Video modunu ayarla (AL=mod)", "Set video mode (AL=mode)"),
        ("INT 10h AH=02h", "İmleç konumunu ayarla (DH=satır, DL=sütun)", "Set cursor position (DH=row, DL=col)"),
        ("INT 10h AH=0Eh", "Teletype karakter yaz (AL=karakter)", "Teletype character output (AL=char)"),
    ];
    for (lbl, tr, en) in subfuncs {
        if matches_prefix(lbl) && seen.insert(lbl.to_string()) {
            items.push(CompletionItem {
                label: lbl.to_string(),
                detail: match locale {
                    Locale::Tr => tr,
                    Locale::En => en,
                }
                .to_string(),
                kind: "interrupt",
            });
        }
    }

    items
}

pub fn hover_doc(word: &str, locale: Locale) -> Option<String> {
    let key = word.trim().trim_end_matches(':').to_ascii_uppercase();
    let text = match (locale, key.as_str()) {
        // Instructions
        (Locale::Tr, "MOV") => "MOV dst, src — Kaynak değeri hedefe kopyalar (bayrakları değiştirmez).",
        (Locale::En, "MOV") => "MOV dst, src — Copies source operand to destination (flags unchanged).",
        (Locale::Tr, "ADD") => "ADD dst, src — dst = dst + src; CF, PF, AF, ZF, SF, OF bayraklarını günceller.",
        (Locale::En, "ADD") => "ADD dst, src — dst = dst + src; updates CF, PF, AF, ZF, SF, OF.",
        (Locale::Tr, "SUB") => "SUB dst, src — dst = dst - src; CF, PF, AF, ZF, SF, OF bayraklarını günceller.",
        (Locale::En, "SUB") => "SUB dst, src — dst = dst - src; updates CF, PF, AF, ZF, SF, OF.",
        (Locale::Tr, "CMP") => "CMP a, b — a - b hesaplar, sonucu saklamadan bayrakları günceller.",
        (Locale::En, "CMP") => "CMP a, b — Computes a - b and updates flags without storing result.",
        (Locale::Tr, "JMP") => "JMP hedef — Koşulsuz olarak hedef adrese dallanır.",
        (Locale::En, "JMP") => "JMP target — Unconditional jump to target address.",
        (Locale::Tr, "JZ" | "JE") => "JZ/JE hedef — ZF=1 (eşit/sıfır) ise dallanır.",
        (Locale::En, "JZ" | "JE") => "JZ/JE target — Jump if ZF=1 (zero / equal).",
        (Locale::Tr, "JNZ" | "JNE") => "JNZ/JNE hedef — ZF=0 (eşit değil/sıfır değil) ise dallanır.",
        (Locale::En, "JNZ" | "JNE") => "JNZ/JNE target — Jump if ZF=0 (non-zero / not equal).",
        (Locale::Tr, "CALL") => "CALL hedef — Dönüş adresini yığına iter ve alt yordama atlar.",
        (Locale::En, "CALL") => "CALL target — Pushes return address onto stack and jumps to procedure.",
        (Locale::Tr, "RET") => "RET — Yığından dönüş adresini çekip çağıran koda döner.",
        (Locale::En, "RET") => "RET — Pops return address from stack and returns to caller.",
        (Locale::Tr, "PUSH") => "PUSH src — SP'yi 2 azaltır ve 16-bit değeri yığına yazar.",
        (Locale::En, "PUSH") => "PUSH src — Decrements SP by 2 and writes 16-bit value to stack.",
        (Locale::Tr, "POP") => "POP dst — Yığından 16-bit değeri okur ve SP'yi 2 artırır.",
        (Locale::En, "POP") => "POP dst — Reads 16-bit value from stack and increments SP by 2.",
        (Locale::Tr, "INT") => "INT n — Yazılım kesmesi çağırır (örn. INT 21h DOS, INT 10h BIOS video).",
        (Locale::En, "INT") => "INT n — Invokes software interrupt (e.g. INT 21h DOS, INT 10h BIOS video).",
        (Locale::Tr, "IN") => "IN acc, port — I/O portundan AL/AX içine bayt/kelime okur.",
        (Locale::En, "IN") => "IN acc, port — Reads byte/word from I/O port into AL/AX.",
        (Locale::Tr, "OUT") => "OUT port, acc — AL/AX değerini belirtilen I/O portuna yazar.",
        (Locale::En, "OUT") => "OUT port, acc — Writes AL/AX value to the specified I/O port.",
        (Locale::Tr, "LOOP") => "LOOP hedef — CX'i 1 azaltır; CX != 0 ise hedefe dallanır.",
        (Locale::En, "LOOP") => "LOOP target — Decrements CX; jumps to target if CX != 0.",
        (Locale::Tr, "LEA") => "LEA reg, mem — Bellek adresinin etkin ofsetini yazmaca yükler.",
        (Locale::En, "LEA") => "LEA reg, mem — Loads effective offset address of memory operand into register.",
        (Locale::Tr, "MUL") => "MUL src — İşaretsiz çarpma (AL*src -> AX, AX*src -> DX:AX).",
        (Locale::En, "MUL") => "MUL src — Unsigned multiply (AL*src -> AX, AX*src -> DX:AX).",
        (Locale::Tr, "IMUL") => "IMUL src — İşaretli çarpma.",
        (Locale::En, "IMUL") => "IMUL src — Signed multiply.",
        (Locale::Tr, "DIV") => "DIV src — İşaretsiz bölme (AX/src -> AL bölüm, AH kalan).",
        (Locale::En, "DIV") => "DIV src — Unsigned divide (AX/src -> AL quotient, AH remainder).",
        (Locale::Tr, "IDIV") => "IDIV src — İşaretli bölme.",
        (Locale::En, "IDIV") => "IDIV src — Signed divide.",
        (Locale::Tr, "INC") => "INC dst — dst = dst + 1 (CF hariç bayrakları günceller).",
        (Locale::En, "INC") => "INC dst — dst = dst + 1 (updates flags except CF).",
        (Locale::Tr, "DEC") => "DEC dst — dst = dst - 1 (CF hariç bayrakları günceller).",
        (Locale::En, "DEC") => "DEC dst — dst = dst - 1 (updates flags except CF).",
        (Locale::Tr, "AND" | "OR" | "XOR") => "Bit düzeyinde mantıksal işlem; CF=0, OF=0 yapar, ZF/SF/PF günceller.",
        (Locale::En, "AND" | "OR" | "XOR") => "Bitwise logical operation; clears CF/OF and updates ZF/SF/PF.",
        (Locale::Tr, "SHL" | "SHR") => "Bit kaydırma komutu; son çıkan bit CF'e aktarılır.",
        (Locale::En, "SHL" | "SHR") => "Bitwise shift instruction; last shifted-out bit goes into CF.",
        (Locale::Tr, "XCHG") => "XCHG a, b — İki işlenenin değerlerini takas eder.",
        (Locale::En, "XCHG") => "XCHG a, b — Exchanges values of two operands.",
        (Locale::Tr, "HLT") => "HLT — İşlemciyi bir sonraki kesmeye kadar durdurur.",
        (Locale::En, "HLT") => "HLT — Halts CPU execution until next interrupt.",
        (Locale::Tr, "NOP") => "NOP — İşlem yapmaz (1 bayt, 0x90).",
        (Locale::En, "NOP") => "NOP — No operation (1 byte, 0x90).",

        // Registers
        (Locale::Tr, "AX" | "AH" | "AL") => "AX (AH:AL) — Biriktirici (Accumulator); aritmetik ve I/O için ana yazmaç.",
        (Locale::En, "AX" | "AH" | "AL") => "AX (AH:AL) — Accumulator register; primary register for arithmetic and I/O.",
        (Locale::Tr, "BX" | "BH" | "BL") => "BX (BH:BL) — Taban yazmacı (Base); bellek adreslemede kullanılır.",
        (Locale::En, "BX" | "BH" | "BL") => "BX (BH:BL) — Base register; commonly used for base memory addressing.",
        (Locale::Tr, "CX" | "CH" | "CL") => "CX (CH:CL) — Sayaç yazmacı (Counter); LOOP, REP ve kaydırma sayacı.",
        (Locale::En, "CX" | "CH" | "CL") => "CX (CH:CL) — Counter register; used by LOOP, REP, and variable shifts.",
        (Locale::Tr, "DX" | "DH" | "DL") => "DX (DH:DL) — Veri yazmacı (Data); I/O portları, MUL/DIV ve INT 21h.",
        (Locale::En, "DX" | "DH" | "DL") => "DX (DH:DL) — Data register; used for I/O ports, MUL/DIV, and INT 21h.",
        (Locale::Tr, "SI") => "SI — Kaynak İndisi (Source Index); dizi işlemlerinde DS:SI.",
        (Locale::En, "SI") => "SI — Source Index; used with DS:SI in string/array operations.",
        (Locale::Tr, "DI") => "DI — Hedef İndisi (Destination Index); dizi işlemlerinde ES:DI.",
        (Locale::En, "DI") => "DI — Destination Index; used with ES:DI in string/array operations.",
        (Locale::Tr, "BP") => "BP — Taban İşaretçisi (Base Pointer); SS üzerinden yığın çerçevesi erişimi.",
        (Locale::En, "BP") => "BP — Base Pointer; accesses stack frame relative to SS.",
        (Locale::Tr, "SP") => "SP — Yığın İşaretçisi (Stack Pointer); SS:SP yığının tepesini gösterir.",
        (Locale::En, "SP") => "SP — Stack Pointer; SS:SP points to the top of the stack.",
        (Locale::Tr, "CS") => "CS — Kod Segmenti (Code Segment); çalışan komutların segmenti.",
        (Locale::En, "CS") => "CS — Code Segment; segment of currently executing instructions.",
        (Locale::Tr, "DS") => "DS — Veri Segmenti (Data Segment); varsayılan veri erişim segmenti.",
        (Locale::En, "DS") => "DS — Data Segment; default segment for data memory operands.",
        (Locale::Tr, "ES") => "ES — Ek Segment (Extra Segment); STOS/MOVS hedef segmenti.",
        (Locale::En, "ES") => "ES — Extra Segment; destination segment for string operations.",
        (Locale::Tr, "SS") => "SS — Yığın Segmenti (Stack Segment); PUSH/POP/CALL için segment.",
        (Locale::En, "SS") => "SS — Stack Segment; segment used for stack operations.",
        (Locale::Tr, "IP") => "IP — Komut İşaretçisi (Instruction Pointer); CS:IP sonraki komutu gösterir.",
        (Locale::En, "IP") => "IP — Instruction Pointer; CS:IP points to the next instruction.",
        (Locale::Tr, "FLAGS") => "FLAGS — 16-bit durum ve kontrol bayrakları (CF, PF, AF, ZF, SF, TF, IF, DF, OF).",
        (Locale::En, "FLAGS") => "FLAGS — 16-bit status and control flags (CF, PF, AF, ZF, SF, TF, IF, DF, OF).",
        _ => return None,
    };
    Some(text.to_string())
}

pub fn goto_definition(source: &str, symbol: &str) -> Option<usize> {
    let target = symbol.trim().trim_end_matches(':');
    if target.is_empty() {
        return None;
    }
    let target_upper = target.to_ascii_uppercase();

    for (idx, raw_line) in source.lines().enumerate() {
        let code = raw_line.split(';').next().unwrap_or("").trim();
        if code.is_empty() {
            continue;
        }
        let parts: Vec<&str> = code.split_whitespace().collect();
        if let Some(first) = parts.first() {
            if let Some(lbl) = first.strip_suffix(':') {
                if lbl.eq_ignore_ascii_case(&target_upper) {
                    return Some(idx + 1);
                }
            } else if parts.len() >= 2 {
                let second_upper = parts[1].to_ascii_uppercase();
                if matches!(
                    second_upper.as_str(),
                    "DB" | "DW" | "DD" | "EQU" | "PROC" | "MACRO"
                ) && first.eq_ignore_ascii_case(&target_upper)
                {
                    return Some(idx + 1);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_8086_line() {
        let line = "start: MOV AX, 0B800h ; video seg";
        let toks = tokenize_line(line);
        let kinds: Vec<TokenKind> = toks
            .iter()
            .filter(|(_, _, k)| *k != TokenKind::Plain)
            .map(|(_, _, k)| *k)
            .collect();
        assert_eq!(
            kinds,
            vec![
                TokenKind::Label,
                TokenKind::Instruction,
                TokenKind::Register,
                TokenKind::Number,
                TokenKind::Comment
            ]
        );
    }

    #[test]
    fn diagnostics_use_real_assembler() {
        let good = "ORG 100h\nMOV AX, 1\nRET\n";
        assert!(analyze_diagnostics(good).is_empty());

        let bad = "ORG 100h\nINVALID_OP AX, BX\n";
        let diags = analyze_diagnostics(bad);
        assert!(!diags.is_empty());
        assert!(diags.iter().any(|d| d.is_error));
    }

    #[test]
    fn completions_hover_and_goto_def_work() {
        let src = "ORG 100h\nmsg DB 'hi', 0\nmain PROC\nJMP done\ndone:\nRET\nmain ENDP\n";
        assert_eq!(goto_definition(src, "msg"), Some(2));
        assert_eq!(goto_definition(src, "main"), Some(3));
        assert_eq!(goto_definition(src, "done"), Some(5));
        assert_eq!(goto_definition(src, "missing"), None);

        let items = completions(src, "mo", Locale::En);
        assert!(items.iter().any(|i| i.label == "MOV"));

        let user_items = completions(src, "ms", Locale::Tr);
        assert!(user_items.iter().any(|i| i.label == "msg"));

        assert!(hover_doc("MOV", Locale::Tr).is_some());
        assert!(hover_doc("AX", Locale::En).is_some());
    }
}

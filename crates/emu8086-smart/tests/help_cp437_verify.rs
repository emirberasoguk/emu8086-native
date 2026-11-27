use std::collections::HashMap;

use emu8086_core::assembler::assemble;
use emu8086_smart::cp437::{
    cp437_glyph_8x8, render_ascii_table_rgba, render_screen_rgba, CP437_UNICODE,
};
use emu8086_smart::lsp;
use serde::Deserialize;

/// Official Unicode.org CP437.TXT mapping for 0x80..=0xFF (128 entries).
#[rustfmt::skip]
const OFFICIAL_CP437_EXTENDED: [char; 128] = [
    // 0x80..0x8F
    '\u{00C7}', '\u{00FC}', '\u{00E9}', '\u{00E2}', '\u{00E4}', '\u{00E0}', '\u{00E5}', '\u{00E7}',
    '\u{00EA}', '\u{00EB}', '\u{00E8}', '\u{00EF}', '\u{00EE}', '\u{00EC}', '\u{00C4}', '\u{00C5}',
    // 0x90..0x9F
    '\u{00C9}', '\u{00E6}', '\u{00C6}', '\u{00F4}', '\u{00F6}', '\u{00F2}', '\u{00FB}', '\u{00F9}',
    '\u{00FF}', '\u{00D6}', '\u{00DC}', '\u{00A2}', '\u{00A3}', '\u{00A5}', '\u{20A7}', '\u{0192}',
    // 0xA0..0xAF
    '\u{00E1}', '\u{00ED}', '\u{00F3}', '\u{00FA}', '\u{00F1}', '\u{00D1}', '\u{00AA}', '\u{00BA}',
    '\u{00BF}', '\u{2310}', '\u{00AC}', '\u{00BD}', '\u{00BC}', '\u{00A1}', '\u{00AB}', '\u{00BB}',
    // 0xB0..0xBF
    '\u{2591}', '\u{2592}', '\u{2593}', '\u{2502}', '\u{2524}', '\u{2561}', '\u{2562}', '\u{2556}',
    '\u{2555}', '\u{2563}', '\u{2551}', '\u{2557}', '\u{255D}', '\u{255C}', '\u{255B}', '\u{2510}',
    // 0xC0..0xCF
    '\u{2514}', '\u{2534}', '\u{252C}', '\u{251C}', '\u{2500}', '\u{253C}', '\u{255E}', '\u{255F}',
    '\u{255A}', '\u{2554}', '\u{2569}', '\u{2566}', '\u{2560}', '\u{2550}', '\u{256C}', '\u{2567}',
    // 0xD0..0xDF
    '\u{2568}', '\u{2564}', '\u{2565}', '\u{2559}', '\u{2558}', '\u{2552}', '\u{2553}', '\u{256B}',
    '\u{256A}', '\u{2518}', '\u{250C}', '\u{2588}', '\u{2584}', '\u{258C}', '\u{2590}', '\u{2580}',
    // 0xE0..0xEF
    '\u{03B1}', '\u{00DF}', '\u{0393}', '\u{03C0}', '\u{03A3}', '\u{03C3}', '\u{00B5}', '\u{03C4}',
    '\u{03A6}', '\u{0398}', '\u{03A9}', '\u{03B4}', '\u{221E}', '\u{03C6}', '\u{03B5}', '\u{2229}',
    // 0xF0..0xFF
    '\u{2261}', '\u{00B1}', '\u{2265}', '\u{2264}', '\u{2320}', '\u{2321}', '\u{00F7}', '\u{2248}',
    '\u{00B0}', '\u{2219}', '\u{00B7}', '\u{221A}', '\u{207F}', '\u{00B2}', '\u{25A0}', '\u{00A0}',
];

#[test]
fn cp437_unicode_matches_official_ascii_and_extended_tables() {
    // 0x20..=0x7E matches ASCII 1:1
    for code in 0x20u8..=0x7E {
        assert_eq!(
            CP437_UNICODE[code as usize], code as char,
            "ASCII mismatch at 0x{code:02X}"
        );
    }

    // 0x80..=0xFF matches Unicode.org CP437.TXT 1:1
    for (offset, &expected) in OFFICIAL_CP437_EXTENDED.iter().enumerate() {
        let code = 0x80 + offset;
        assert_eq!(
            CP437_UNICODE[code], expected,
            "CP437 extended mismatch at 0x{code:02X}"
        );
    }

    // 0x01..=0x1F and 0x7F are IBM PC display glyphs, not C0/DEL control chars
    for code in 0x01u8..=0x1F {
        let ch = CP437_UNICODE[code as usize];
        assert!(
            !ch.is_control(),
            "0x{code:02X} should be a display glyph, not control char"
        );
    }
    assert_eq!(CP437_UNICODE[0x01], '☺');
    assert_eq!(CP437_UNICODE[0x02], '☻');
    assert_eq!(CP437_UNICODE[0x03], '♥');
    assert_eq!(CP437_UNICODE[0x7F], '⌂');
    assert!(!CP437_UNICODE[0x7F].is_control());
}

#[test]
fn cp437_glyph_8x8_all_253_visible_are_nonzero_and_pairwise_distinct() {
    let mut seen: HashMap<[u8; 8], u8> = HashMap::new();
    let mut visible_count = 0usize;

    for code in 0u8..=255 {
        let glyph = cp437_glyph_8x8(code);
        if matches!(code, 0x00 | 0x20 | 0xFF) {
            assert_eq!(glyph, [0u8; 8], "0x{code:02X} should be blank");
        } else {
            visible_count += 1;
            assert_ne!(glyph, [0u8; 8], "0x{code:02X} should have non-zero bitmap");
            if let Some(prev) = seen.insert(glyph, code) {
                panic!(
                    "Duplicate 8x8 bitmap collision between 0x{prev:02X} and 0x{code:02X}"
                );
            }
        }
    }

    assert_eq!(visible_count, 253);
    assert_eq!(seen.len(), 253);
}

#[test]
fn cp437_render_ascii_table_and_screen_rgba() {
    let (w, h, rgba_sel) = render_ascii_table_rgba(Some(0xDB));
    assert_eq!((w, h), (256, 256));
    assert_eq!(rgba_sel.len(), 256 * 256 * 4);
    assert!(
        rgba_sel.as_chunks::<4>().0.iter().all(|px| px[3] == 255),
        "all pixels must have alpha 255"
    );

    let (w2, h2, rgba_none) = render_ascii_table_rgba(None);
    assert_eq!((w2, h2), (256, 256));
    assert_ne!(rgba_sel, rgba_none, "selected 0xDB should differ from None");

    // Render 'H' at 0xB8000 with light gray on black (0x07)
    let mut ram = vec![0u8; 0xC0000];
    ram[0xB8000] = b'H';
    ram[0xB8001] = 0x07;
    let (sw, sh, screen) = render_screen_rgba(&ram, 80, 25, 1);
    assert_eq!((sw, sh), (640, 200));

    let mut non_black_in_cell = 0usize;
    for y in 0..8usize {
        for x in 0..8usize {
            let idx = (y * sw as usize + x) * 4;
            if screen[idx] > 0 || screen[idx + 1] > 0 || screen[idx + 2] > 0 {
                non_black_in_cell += 1;
            }
        }
    }
    assert!(
        non_black_in_cell > 0,
        "expected non-black foreground pixels for 'H' in (0..8, 0..8)"
    );
}

#[derive(Deserialize)]
struct HelpIndex {
    total_documents: usize,
    total_categories: usize,
    total_snippets: usize,
    categories: HashMap<String, usize>,
    documents: Vec<HelpDoc>,
}

#[derive(Deserialize)]
struct HelpDoc {
    id: String,
    category: String,
    title_en: String,
    title_tr: String,
    summary_en: String,
    summary_tr: String,
    markdown: String,
}

fn extract_asm_snippets(markdown: &str) -> Vec<String> {
    let mut snippets = Vec::new();
    let mut in_asm = false;
    let mut current = String::new();

    for line in markdown.lines() {
        let trimmed = line.trim();
        if !in_asm {
            if trimmed == "```asm" {
                in_asm = true;
                current.clear();
            }
        } else if trimmed == "```" {
            in_asm = false;
            snippets.push(current.clone());
        } else {
            current.push_str(line);
            current.push('\n');
        }
    }

    snippets
}

fn is_complete_program(code: &str) -> bool {
    let upper = code.to_uppercase();
    let trimmed = upper.trim_start();
    trimmed.starts_with("ORG 100H")
        || trimmed.starts_with("#MAKE_COM#")
        || trimmed.starts_with("#MAKE_EXE#")
        || trimmed.starts_with("#MAKE_BIN#")
        || upper.lines().any(|l| {
            let t = l.trim();
            t == "END" || t.starts_with("END ") || t == "HLT" || t == "RET"
        })
}

#[test]
fn help_index_35_docs_and_153_snippets_verify() {
    let raw = include_str!("../data/help_index.json");
    let index: HelpIndex = serde_json::from_str(raw).expect("valid help_index.json");

    assert_eq!(index.total_documents, 35);
    assert_eq!(index.documents.len(), 35);
    assert_eq!(index.total_categories, 5);
    assert_eq!(index.categories.len(), 5);
    assert_eq!(index.total_snippets, 153);

    let mut all_snippets = Vec::new();
    for doc in &index.documents {
        assert!(!doc.id.trim().is_empty(), "empty doc.id");
        assert!(!doc.category.trim().is_empty(), "empty doc.category");
        assert!(!doc.title_en.trim().is_empty(), "empty title_en in {}", doc.id);
        assert!(!doc.title_tr.trim().is_empty(), "empty title_tr in {}", doc.id);
        assert!(!doc.summary_en.trim().is_empty(), "empty summary_en in {}", doc.id);
        assert!(!doc.summary_tr.trim().is_empty(), "empty summary_tr in {}", doc.id);
        assert!(!doc.markdown.trim().is_empty(), "empty markdown in {}", doc.id);
        all_snippets.extend(extract_asm_snippets(&doc.markdown));
    }

    // Searchability checks
    for needle in ["MOV", "INT 21h", "stack"] {
        let needle_lower = needle.to_lowercase();
        let hits = index
            .documents
            .iter()
            .filter(|d| {
                d.title_en.to_lowercase().contains(&needle_lower)
                    || d.summary_en.to_lowercase().contains(&needle_lower)
                    || d.markdown.to_lowercase().contains(&needle_lower)
            })
            .count();
        assert!(hits > 0, "expected search hits for '{needle}'");
    }

    assert_eq!(
        all_snippets.len(),
        139,
        "expected 139 extracted ```asm snippets across 35 docs"
    );

    let mut complete_total = 0usize;
    let mut complete_compiled = 0usize;
    let mut tokenized_lines = 0usize;

    for snippet in &all_snippets {
        for line in snippet.lines() {
            let _tokens = lsp::tokenize_line(line);
            tokenized_lines += 1;
        }

        if is_complete_program(snippet) {
            complete_total += 1;
            if assemble(snippet).errors.is_empty() {
                complete_compiled += 1;
            }
        }
    }

    eprintln!(
        "help_index verified: docs={}, snippets={}, complete_programs={}, compiled={}, tokenized_lines={}",
        index.documents.len(),
        all_snippets.len(),
        complete_total,
        complete_compiled,
        tokenized_lines
    );

    assert!(complete_total > 0, "expected complete program snippets");
    assert!(
        complete_compiled * 100 / complete_total >= 80,
        "expected >=80% pass rate on complete programs, got {complete_compiled}/{complete_total}"
    );
}

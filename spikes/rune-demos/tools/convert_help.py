#!/usr/bin/env python3
"""
Convert original Emu8086 HTML documentation (35 HTML files) into a structured
UTF-8 JSON help index (`data/help_index.json`) with clean Markdown, EN/TR titles
and summaries, categories, and runnable 8086 assembly snippets.

Uses Python standard library only (`html`, `html.parser`, `json`, `pathlib`, `re`).
"""

from __future__ import annotations

import html
import json
import pathlib
import re
import sys
from html.parser import HTMLParser
from typing import Any

DEFAULT_DOC_DIR = pathlib.Path(
    "/home/emir/.var/app/com.usebottles.bottles/data/bottles/bottles/Emu8086/drive_c/emu8086/documentation"
)
DEFAULT_OUT_PATH = (
    pathlib.Path(__file__).resolve().parent.parent / "data" / "help_index.json"
)

# Exact curated metadata for all 35 Emu8086 HTML help topics.
TOPIC_META: dict[str, dict[str, str]] = {
    "8086_bios_and_dos_interrupts": {
        "category": "reference",
        "title_en": "8086 BIOS and DOS Interrupts Reference",
        "title_tr": "8086 BIOS ve DOS Kesmeleri (Interrupt) Referansı",
        "summary_en": "Reference list of BIOS (INT 10h, 11h, 12h, 13h, 15h, 16h, 1Ah), DOS (INT 20h, 21h), and mouse (INT 33h) interrupts supported by Emu8086 with register parameters and examples.",
        "summary_tr": "Emu8086 tarafından desteklenen BIOS (INT 10h, 11h, 12h, 13h, 15h, 16h, 1Ah), DOS (INT 20h, 21h) ve fare (INT 33h) kesmelerinin yazmaç parametreleri ve örnekleriyle referans listesi.",
    },
    "8086_instruction_set": {
        "category": "reference",
        "title_en": "Complete 8086 Instruction Set",
        "title_tr": "Tam 8086 Komut Kümesi Referansı",
        "summary_en": "Alphabetical reference of all 116 Intel 8086 instructions with operand forms, execution algorithms, affected CPU flags, and assembly examples.",
        "summary_tr": "Tüm 116 Intel 8086 komutunun işlenen biçimleri, çalışma algoritmaları, etkilenen bayrakları ve assembly örnekleriyle alfabetik referansı.",
    },
    "_documentation_index": {
        "category": "other",
        "title_en": "Emu8086 Documentation Frameset Index",
        "title_tr": "Emu8086 Dokümantasyon Çerçeve İndeksi",
        "summary_en": "Top-level HTML frameset combining the navigation menu bar and main help content pane.",
        "summary_tr": "Üst gezinme menüsü ile ana yardım penceresini birleştiren üst düzey HTML çerçeve sayfası.",
    },
    "asm_tutorial_01": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 1: What Is Assembly Language?",
        "title_tr": "Assembly Dersi 1: Assembly Dili Nedir ve CPU Yapısı",
        "summary_en": "Introduction to computer architecture, the system bus, 8086 general-purpose registers (AX, BX, CX, DX, SI, DI, BP, SP), segment registers, IP, flags, and effective addresses.",
        "summary_tr": "Bilgisayar mimarisi, sistem veri yolu, 8086 genel amaçlı yazmaçları (AX, BX, CX, DX, SI, DI, BP, SP), segment yazmaçları ve etkin adres (effective address) kavramlarına giriş.",
    },
    "asm_tutorial_02": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 2: Memory Access",
        "title_tr": "Assembly Dersi 2: Bellek Erişimi ve Adresleme Modları",
        "summary_en": "Covers 8086 memory addressing modes using BX, SI, DI, and BP registers, displacements, BYTE PTR / WORD PTR size specifiers, and the MOV instruction.",
        "summary_tr": "BX, SI, DI ve BP yazmaçlarıyla 8086 bellek adresleme modlarını, yerdeğiştirme (displacement) kullanımını, BYTE PTR / WORD PTR belirteçlerini ve MOV komutunu açıklar.",
    },
    "asm_tutorial_03": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 3: Variables",
        "title_tr": "Assembly Dersi 3: Değişkenler, Diziler ve Sabitler",
        "summary_en": "Declaring BYTE (DB) and WORD (DW) variables, character strings, arrays, DUP operator, LEA vs OFFSET address loading, and EQU constants.",
        "summary_tr": "BYTE (DB) ve WORD (DW) değişken tanımlamayı, karakter dizilerini, DUP operatörünü, LEA ve OFFSET ile adres yüklemeyi ve EQU sabitlerini anlatır.",
    },
    "asm_tutorial_04": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 4: Interrupts",
        "title_tr": "Assembly Dersi 4: Yazılım Kesmeleri (Interrupts)",
        "summary_en": "Explains software vs hardware interrupts and demonstrates printing characters to screen using BIOS INT 10h / AH=0Eh teletype sub-function.",
        "summary_tr": "Yazılım ve donanım kesmelerini açıklar; BIOS INT 10h / AH=0Eh alt fonksiyonu ile ekrana karakter yazdırmayı örneklerle gösterir.",
    },
    "asm_tutorial_05": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 5: Common Functions Library (emu8086.inc)",
        "title_tr": "Assembly Dersi 5: Ortak Fonksiyon Kütüphanesi (emu8086.inc)",
        "summary_en": "Using the INCLUDE directive and built-in macros/procedures in emu8086.inc such as PRINT, PRINTN, PUTC, GOTOXY, SCAN_NUM, PRINT_NUM, and GET_STRING.",
        "summary_tr": "INCLUDE yönergesini ve emu8086.inc içindeki PRINT, PRINTN, PUTC, GOTOXY, SCAN_NUM, PRINT_NUM ve GET_STRING gibi hazır makro ve prosedürlerin kullanımını anlatır.",
    },
    "asm_tutorial_06": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 6: Arithmetic and Logic Instructions",
        "title_tr": "Assembly Dersi 6: Aritmetik, Mantıksal Komutlar ve Bayraklar",
        "summary_en": "Explains the 16-bit Flags register (CF, ZF, SF, OF, PF, AF, IF, DF) and arithmetic/bitwise instructions including ADD, SUB, CMP, AND, OR, XOR, MUL, IMUL, DIV, IDIV, INC, DEC, NOT, and NEG.",
        "summary_tr": "16 bitlik Bayraklar (Flags) yazmacını ve ADD, SUB, CMP, AND, OR, XOR, MUL, IMUL, DIV, IDIV, INC, DEC, NOT, NEG aritmetik/mantıksal komutlarını inceler.",
    },
    "asm_tutorial_07": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 7: Program Flow Control",
        "title_tr": "Assembly Dersi 7: Program Akış Kontrolü, Dallanma ve Döngüler",
        "summary_en": "Labels, unconditional JMP, short conditional jumps (JE, JNE, JG, JL, JA, JB, JC, JZ, etc.) after CMP, and counter-based LOOP instructions.",
        "summary_tr": "Etiketleri, koşulsuz JMP komutunu, CMP sonrası koşullu dallanma komutlarını (JE, JNE, JG, JL, JA, JB vb.) ve CX sayaçlı LOOP döngülerini açıklar.",
    },
    "asm_tutorial_08": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 8: Procedures",
        "title_tr": "Assembly Dersi 8: Prosedürler (Alt Programlar)",
        "summary_en": "Declaring reusable subroutines with PROC and ENDP, invoking them with CALL and RET, passing parameters via registers, and avoiding infinite execution fallthrough.",
        "summary_tr": "PROC ve ENDP ile alt program tanımlamayı, CALL ve RET ile çağırmayı, yazmaçlarla parametre aktarımını ve iç içe prosedür kullanımını gösterir.",
    },
    "asm_tutorial_09": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 9: The Stack",
        "title_tr": "Assembly Dersi 9: Yığın (Stack) Belleği Kullanımı",
        "summary_en": "LIFO stack mechanics using SS:SP, saving and restoring 16-bit values with PUSH and POP, exchanging values, and preserving registers inside procedures.",
        "summary_tr": "SS:SP yazmaçlarıyla LIFO yığın (stack) yapısını, PUSH ve POP komutlarıyla 16 bitlik verileri saklayıp geri yüklemeyi ve prosedürlerde yazmaç korumayı anlatır.",
    },
    "asm_tutorial_10": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 10: Macros",
        "title_tr": "Assembly Dersi 10: Makrolar ve LOCAL Etiketler",
        "summary_en": "Defining parameterized compile-time macros with MACRO and ENDM, preventing duplicate label collisions with LOCAL, and comparing macros against procedures.",
        "summary_tr": "MACRO ve ENDM ile parametreli derleme zamanı makroları tanımlamayı, LOCAL ile etiket çakışmalarını önlemeyi ve makro-prosedür farklarını açıklar.",
    },
    "asm_tutorial_11": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 11: Unpublished Placeholder",
        "title_tr": "Assembly Dersi 11: Yayınlanmamış Bölüm Notu",
        "summary_en": "Placeholder page in the original Emu8086 tutorial sequence linking between Part 10 (Macros) and Part 12 (External Devices).",
        "summary_tr": "Orijinal Emu8086 eğitim dizisinde 10. ve 12. bölümler arasında yer alan kısa geçiş sayfası.",
    },
    "asm_tutorial_12": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 12: Controlling External Devices",
        "title_tr": "Assembly Dersi 12: Harici Sanal Cihazların Kontrolü",
        "summary_en": "Controlling virtual peripherals such as the traffic lights device via x86 IN and OUT port instructions and BIOS timer wait interrupts.",
        "summary_tr": "Trafik ışıkları gibi sanal çevre birimlerinin IN ve OUT G/Ç port komutları ve BIOS zamanlayıcı kesmeleriyle nasıl kontrol edileceğini gösterir.",
    },
    "asm_tutorial_end": {
        "category": "tutorials",
        "title_en": "Assembler Tutorial Part 13: Completion & Next Steps",
        "title_tr": "Assembly Dersi 13: Eğitimin Tamamlanması ve Sonraki Adımlar",
        "summary_en": "Concluding page of the 8086 beginner tutorial series pointing learners to the complete 8086 instruction set reference and FAQ.",
        "summary_tr": "Başlangıç seviyesi 8086 assembly eğitim serisinin kapanış sayfası ve tam komut kümesi referansına yönlendirme.",
    },
    "compatibility": {
        "category": "reference",
        "title_en": "MASM / TASM Compatibility Guide",
        "title_tr": "MASM / TASM Uyumluluk Rehberi",
        "summary_en": "Differences between Emu8086 syntax and MASM/TASM assemblers, including '#' directives, ASSUME handling, explicit segment overrides, and label offsets.",
        "summary_tr": "Emu8086 sözdizimi ile MASM/TASM derleyicileri arasındaki '#' yönergeleri, ASSUME davranışı, açık segment önekleri ve etiket farklarını açıklar.",
    },
    "compiler": {
        "category": "ide_guide",
        "title_en": "Compiling Assembly Code (.COM, .EXE, .BIN, .BOOT)",
        "title_tr": "Assembly Kodunu Derleme (.COM, .EXE, .BIN, .BOOT)",
        "summary_en": "Guide to compiling programs in Emu8086, output directives (#make_com#, #make_exe#, #make_bin#, #make_boot#), .binf initial register metadata, and multi-pass assembly diagnostics.",
        "summary_tr": "Emu8086 içinde kod derlemeyi, çıktı türü yönergelerini (#make_com#, #make_exe#, #make_bin#, #make_boot#), başlangıç yazmaç ayarlarını ve derleyici hata mesajlarını açıklar.",
    },
    "custom_memory_map": {
        "category": "hardware_io",
        "title_en": "Custom Memory Map Configuration",
        "title_tr": "Özel Bellek Haritası (Custom Memory Map) Yapılandırması",
        "summary_en": "How to pre-load binary ROM/system images at custom physical or logical hex addresses via custom_memory_map.inf.",
        "summary_tr": "custom_memory_map.inf yapılandırma dosyası ile özel fiziksel veya mantıksal onaltılık adreslere ikili ROM/veri dosyaları yüklemeyi anlatır.",
    },
    "debug": {
        "category": "ide_guide",
        "title_en": "Extended Debugger Commands",
        "title_tr": "Gelişmiş Hata Ayıklayıcı (Extended Debug) Komutları",
        "summary_en": "Interactive debug console commands inherited from DOS DEBUG (compare, dump, enter, fill,unassemble, trace, register inspect/modify) inside the emulator.",
        "summary_tr": "Emülatör içindeki DOS DEBUG uyumlu etkileşimli hata ayıklama komutlarını (bellek dökümü, karşılaştırma, doldurma, adım izleme ve yazmaç değiştirme) açıklar.",
    },
    "editor": {
        "category": "ide_guide",
        "title_en": "Source Code Editor Shortcuts & Features",
        "title_tr": "Kaynak Kod Editörü Kısayolları ve Özellikleri",
        "summary_en": "Mouse actions, keyboard shortcuts, block indentation, bookmarks, and wildcard find/replace features in the Emu8086 source editor.",
        "summary_tr": "Emu8086 kaynak kod editöründeki fare işlemleri, klavye kısayolları, blok girintileme, yer imleri ve joker karakterli arama/değiştirme özelliklerini listeler.",
    },
    "emulator": {
        "category": "ide_guide",
        "title_en": "Using the Emulator & Virtual Drives",
        "title_tr": "Emülatör Kullanımı ve Sanal Sürücüler",
        "summary_en": "Loading executables into the emulator, single-stepping through instructions, inspecting virtual floppy/drive folders, and boot/sector emulation notes.",
        "summary_tr": "Derlenen programları emülatöre yüklemeyi, adım adım çalıştırmayı, sanal disket/sürücü klasörlerini ve önyükleme (boot) emülasyonunu anlatır.",
    },
    "help": {
        "category": "other",
        "title_en": "Emu8086 Documentation Home",
        "title_tr": "Emu8086 Dokümantasyon Ana Sayfası",
        "summary_en": "Main table of contents linking to beginner tutorials, IDE guides, the 8086 instruction set, interrupts, memory map, and virtual I/O devices.",
        "summary_tr": "Başlangıç dersleri, IDE rehberleri, 8086 komut kümesi, kesmeler, bellek tablosu ve sanal G/Ç cihazlarına bağlantı veren ana içindekiler sayfası.",
    },
    "index": {
        "category": "other",
        "title_en": "Emu8086 Documentation Frameset",
        "title_tr": "Emu8086 Dokümantasyon Giriş Çerçevesi",
        "summary_en": "Entry HTML frameset loading the top navigation menu and main documentation index.",
        "summary_tr": "Üst gezinme çubuğunu ve ana dokümantasyon sayfasını yükleyen giriş HTML çerçevesi.",
    },
    "io": {
        "category": "hardware_io",
        "title_en": "I/O Ports, Hardware Interrupts & Virtual Devices",
        "title_tr": "G/Ç Portları, Donanım Kesmeleri ve Sanal Cihazlar",
        "summary_en": "Port-mapped I/O via emu8086.io, hardware interrupt simulation via emu8086.hw, and programming specs for Traffic Lights, Stepper Motor, LED Display, Thermometer, Robot, and Simple I/O devices.",
        "summary_tr": "emu8086.io üzerinden port tabanlı G/Ç erişimini, emu8086.hw donanım kesmelerini ve Trafik Işıkları, Step Motor, LED Ekran, Termometre ve Robot sanal cihazlarının port protokollerini açıklar.",
    },
    "memory": {
        "category": "hardware_io",
        "title_en": "Global 1 MB Memory Map & BIOS Data Area",
        "title_tr": "1 MB Genel Bellek Haritası ve BIOS Veri Alanı",
        "summary_en": "Physical memory layout of the 1 MB 8086 address space including the Interrupt Vector Table (00000h-00400h), BIOS data area, CGA/VGA video RAM, and ROM regions.",
        "summary_tr": "Kesme Vektör Tablosu (00000h-00400h), BIOS veri alanı, video belleği (VRAM) ve ROM bölgeleri dahil 1 MB 8086 fiziksel bellek haritasını detaylandırır.",
    },
    "menu": {
        "category": "other",
        "title_en": "Documentation Top Navigation Bar",
        "title_tr": "Dokümantasyon Üst Gezinme Çubuğu",
        "summary_en": "Quick navigation header linking to Documentation Index, Licence, Tutorials, 8086 Instruction Set, and Interrupts.",
        "summary_tr": "Dokümantasyon İndeksi, Lisans, Dersler, 8086 Komut Kümesi ve Kesmelere hızlı erişim sağlayan üst menü çubuğu.",
    },
    "numbering_systems_tutorial": {
        "category": "tutorials",
        "title_en": "Numbering Systems Tutorial (Decimal, Binary, Hexadecimal)",
        "title_tr": "Sayı Sistemleri Dersi (Onluk, İkilik, Onaltılık ve İşaretli Sayılar)",
        "summary_en": "Base conversions between decimal, binary, octal, and hexadecimal, Emu8086 numeric suffixes (b, o, d, h), signed two's complement representation, and base calculator expressions.",
        "summary_tr": "Onluk, ikilik, sekizlik ve onaltılık taban dönüşümlerini, sayı soneklerini (b, o, d, h), ikinin tümleyeni işaretli sayıları ve taban hesap makinesini anlatır.",
    },
    "reference": {
        "category": "reference",
        "title_en": "Emu8086 Reference Index",
        "title_tr": "Emu8086 Teknik Referans İndeksi",
        "summary_en": "Directory of technical reference topics covering the editor, compiler, emulator, instruction set, interrupts, memory map, MASM/TASM compatibility, and I/O ports.",
        "summary_tr": "Editör, derleyici, emülatör, komut kümesi, kesmeler, bellek haritası, MASM/TASM uyumluluğu ve G/Ç portlarını kapsayan teknik referans dizini.",
    },
    "register": {
        "category": "other",
        "title_en": "Emu8086 Licensing Information",
        "title_tr": "Emu8086 Lisans Bilgileri",
        "summary_en": "Original shareware evaluation notice and licensing tiers for Emu8086.",
        "summary_tr": "Orijinal Emu8086 deneme sürümü ve lisans türleri hakkında bilgilendirme sayfası.",
    },
    "requirements": {
        "category": "other",
        "title_en": "Minimum Software & System Requirements",
        "title_tr": "Minimum Sistem ve Yazılım Gereksinimleri",
        "summary_en": "Original Windows OS, display resolution, color depth, and installation privilege requirements for Emu8086.",
        "summary_tr": "Orijinal Emu8086 sürümü için işletim sistemi, ekran çözünürlüğü ve kurulum gereksinimleri.",
    },
    "start": {
        "category": "other",
        "title_en": "Getting Started Frameset",
        "title_tr": "Başlangıç Rehberi Çerçeve Sayfası",
        "summary_en": "HTML frameset opening the top menu bar alongside the 'Where to start?' quickstart guide.",
        "summary_tr": "Üst gezinme menüsü ile birlikte 'Nereden Başlamalı?' hızlı başlangıç rehberini açan çerçeve sayfası.",
    },
    "start_unframed": {
        "category": "ide_guide",
        "title_en": "Where to Start? Quickstart Guide",
        "title_tr": "Nereden Başlamalı? Hızlı Başlangıç Rehberi",
        "summary_en": "Step-by-step walkthrough for opening the Hello World sample, assembling with F5, stepping through instructions with F8, and inspecting registers and screen output.",
        "summary_tr": "Hello World örneğini açma, F5 ile derleyip emüle etme, F8 ile adım adım çalıştırma ve yazmaçları inceleme için hızlı başlangıç rehberi.",
    },
    "stop_on_condition": {
        "category": "ide_guide",
        "title_en": "Stop on Condition (Conditional Breakpoints)",
        "title_tr": "Koşullu Durdurma (Stop on Condition)",
        "summary_en": "Setting register, memory, arithmetic, and boolean watch expressions to pause emulation automatically when a target condition becomes true.",
        "summary_tr": "Yazmaç, bellek ve mantıksal ifadeler tanımlayarak belirli bir koşul sağlandığında emülasyonu otomatik durdurma özelliğini açıklar.",
    },
    "tutorials": {
        "category": "tutorials",
        "title_en": "8086 Assembler Tutorials Index",
        "title_tr": "8086 Assembly Eğitim Serisi İndeksi",
        "summary_en": "Ordered index of the beginner 8086 assembly language tutorials from numbering systems through external device control.",
        "summary_tr": "Sayı sistemlerinden harici cihaz kontrolüne kadar tüm 8086 assembly başlangıç derslerinin sıralı listesi.",
    },
}

# Valid 8086 mnemonics and assembler directives for runnable snippet detection.
ASM_MNEMONICS = {
    "aaa", "aad", "aam", "aas", "adc", "add", "and", "call", "cbw", "clc",
    "cld", "cli", "cmc", "cmp", "cmpsb", "cmpsw", "cwd", "daa", "das", "dec",
    "div", "hlt", "idiv", "imul", "in", "inc", "int", "into", "iret", "ja",
    "jae", "jb", "jbe", "jc", "jcxz", "je", "jg", "jge", "jl", "jle", "jmp",
    "jna", "jnae", "jnb", "jnbe", "jnc", "jne", "jng", "jnge", "jnl", "jnle",
    "jno", "jnp", "jns", "jnz", "jo", "jp", "jpe", "jpo", "js", "jz", "lahf",
    "lds", "lea", "les", "lodsb", "lodsw", "loop", "loope", "loopne", "loopnz",
    "loopz", "mov", "movsb", "movsw", "mul", "neg", "nop", "not", "or", "out",
    "pop", "popa", "popf", "push", "pusha", "pushf", "rcl", "rcr", "rep",
    "repe", "repne", "repnz", "repz", "ret", "retf", "rol", "ror", "sahf",
    "sal", "sar", "sbb", "scasb", "scasw", "shl", "shr", "stc", "std", "sti",
    "stosb", "stosw", "sub", "test", "xchg", "xlat", "xlatb", "xor",
    # Emu8086 macros commonly runnable with include 'emu8086.inc'
    "putc", "gotoxy", "print", "printn", "cursoroff", "cursoron",
}

ASM_DIRECTIVES = {
    "org", "include", "name", "db", "dw", "dd", "equ", "proc", "endp",
    "macro", "endm", "local", "segment", "ends", "end",
    "define_scan_num", "define_print_string", "define_pthis",
    "define_get_string", "define_clear_screen", "define_print_num",
    "define_print_num_uns",
}

NON_RUNNABLE_PLACEHOLDERS = re.compile(
    r"\b(REG|SREG|memory|immediate|parameters|\.\.\.|etc\.\.\.|here goes the code)\b|^\s*name\s+PROC\b",
    re.IGNORECASE | re.MULTILINE,
)

NO_OPERAND_MNEMONICS = {
    "aaa", "aad", "aam", "aas", "cbw", "clc", "cld", "cli", "cmc", "cmpsb",
    "cmpsw", "cursoroff", "cursoron", "cwd", "daa", "das", "hlt", "into",
    "iret", "lahf", "lodsb", "lodsw", "movsb", "movsw", "nop", "popa",
    "popf", "pusha", "pushf", "ret", "retf", "sahf", "scasb", "scasw",
    "stc", "std", "sti", "stosb", "stosw", "xlat", "xlatb",
}


def is_runnable_asm_snippet(code: str) -> bool:
    """Return True if a code block looks like concrete, runnable 8086 assembly."""
    lines = [ln.strip() for ln in code.splitlines() if ln.strip()]
    if not lines:
        return False

    # Reject syntax-template / pseudo-algorithm blocks.
    non_comment_text = "\n".join(
        ln.split(";", 1)[0] for ln in lines if not ln.lstrip().startswith(";")
    )
    if NON_RUNNABLE_PLACEHOLDERS.search(non_comment_text):
        return False
    if re.search(r"\b(if low nibble|Push to stack:|Pop from stack:|Hex - Decimal|Command\s+Keystroke|wildcards:)\b", code, re.I):
        return False

    instr_count = 0
    directive_count = 0
    concrete_operand_hits = 0

    for raw_line in lines:
        line = raw_line.split(";", 1)[0].strip()
        if not line:
            continue
        if line.startswith("#") and line.endswith("#"):
            directive_count += 1
            continue

        # Strip optional leading label `foo:`
        line_no_label = re.sub(r"^[A-Za-z_@$?][\w@$?]*\s*:\s*", "", line)
        if not line_no_label:
            continue

        parts = line_no_label.split(None, 1)
        first = parts[0].lower()
        rest = parts[1].strip() if len(parts) > 1 else ""

        # Variable / macro / proc declaration: `var1 db 5` or `m1 macro p1`
        if len(parts) > 1:
            sec = rest.split(None, 1)[0].lower().rstrip(":")
            if sec in {"db", "dw", "dd", "equ", "proc", "endp", "macro", "endm", "segment", "ends"}:
                directive_count += 1
                continue
            if sec == "=":
                directive_count += 1
                continue

        if first in ASM_DIRECTIVES:
            directive_count += 1
            continue

        if first in ASM_MNEMONICS:
            if not rest and first not in NO_OPERAND_MNEMONICS:
                return False
            instr_count += 1
            if not rest or re.search(
                r"\b(ax|bx|cx|dx|ah|al|bh|bl|ch|cl|dh|dl|si|di|bp|sp|cs|ds|es|ss|\d|[0-9a-f]+h|[01]+b)\b|['\"\[]",
                rest,
                re.I,
            ):
                concrete_operand_hits += 1
            continue

        # Reject prose lines that aren't valid assembly statements.
        if len(line_no_label.split()) >= 5 and not any(ch in line_no_label for ch in (",", "[", "'", '"')):
            return False

    if instr_count == 0:
        return False

    # Require either >=2 instructions, or 1 instruction with an explicit directive (like ORG) or INT/RET/OUT/IN.
    if instr_count >= 2 and concrete_operand_hits >= 1:
        return True
    if instr_count == 1 and directive_count >= 1 and concrete_operand_hits >= 1:
        return True
    return False


def clean_code_text(raw_text: str) -> str:
    """Normalize whitespace in extracted assembly code while preserving indentation."""
    text = html.unescape(raw_text).replace("\xa0", " ").replace("\r\n", "\n").replace("\r", "\n")
    lines = [ln.rstrip() for ln in text.split("\n")]
    while lines and not lines[0].strip():
        lines.pop(0)
    while lines and not lines[-1].strip():
        lines.pop()
    if not lines:
        return ""
    # Dedent common leading spaces/tabs only if every non-empty line is indented.
    non_empty = [ln.expandtabs(4) for ln in lines if ln.strip()]
    min_indent = min(len(ln) - len(ln.lstrip(" ")) for ln in non_empty)
    cleaned: list[str] = []
    prev_blank = False
    for ln in lines:
        expanded = ln.expandtabs(4)
        stripped = expanded[min_indent:] if len(expanded) >= min_indent else expanded.lstrip()
        stripped = stripped.rstrip()
        if not stripped:
            if not prev_blank:
                cleaned.append("")
            prev_blank = True
        else:
            cleaned.append(stripped)
            prev_blank = False
    return "\n".join(cleaned)


class EmuHtmlConverter(HTMLParser):
    """Stdlib HTML-to-Markdown + ASM snippet extractor tailored to Emu8086 docs."""

    def __init__(self, doc_id: str, doc_title_en: str) -> None:
        super().__init__(convert_charrefs=False)
        self.doc_id = doc_id
        self.doc_title_en = doc_title_en

        self.in_head = False
        self.in_title = False
        self.in_pre = 0
        self.in_code = 0
        self.in_bold = 0
        self.in_italic = 0
        self.list_stack: list[tuple[str, int]] = []

        # Stack of font attributes: (is_fixed_font, is_heading_font)
        self.font_stack: list[tuple[bool, bool]] = []

        # Table capture state
        self.table_depth = 0
        self.current_table: list[list[str]] = []
        self.current_row: list[str] | None = None
        self.cell_chunks: list[str] | None = None

        # Pre/code/fixedsys block capture
        self.pre_chunks: list[str] = []
        self.fixed_chunks: list[str] = []
        self.capturing_fixed_block = False

        # Anchor / section tracking for meaningful snippet titles
        self.last_anchor: str = ""
        self.last_heading: str = ""
        self.recent_bold: str = ""
        self._bold_buf: list[str] = []

        self.md_chunks: list[str] = []
        self.frames: list[tuple[str, str]] = []
        self.snippets: list[dict[str, str]] = []
        self._seen_codes: set[str] = set()

    def _emit(self, text: str) -> None:
        if self.in_head:
            return
        if self.in_pre > 0:
            self.pre_chunks.append(text)
            return
        if self.table_depth == 1 and self.cell_chunks is not None:
            self.cell_chunks.append(text)
            return
        self.md_chunks.append(text)

    @property
    def _in_fixed_font(self) -> bool:
        return any(f[0] for f in self.font_stack)

    @property
    def _in_heading_font(self) -> bool:
        return any(f[1] for f in self.font_stack)

    def _derive_snippet_title(self, code: str, idx: int) -> str:
        # 1. Instruction set anchor (e.g. AAA, MOV, JNZ)
        if self.doc_id == "8086_instruction_set":
            if self.last_anchor and self.last_anchor.lower() != "top1":
                return f"{self.last_anchor.upper()} Instruction Example"
            if "PRINTN" in code:
                return "PRINTN Macro Step-Over Example"
            return f"Instruction Set Example {idx}"

        # 2. BIOS / DOS interrupts anchor (e.g. int10h_00h -> INT 10h / 00h)
        if self.doc_id == "8086_bios_and_dos_interrupts":
            if self.last_anchor:
                m = re.match(r"int([0-9a-f]+h)_([0-9a-f]+h)", self.last_anchor, re.I)
                if m:
                    return f"INT {m.group(1).upper()} / {m.group(2).upper()} Example"
            return f"BIOS / DOS Interrupt Example {idx}"

        # 3. Leading comment or `name "..."` directive in code
        first_lines = [ln.strip() for ln in code.splitlines() if ln.strip()][:4]
        for ln in first_lines:
            m_name = re.match(r'^name\s+["\']([^"\']+)["\']', ln, re.I)
            if m_name:
                return f"{self.doc_title_en} ({m_name.group(1)})"
        for ln in first_lines:
            if ln.startswith(";"):
                comment = ln.lstrip("; ").strip().rstrip(":.")
                if 4 <= len(comment) <= 68 and not comment.lower().startswith("emu8086"):
                    return comment[0].upper() + comment[1:]

        # 4. Recent section heading or bold label
        context = self.last_heading or self.recent_bold
        if (
            context
            and len(context) >= 3
            and len(context) <= 70
            and re.search(r"[A-Za-z0-9]{2,}", context)
            and context.lower() not in {"example", "for example"}
        ):
            return f"{context} (Example {idx})"

        return f"{self.doc_title_en} - Example {idx}"

    def _record_snippet_if_asm(self, raw_code: str) -> str:
        code = clean_code_text(raw_code)
        if not code:
            return ""
        if is_runnable_asm_snippet(code):
            norm_key = re.sub(r"\s+", " ", code).strip().lower()
            if norm_key not in self._seen_codes:
                self._seen_codes.add(norm_key)
                title = self._derive_snippet_title(code, len(self.snippets) + 1)
                self.snippets.append({"title": title, "code": code})
            return f"\n\n```asm\n{code}\n```\n\n"
        return f"\n\n```text\n{code}\n```\n\n"

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        t = tag.lower()
        attr_map = {k.lower(): (v or "") for k, v in attrs}

        if t == "head":
            self.in_head = True
            return
        if t == "title":
            self.in_title = True
            return
        if t == "frame":
            src = attr_map.get("src", "").strip()
            name = attr_map.get("name", "").strip() or src
            if src:
                self.frames.append((name, src))
            return
        if self.in_head:
            return

        if t == "a":
            anchor_name = attr_map.get("name", "").strip()
            if anchor_name and anchor_name.lower() != "top1":
                self.last_anchor = anchor_name
            href = attr_map.get("href", "").strip()
            if href and not href.startswith("#top"):
                self._pending_href = href
            else:
                self._pending_href = ""
            return

        if t in {"h1", "h2", "h3", "h4"}:
            level = int(t[1])
            self._emit(f"\n\n{'#' * level} ")
            return

        if t == "font":
            face = attr_map.get("face", "").lower()
            size = attr_map.get("size", "").strip()
            is_fixed = face in {"fixedsys", "terminal", "courier", "courier new"}
            is_heading = size in {"+2", "+1", "4", "5", "6"}
            self.font_stack.append((is_fixed, is_heading))
            if is_fixed and self.in_pre == 0 and self.table_depth == 0:
                self.capturing_fixed_block = True
                self.fixed_chunks = []
            return

        if t == "pre":
            self.in_pre += 1
            if self.in_pre == 1:
                self.pre_chunks = []
            return

        if t == "code":
            self.in_code += 1
            if self.in_pre == 0:
                self._emit("`")
            return

        if t in {"b", "strong"}:
            self.in_bold += 1
            self._bold_buf = []
            if self.in_pre == 0 and not self.capturing_fixed_block:
                if self._in_heading_font and self.table_depth == 0:
                    self._emit("\n\n## ")
                else:
                    self._emit("**")
            return

        if t in {"i", "em"}:
            self.in_italic += 1
            if self.in_pre == 0 and not self.capturing_fixed_block:
                self._emit("*")
            return

        if t == "br":
            if self.in_pre > 0:
                self.pre_chunks.append("\n")
            elif self.capturing_fixed_block:
                self.fixed_chunks.append("\n")
            elif self.table_depth == 1 and self.cell_chunks is not None:
                self.cell_chunks.append(" / ")
            else:
                self._emit("\n")
            return

        if t == "p":
            if not self.capturing_fixed_block:
                self._emit("\n\n")
            return

        if t == "hr":
            if self.table_depth == 0 and not self.capturing_fixed_block:
                self._emit("\n\n---\n\n")
            return

        if t == "blockquote":
            if self.table_depth == 0 and not self.capturing_fixed_block:
                self._emit("\n\n")
            return

        if t in {"ul", "ol"}:
            self.list_stack.append((t, 0))
            if self.table_depth == 0 and not self.capturing_fixed_block:
                self._emit("\n")
            return

        if t == "li":
            if self.list_stack:
                lt, count = self.list_stack[-1]
                count += 1
                self.list_stack[-1] = (lt, count)
                prefix = f"{count}. " if lt == "ol" else "- "
            else:
                prefix = "- "
            if self.capturing_fixed_block:
                self.fixed_chunks.append(f"\n{prefix}")
            elif self.table_depth == 1 and self.cell_chunks is not None:
                self.cell_chunks.append(f" {prefix}")
            else:
                self._emit(f"\n{prefix}")
            return

        if t == "img":
            src = attr_map.get("src", "").strip()
            alt = attr_map.get("alt", "").strip()
            if src and "back_to_top" not in src.lower() and self.table_depth == 0:
                label = alt or pathlib.Path(src).stem
                self._emit(f"\n\n![{label}]({src})\n\n")
            return

        if t == "table":
            # Special case: 8086_instruction_set main table has 116 huge rows; render as sections instead of a 100KB single-line pipe table.
            if self.doc_id == "8086_instruction_set" and attr_map.get("cellpadding") == "10":
                return
            self.table_depth += 1
            if self.table_depth == 1:
                self.current_table = []
            return

        if t == "tr" and self.table_depth == 1:
            self.current_row = []
            return

        if t in {"td", "th"} and self.table_depth == 1:
            self.cell_chunks = []
            return
        if t in {"td", "th"} and self.table_depth == 0:
            self._emit("\n")
            return

    def handle_endtag(self, tag: str) -> None:
        t = tag.lower()
        if t == "head":
            self.in_head = False
            return
        if t == "title":
            self.in_title = False
            return
        if self.in_head:
            return

        if t in {"h1", "h2", "h3", "h4"}:
            self._emit("\n\n")
            return

        if t == "pre" and self.in_pre > 0:
            self.in_pre -= 1
            if self.in_pre == 0:
                raw_code = "".join(self.pre_chunks)
                self.pre_chunks = []
                rendered = self._record_snippet_if_asm(raw_code)
                if self.table_depth == 1 and self.cell_chunks is not None:
                    compact = clean_code_text(raw_code).replace("\n", "; ")
                    self.cell_chunks.append(f" `{compact}` ")
                else:
                    self.md_chunks.append(rendered)
            return

        if t == "font" and self.font_stack:
            was_fixed, _ = self.font_stack.pop()
            if was_fixed and not self._in_fixed_font and self.capturing_fixed_block:
                self.capturing_fixed_block = False
                raw_fixed = "".join(self.fixed_chunks)
                self.fixed_chunks = []
                lines = [ln.strip() for ln in clean_code_text(raw_fixed).splitlines() if ln.strip()]
                if len(lines) >= 2:
                    self.md_chunks.append(self._record_snippet_if_asm(raw_fixed))
                elif len(lines) == 1:
                    if is_runnable_asm_snippet(lines[0]):
                        self._record_snippet_if_asm(lines[0])
                    self.md_chunks.append(f"`{lines[0]}`")
            return

        if t == "code" and self.in_code > 0:
            self.in_code -= 1
            if self.in_pre == 0:
                self._emit("`")
            return

        if t in {"b", "strong"} and self.in_bold > 0:
            self.in_bold -= 1
            btxt = re.sub(r"\s+", " ", "".join(self._bold_buf)).strip()
            if btxt and len(btxt) <= 80:
                self.recent_bold = btxt
                if self._in_heading_font and self.table_depth == 0:
                    self.last_heading = btxt
            if self.in_pre == 0 and not self.capturing_fixed_block:
                if self._in_heading_font and self.table_depth == 0:
                    self._emit("\n\n")
                else:
                    self._emit("**")
            return

        if t in {"i", "em"} and self.in_italic > 0:
            self.in_italic -= 1
            if self.in_pre == 0 and not self.capturing_fixed_block:
                self._emit("*")
            return

        if t in {"ul", "ol"} and self.list_stack:
            self.list_stack.pop()
            if self.table_depth == 0 and not self.capturing_fixed_block:
                self._emit("\n")
            return

        if t in {"td", "th"} and self.table_depth == 1 and self.cell_chunks is not None:
            cell_txt = re.sub(r"\s+", " ", "".join(self.cell_chunks)).strip(" /")
            if self.current_row is not None:
                self.current_row.append(cell_txt)
            self.cell_chunks = None
            return

        if t == "tr" and self.table_depth == 1 and self.current_row is not None:
            if any(c for c in self.current_row):
                self.current_table.append(self.current_row)
            self.current_row = None
            return

        if t == "table" and self.table_depth > 0:
            self.table_depth -= 1
            if self.table_depth == 0 and self.current_table:
                self.md_chunks.append(self._format_table(self.current_table))
                self.current_table = []
            return

    def _format_table(self, rows: list[list[str]]) -> str:
        # Single-cell wrapper tables are used as callout boxes in Emu8086 tutorials.
        if len(rows) == 1 and len(rows[0]) == 1:
            content = rows[0][0]
            return f"\n\n> {content}\n\n"

        col_count = max(len(r) for r in rows)
        padded = [r + [""] * (col_count - len(r)) for r in rows]
        escaped = [[c.replace("|", "\\|") for c in r] for r in padded]

        lines = [
            "| " + " | ".join(escaped[0]) + " |",
            "| " + " | ".join(["---"] * col_count) + " |",
        ]
        for r in escaped[1:]:
            lines.append("| " + " | ".join(r) + " |")
        return "\n\n" + "\n".join(lines) + "\n\n"

    def handle_data(self, data: str) -> None:
        if self.in_head:
            return
        if self.in_pre > 0:
            self.pre_chunks.append(data)
            return
        text = data.replace("\xa0", " ")
        if self.in_bold > 0:
            self._bold_buf.append(text)
        if self.capturing_fixed_block:
            self.fixed_chunks.append(text)
            return
        text = re.sub(r"[ \t\r\n]+", " ", text)
        self._emit(text)

    def handle_entityref(self, name: str) -> None:
        val = html.unescape(f"&{name};")
        self.handle_data(val)

    def handle_charref(self, name: str) -> None:
        val = html.unescape(f"&#{name};")
        self.handle_data(val)

    def get_markdown(self, title_en: str) -> str:
        if self.frames and not "".join(self.md_chunks).strip():
            frame_lines = [f"# {title_en}", "", "Frameset layout:"]
            for name, src in self.frames:
                frame_lines.append(f"- **{name}**: `{src}`")
            return "\n".join(frame_lines)

        raw = "".join(self.md_chunks)
        # Clean empty bold/italic markers and tidy spacing
        raw = re.sub(r"\*\*\s*\*\*", "", raw)
        raw = re.sub(r"\*\s*\*", "", raw)
        lines = [ln.rstrip() for ln in raw.splitlines()]

        cleaned_lines: list[str] = []
        blank_run = 0
        for ln in lines:
            # Collapse spaces outside fenced code blocks
            s = ln.strip() if not ln.startswith(("    ", "|", "- ", "> ")) else ln
            if not s.strip():
                blank_run += 1
                if blank_run <= 1:
                    cleaned_lines.append("")
            else:
                blank_run = 0
                cleaned_lines.append(s)

        body = "\n".join(cleaned_lines).strip()
        if not body.startswith("#"):
            body = f"# {title_en}\n\n{body}"
        return body


def parse_document(html_path: pathlib.Path) -> dict[str, Any]:
    doc_id = html_path.stem
    raw_bytes = html_path.read_bytes()
    try:
        raw_html = raw_bytes.decode("utf-8-sig")
    except UnicodeDecodeError:
        raw_html = raw_bytes.decode("cp1252", errors="replace")

    meta = TOPIC_META.get(doc_id)
    if meta is None:
        title_m = re.search(r"<title>(.*?)</title>", raw_html, re.I | re.S)
        fallback_title = (
            html.unescape(re.sub(r"\s+", " ", title_m.group(1)).strip())
            if title_m
            else doc_id
        )
        meta = {
            "category": "other",
            "title_en": fallback_title,
            "title_tr": fallback_title,
            "summary_en": f"Emu8086 documentation page for {fallback_title}.",
            "summary_tr": f"{fallback_title} için Emu8086 dokümantasyon sayfası.",
        }

    parser = EmuHtmlConverter(doc_id=doc_id, doc_title_en=meta["title_en"])
    parser.feed(raw_html)
    parser.close()

    markdown = parser.get_markdown(meta["title_en"])

    return {
        "id": doc_id,
        "category": meta["category"],
        "title_en": meta["title_en"],
        "title_tr": meta["title_tr"],
        "summary_en": meta["summary_en"],
        "summary_tr": meta["summary_tr"],
        "markdown": markdown,
        "snippets": parser.snippets,
    }


def main() -> int:
    doc_dir = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_DOC_DIR
    out_path = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else DEFAULT_OUT_PATH

    if not doc_dir.is_dir():
        print(f"ERROR: documentation directory not found: {doc_dir}", file=sys.stderr)
        return 1

    html_files = sorted(doc_dir.glob("*.html"))
    documents = [parse_document(p) for p in html_files]

    category_counts: dict[str, int] = {}
    total_snippets = 0
    for doc in documents:
        cat = doc["category"]
        category_counts[cat] = category_counts.get(cat, 0) + 1
        total_snippets += len(doc["snippets"])

    payload = {
        "version": 1,
        "source": "Emu8086 Original HTML Documentation",
        "total_documents": len(documents),
        "total_categories": len(category_counts),
        "categories": category_counts,
        "total_snippets": total_snippets,
        "documents": documents,
    }

    out_path.parent.mkdir(parents=True, exist_ok=True)
    json_text = json.dumps(payload, ensure_ascii=False, separators=(",", ":"))
    out_path.write_text(json_text, encoding="utf-8")

    # Reload to strictly verify JSON validity and non-emptiness
    reloaded = json.loads(out_path.read_text(encoding="utf-8"))
    assert reloaded["total_documents"] == len(html_files) > 0

    size_kb = out_path.stat().st_size / 1024.0
    sample_titles: list[str] = []
    for doc in documents:
        for snip in doc["snippets"]:
            sample_titles.append(f"[{doc['id']}] {snip['title']}")
            if len(sample_titles) >= 10:
                break
        if len(sample_titles) >= 10:
            break

    print("=== Emu8086 Help Index Conversion Summary ===")
    print(f"Output path          : {out_path}")
    print(f"Total docs parsed    : {len(documents)}")
    print(f"Total categories     : {len(category_counts)} -> {category_counts}")
    print(f"Total .asm snippets  : {total_snippets}")
    print(f"JSON file size       : {size_kb:.2f} KB ({out_path.stat().st_size} bytes)")
    print("Sample snippet titles:")
    for st in sample_titles:
        print(f"  - {st}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

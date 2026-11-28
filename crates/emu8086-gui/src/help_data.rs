//! Built-in emu8086 v4.08 Help & 8086 Reference catalog.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HelpCategory {
    All,
    Instructions,
    Interrupts,
    Tutorials,
    Directives,
    MemoryIo,
}

impl HelpCategory {
    pub fn tag(self) -> &'static str {
        match self {
            HelpCategory::All => "ALL",
            HelpCategory::Instructions => "INST",
            HelpCategory::Interrupts => "INT",
            HelpCategory::Tutorials => "TUT",
            HelpCategory::Directives => "DIR",
            HelpCategory::MemoryIo => "MEM",
        }
    }
}

pub struct HelpTopic {
    pub title: &'static str,
    pub category: HelpCategory,
    pub keywords: &'static str,
    pub body: &'static str,
    pub example: Option<&'static str>,
}

pub const HELP_TOPICS: &[HelpTopic] = &[
    HelpTopic {
        title: "1. Getting Started & 8086 Registers",
        category: HelpCategory::Tutorials,
        keywords: "tutorial registers ax bx cx dx si di bp sp cs ds es ss ip flags",
        body: "\
# 8086 CPU Architecture & Registers

The Intel 8086 is a 16-bit microprocessor with a 20-bit address bus (1 MB RAM).

## General Purpose Registers (16-bit / 8-bit)
  AX (AH:AL) - Accumulator (arithmetic, I/O, MUL/DIV)
  BX (BH:BL) - Base register (memory addressing [BX])
  CX (CH:CL) - Counter (LOOP, REP, shifts with CL)
  DX (DH:DL) - Data (port address in DX, 32-bit MUL/DIV)

## Pointer & Index Registers
  SI - Source Index       DI - Destination Index
  BP - Base Pointer       SP - Stack Pointer
  IP - Instruction Pointer (paired with CS as CS:IP)

## Segment Registers
  CS - Code Segment       DS - Data Segment
  SS - Stack Segment      ES - Extra Segment

Physical Address = (Segment * 16) + Offset  (e.g. 0700:0100 -> 07100h)",
        example: Some("org 100h\n\nmov ax, 1234h\nmov bx, 0056h\nadd ax, bx\n\nmov ah, 4Ch\nint 21h\n"),
    },
    HelpTopic {
        title: "2. Memory Addressing Modes",
        category: HelpCategory::Tutorials,
        keywords: "tutorial addressing mode brackets bx bp si di offset lea ptr",
        body: "\
# 8086 Memory Addressing Modes

Only four registers may appear inside memory brackets [ ... ]:
  Base registers:  BX, BP
  Index registers: SI, DI

## Valid Combinations
  [BX], [BP], [SI], [DI]
  [BX + SI], [BX + DI], [BP + SI], [BP + DI]
  Any of the above + displacement: [BX + 4], [SI + var]

## Default Segments
  [BP + ...] uses SS by default; all others use DS.
  Override explicitly: ES:[DI], CS:[BX], SS:[SI], DS:[BP].",
        example: Some("org 100h\n\nmov bx, offset table\nmov al, [bx]\nmov ah, [bx+1]\nmov byte ptr [bx+2], 99h\nhlt\n\ntable db 11h, 22h, 00h\n"),
    },
    HelpTopic {
        title: "3. Variables, Arrays & DUP",
        category: HelpCategory::Tutorials,
        keywords: "tutorial variables arrays db dw dd dup offset",
        body: "\
# Defining Data in 8086 Assembly

## Data Directives
  DB - Define Byte (8-bit, or ASCII string)
  DW - Define Word (16-bit, little-endian)
  DD - Define Double Word (32-bit)

## Arrays & DUP
  arr   db 10, 20, 30, 40
  buf   db 32 dup(0)
  msg   db 'Hello!', 0Dh, 0Ah, '$'",
        example: Some("org 100h\n\nmov cx, 4\nmov si, offset nums\nmov ax, 0\nsum_loop:\n    add al, [si]\n    inc si\n    loop sum_loop\nhlt\n\nnums db 10, 20, 30, 40\n"),
    },
    HelpTopic {
        title: "4. Stack, Procedures & Recursion",
        category: HelpCategory::Tutorials,
        keywords: "tutorial stack push pop call ret proc endp sp bp",
        body: "\
# The 8086 Stack & Procedures

The stack lives in SS:SP and grows DOWNWARD (toward lower addresses).
  PUSH src  ->  SP = SP - 2;  [SS:SP] = src
  POP  dst  ->  dst = [SS:SP];  SP = SP + 2
  CALL lbl  ->  pushes return IP, jumps to lbl
  RET       ->  pops IP and resumes after CALL",
        example: Some("org 100h\n\nmov ax, 5\ncall double_ax\nhlt\n\ndouble_ax proc\n    push bx\n    mov bx, ax\n    add ax, bx\n    pop bx\n    ret\ndouble_ax endp\n"),
    },
    HelpTopic {
        title: "MOV / XCHG / LEA - Data Transfer",
        category: HelpCategory::Instructions,
        keywords: "mov xchg lea data transfer copy swap address",
        body: "\
# Data Transfer Instructions

## MOV dst, src
  Copies src to dst. Flags affected: NONE.
  Valid: reg<-reg, reg<-mem, mem<-reg, reg<-imm, mem<-imm, seg<-reg16/mem16.

## XCHG op1, op2
  Exchanges values of op1 and op2. Flags: NONE.

## LEA reg16, mem
  Loads the 16-bit effective address (offset) of mem into reg16.",
        example: Some("org 100h\nmov ax, 1111h\nmov bx, 2222h\nxchg ax, bx\nlea dx, msg\nhlt\nmsg db 'OK$'\n"),
    },
    HelpTopic {
        title: "ADD / ADC / SUB / SBB / INC / DEC / NEG",
        category: HelpCategory::Instructions,
        keywords: "add adc sub sbb inc dec neg arithmetic carry borrow",
        body: "\
# Basic Arithmetic Instructions

## ADD / ADC / SUB / SBB
  ADD dst, src : dst = dst + src
  ADC dst, src : dst = dst + src + CF
  SUB dst, src : dst = dst - src
  SBB dst, src : dst = dst - src - CF
  Flags: CF, ZF, SF, OF, PF, AF.

## INC / DEC / NEG
  INC / DEC do NOT modify CF!
  NEG computes two's complement (0 - dst).",
        example: Some("org 100h\nmov ax, 0FFFFh\nadd ax, 2\nmov bx, 10\nadc bx, 0\nneg bx\nhlt\n"),
    },
    HelpTopic {
        title: "MUL / IMUL / DIV / IDIV - Multiply & Divide",
        category: HelpCategory::Instructions,
        keywords: "mul imul div idiv multiply divide remainder overflow cbw cwd",
        body: "\
# Multiplication & Division

## MUL (unsigned) / IMUL (signed)
  8-bit  src:  AX    = AL * src
  16-bit src:  DX:AX = AX * src

## DIV (unsigned) / IDIV (signed)
  8-bit  src:  AL = AX / src,    AH = AX % src
  16-bit src:  AX = DX:AX / src, DX = DX:AX % src
  Clear DX (xor dx, dx) before unsigned 16-bit DIV, or CWD before IDIV.",
        example: Some("org 100h\nmov ax, 100\nmov bl, 7\ndiv bl\nmov ax, 1000\nxor dx, dx\nmov cx, 30\ndiv cx\nhlt\n"),
    },
    HelpTopic {
        title: "CMP & Conditional Jumps (JE, JNE, JG, JL, JA, JB)",
        category: HelpCategory::Instructions,
        keywords: "cmp jmp je jz jne jnz jg jge jl jle ja jae jb jbe jc jnc js jo branch",
        body: "\
# Comparison & Branching

## CMP op1, op2
  Computes (op1 - op2) and sets flags without modifying op1.

## Jumps
  Equality: JE/JZ (ZF=1), JNE/JNZ (ZF=0)
  Unsigned: JA, JAE, JB, JBE (uses CF & ZF)
  Signed:   JG, JGE, JL, JLE (uses SF, OF & ZF)",
        example: Some("org 100h\nmov ax, 15\ncmp ax, 10\njg is_greater\nmov bx, 0\njmp done\nis_greater:\nmov bx, 1\ndone:\nhlt\n"),
    },
    HelpTopic {
        title: "AND / OR / XOR / NOT / TEST & Shifts",
        category: HelpCategory::Instructions,
        keywords: "and or xor not test shl shr sal sar rol ror rcl rcr bitwise shift rotate",
        body: "\
# Bitwise Logic, Shifts & Rotates

## Logic
  AND dst, src  - mask bits        OR dst, src  - set bits
  XOR dst, src  - toggle bits      NOT dst      - invert bits
  TEST op1, op2 - AND setting flags without modifying op1

## Shifts & Rotates
  SHL/SAL - shift left (* 2^n)     SHR - logical right (/ 2^n unsigned)
  SAR     - arithmetic right       ROL/ROR/RCL/RCR - rotate bits",
        example: Some("org 100h\nmov ax, 0003h\nshl ax, 1\nmov cl, 2\nshl ax, cl\nsar ax, 1\nhlt\n"),
    },
    HelpTopic {
        title: "LOOP / String Ops (MOVSB / STOSB / REP)",
        category: HelpCategory::Instructions,
        keywords: "loop loope loopne jcxz rep repe repne movsb lodsb stosb cmpsb scasb cld std",
        body: "\
# Loops & String Instructions

## LOOP label
  Decrements CX; jumps to label if CX != 0. Guard CX=0 with JCXZ.

## String Ops (DS:SI -> ES:DI, CLD=inc / STD=dec)
  MOVSB/MOVSW, LODSB/LODSW, STOSB/STOSW, CMPSB, SCASB
  Prefixes: REP, REPE/REPZ, REPNE/REPNZ",
        example: Some("org 100h\ncld\nmov si, offset src\nmov di, offset dst\nmov cx, 5\nrep movsb\nmov ah, 09h\nmov dx, offset dst\nint 21h\nhlt\nsrc db 'HELLO$'\ndst db 6 dup('$')\n"),
    },
    HelpTopic {
        title: "INT 21h - DOS Services (Console, Strings, Exit, Files)",
        category: HelpCategory::Interrupts,
        keywords: "int 21h dos print string ah 09h 01h 02h 0ah 4ch file open read write memory",
        body: "\
# INT 21h - MS-DOS System Calls

  AH = 01h : Read char with echo -> AL
  AH = 02h : Print char in DL
  AH = 07h : Read char without echo -> AL
  AH = 09h : Print '$'-terminated string at DS:DX (2000-byte parity check)
  AH = 0Ah : Buffered line input at DS:DX
  AH = 2Ah / 2Ch : Get Date / Get Time
  AH = 3Ch / 3Dh / 3Eh / 3Fh / 40h : File Create / Open / Close / Read / Write
  AH = 48h / 49h / 4Ah : DOS Memory Allocate / Free / Resize
  AH = 4Ch : Terminate program (exit code AL)",
        example: Some("org 100h\n\nmov ah, 09h\nmov dx, offset hello\nint 21h\n\nmov ah, 4Ch\nmov al, 0\nint 21h\n\nhello db 'INT 21h / AH=09h works!$'\n"),
    },
    HelpTopic {
        title: "INT 10h - BIOS Video (Text & VGA Mode 13h)",
        category: HelpCategory::Interrupts,
        keywords: "int 10h bios video screen cursor teletype pixel vga mode 13h 03h 0eh 09h 0ch",
        body: "\
# INT 10h - BIOS Video Interrupt

  AH = 00h, AL = 03h : 80x25 16-color text mode (B800:0000)
  AH = 00h, AL = 13h : 320x200 256-color VGA graphics (A000:0000)
  AH = 02h : Set cursor (BH=page, DH=row, DL=col)
  AH = 09h : Write char & attr (AL=char, BL=color, CX=count)
  AH = 0Eh : Teletype print char AL
  AH = 0Ch : Put pixel (AL=color, CX=x, DX=y)",
        example: Some("org 100h\n\nmov ah, 0Eh\nmov al, 'H'\nint 10h\nmov al, 'i'\nint 10h\nhlt\n"),
    },
    HelpTopic {
        title: "INT 16h / 1Ah / 33h / 17h / 19h - Keyboard, Clock, Mouse",
        category: HelpCategory::Interrupts,
        keywords: "int 16h 1ah 33h 17h 19h keyboard key clock mouse printer reboot",
        body: "\
# Keyboard, Timer, Mouse & Printer Interrupts

  INT 16h / AH=00h : Wait for key -> AL=ASCII, AH=scan code
  INT 16h / AH=01h : Check key buffer -> ZF=0 if ready
  INT 1Ah / AH=00h : System clock ticks -> CX:DX
  INT 33h / AX=0000h, 0003h : Mouse reset / get position
  INT 17h / AH=00h : Parallel printer output
  INT 19h          : System reboot",
        example: None,
    },
    HelpTopic {
        title: "Directives & Templates (COM / EXE / BIN / BOOT)",
        category: HelpCategory::Directives,
        keywords: "directive org 100h make_com make_exe make_bin make_boot equ proc macro include",
        body: "\
# Output Formats & Assembler Directives

  COM  : org 100h (single 64 KB segment, starts at 0700:0100)
  EXE  : data segment ... ends / code segment ... ends / end start
  BIN  : #make_bin# with optional #LOAD_SEGMENT=...#
  BOOT : #make_boot# + org 7C00h (512-byte boot sector)

  EQU  : compile-time constant (MAX EQU 32)
  PROC/ENDP, MACRO/ENDM, INCLUDE 'emu8086.inc', NAME \"prog\"",
        example: None,
    },
    HelpTopic {
        title: "1 MB Memory Map & Virtual Device I/O Ports",
        category: HelpCategory::MemoryIo,
        keywords: "memory map ivt bda vga cga bios io ports led 199 traffic 4 stepper 7 thermometer 125 127 robot 9 printer 130",
        body: "\
# 8086 1 MB Real-Mode Memory Map

  0000:0000 - 0000:03FF  IVT (Interrupt Vector Table)
  0040:0000 - 0040:00FF  BDA (BIOS Data Area)
  0700:0100 - 0700:FFFF  Default .COM Program & Stack
  A000:0000 - A000:FFFF  VGA Mode 13h Framebuffer (320x200)
  B800:0000 - B800:7FFF  Color Text Video RAM (80x25)
  F000:0000 - FFFF:000F  ROM BIOS

# Virtual Device I/O Ports (IN / OUT)
  Port 199        : LED Display (16-bit signed)
  Port 4          : Traffic Lights (16-bit bitmask)
  Port 7          : Stepper Motor phase
  Port 125 / 127  : Thermometer sensor / Heater control
  Port 9 / 10 / 11: Robot command / data / status
  Port 130        : Printer ASCII output",
        example: Some("org 100h\n\nmov ax, 408\nout 199, ax\nmov ax, 0249h\nout 4, ax\nhlt\n"),
    },
];

pub fn filter_help_topics(category: HelpCategory, query: &str) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    HELP_TOPICS
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            if category != HelpCategory::All && t.category != category {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            t.title.to_ascii_lowercase().contains(&q)
                || t.keywords.to_ascii_lowercase().contains(&q)
                || t.body.to_ascii_lowercase().contains(&q)
        })
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{filter_help_topics, HelpCategory, HELP_TOPICS};

    #[test]
    fn filters_help_by_category_and_query() {
        assert_eq!(filter_help_topics(HelpCategory::All, "").len(), HELP_TOPICS.len());
        let int21 = filter_help_topics(HelpCategory::Interrupts, "21h");
        assert!(!int21.is_empty());
        assert!(HELP_TOPICS[int21[0]].title.contains("INT 21h"));
    }
}

import { describe, it, expect } from 'vitest';
import { assemble } from '../src/core/assembler';
import { Cpu8086, disassembleOne, executeDebugCommand } from '../src/core/cpu';
import { PortBus, DeviceManager } from '../src/devices';
import { ASM_EXAMPLES } from '../src/data/examples';
import { FLAG_MASKS } from '../src/core/types';

function toHexBytes(arr: Uint8Array | number[]): string {
  return Array.from(arr)
    .map((b) => (b & 0xff).toString(16).toUpperCase().padStart(2, '0'))
    .join(' ');
}

describe('Bit-for-Bit Parity against Real emu8086.exe v4.08', () => {
  it('matches real emu8086.exe v4.08 byte-for-byte on comprehensive COM instruction suite (76 bytes)', () => {
    const src = `org 100h
    mov ax, 1234h
    mov bl, 5
    mov cx, ax
    add al, 10
    add ax, 1000h
    add bx, 5
    add bx, 200
    add bx, -1
    sub cx, dx
    cmp al, 0
    xor dx, dx
    and si, 0ffh
    or di, 1
    inc ax
    dec bx
    inc cl
    xchg ax, bx
    xchg bx, cx
    lea dx, msg
    lea si, [bx+di+4]
    shl al, 4
    ror bx, 2
    push 1234h
    push ax
    pop cx
    int 3
    int 21h
    ret
msg db "Hi!$", 0
num dw 1234h
`;
    // Exact 76 bytes captured verbatim from real Bottles emu8086.exe v4.08 (`/a`)
    const goldenHex = [
      'B8 34 12',                   // mov ax, 1234h
      'B3 05',                      // mov bl, 5
      '8B C8',                      // mov cx, ax
      '04 0A',                      // add al, 10
      '05 00 10',                   // add ax, 1000h
      '83 C3 05',                   // add bx, 5
      '81 C3 C8 00',                // add bx, 200
      '83 C3 FF',                   // add bx, -1
      '2B CA',                      // sub cx, dx
      '3C 00',                      // cmp al, 0
      '33 D2',                      // xor dx, dx
      '81 E6 FF 00',                // and si, 0ffh
      '83 CF 01',                   // or di, 1
      '40',                         // inc ax
      '4B',                         // dec bx
      'FE C1',                      // inc cl
      '93',                         // xchg ax, bx
      '87 D9',                      // xchg bx, cx
      'BA 45 01',                   // lea dx, msg -> mov dx, 0145h
      '8D 71 04',                   // lea si, [bx+di+4]
      'D0 E0 D0 E0 D0 E0 D0 E0',    // shl al, 4 (unrolled 4x)
      'D1 CB D1 CB',                // ror bx, 2 (unrolled 2x)
      '68 34 12',                   // push 1234h
      '50',                         // push ax
      '59',                         // pop cx
      'CC',                         // int 3
      'CD 21',                      // int 21h
      'C3',                         // ret
      '48 69 21 24 00',             // msg db "Hi!$", 0
      '34 12',                      // num dw 1234h
    ].join(' ');

    const res = assemble(src);
    expect(res.errors).toEqual([]);
    expect(res.ok).toBe(true);
    expect(res.format).toBe('com');
    expect(res.binary.length).toBe(76);
    expect(toHexBytes(res.binary)).toBe(goldenHex);
  });

  it('matches real emu8086.exe v4.08 on addressing modes, b./w., overrides, REP, jumps, MUL/DIV/IDIV', () => {
    const src = `org 100h
top:
    mov al, [bx]
    mov al, [bx+si]
    mov ax, [bp]
    mov ax, [bp+4]
    mov [di+100h], cx
    mov byte ptr [bx], 5
    mov word ptr [si], 1234h
    mov b.[bx], 7
    mov w.[di], 5
    mov es:[di], al
    cs: mov al, [si]
    push offset top
    push offset far_var
    call sub1
    jz top
    jne fwd
    loop top
    jcxz fwd
    rep movsb
    repe cmpsb
    repne scasb
    mul bl
    imul bx
    div cx
    idiv byte ptr [bx]
    neg ax
    not bl
    test al, 80h
    test bx, 0ffh
    in al, 7
    in ax, dx
    out 199, ax
    out dx, al
    pusha
    popa
    xlatb
    ret
sub1 proc near
    ret 2
sub1 endp
fwd:
    jmp short top
    jmp top
    db 140 dup(90h)
far_var db 42
`;
    const res = assemble(src);
    expect(res.errors).toEqual([]);
    expect(res.ok).toBe(true);
    expect(res.binary.length).toBe(233);
    // Verify prefix bytes up to IN AL, 7 (first 77 bytes captured verbatim from real emu8086.exe)
    const expectedFirst77 = [
      '8A 07',          // mov al, [bx]
      '8A 00',          // mov al, [bx+si]
      '8B 46 00',       // mov ax, [bp]
      '8B 46 04',       // mov ax, [bp+4]
      '89 8D 00 01',    // mov [di+100h], cx
      'C6 07 05',       // mov byte ptr [bx], 5
      'C7 04 34 12',    // mov word ptr [si], 1234h
      'C6 07 07',       // mov b.[bx], 7
      'C7 05 05 00',    // mov w.[di], 5
      '26 88 05',       // mov es:[di], al
      '2E 8A 04',       // cs: mov al, [si]
      '68 00 01',       // push offset top
      '68 E8 01',       // push offset far_var
      'E8 2A 00',       // call sub1
      '74 D3',          // jz top
      '75 29',          // jne fwd
      'E2 CF',          // loop top
      'E3 25',          // jcxz fwd
      'F3 A4',          // rep movsb
      'F3 A6',          // repe cmpsb
      'F2 AE',          // repne scasb
      'F6 E3',          // mul bl
      'F7 EB',          // imul bx
      'F7 F1',          // div cx
      'F6 3F',          // idiv byte ptr [bx]
      'F7 D8',          // neg ax
      'F6 D3',          // not bl
      'A8 80',          // test al, 80h
      'F7 C3 FF 00',    // test bx, 0ffh
      'E4 07',          // in al, 7
    ].join(' ');
    expect(toHexBytes(res.binary.slice(0, 77))).toBe(expectedFirst77);
  });

  it('executes Hello World COM, captures INT 21h/09h screen output, and supports Step-Back undo', () => {
    const hello = ASM_EXAMPLES.find((e) => e.id === 'hello_world')!;
    const res = assemble(hello.code);
    expect(res.ok).toBe(true);

    const bus = new PortBus();
    const cpu = new Cpu8086(bus);
    cpu.loadProgram(res);

    // Step 1: mov dx, offset msg
    const s1 = cpu.step();
    expect(s1.executed?.mnemonic.toLowerCase()).toBe('mov');
    const dxAfterStep1 = cpu.regs.dx;
    expect(dxAfterStep1).toBeGreaterThan(0x100);

    // Step Back should restore DX to 0 and IP to 0x100!
    expect(cpu.canStepBack).toBe(true);
    expect(cpu.stepBack()).toBe(true);
    expect(cpu.regs.dx).toBe(0);
    expect(cpu.regs.ip).toBe(0x100);

    // Run to completion
    const run = cpu.runBatch(500);
    expect(run.status).toBe('halted');
    expect(cpu.screen.stdoutLog).toContain('Hello from emu8086 Replica!');
  });

  it('executes Multi-Segment EXE with MZ header, segment relocations, and array sum = 150', () => {
    const exeEx = ASM_EXAMPLES.find((e) => e.id === 'exe_multi_segment')!;
    const res = assemble(exeEx.code);
    expect(res.ok).toBe(true);
    expect(res.format).toBe('exe');
    // MZ magic header
    expect(res.binary[0]).toBe(0x4d); // 'M'
    expect(res.binary[1]).toBe(0x5a); // 'Z'

    const bus = new PortBus();
    const cpu = new Cpu8086(bus);
    cpu.loadProgram(res);
    const run = cpu.runBatch(1000);
    expect(run.status).toBe('halted');
    expect(cpu.regs.ax).toBe(0x4c00);
    expect(cpu.screen.stdoutLog).toContain('Multi-segment EXE running!');

    const totalSym = res.symbols.find((s) => s.name.toUpperCase() === 'TOTAL');
    expect(totalSym).toBeDefined();
    expect(cpu.readWord(cpu.regs.ds, totalSym!.offset)).toBe(150);
  });

  it('assembles and runs INCLUDE emu8086.inc interactive calculator (PRINTN, SCAN_NUM, PRINT_NUM)', () => {
    const calc = ASM_EXAMPLES.find((e) => e.id === 'emu8086_inc_demo')!;
    const res = assemble(calc.code);
    expect(res.errors).toEqual([]);
    expect(res.ok).toBe(true);

    const bus = new PortBus();
    const cpu = new Cpu8086(bus);
    cpu.loadProgram(res);
    cpu.pushString('-15\r42\r');
    const run = cpu.runBatch(50000);
    expect(run.status).toBe('halted');
    expect(cpu.screen.stdoutLog).toContain('Sum = 27');
  });

  it('computes exact 8086 ALU flags (CF, OF, SF, ZF, PF, AF) and supports BLM325 signed bubble sort', () => {
    const sortEx = ASM_EXAMPLES.find((e) => e.id === 'blm325_bubble_sort')!;
    const res = assemble(sortEx.code);
    expect(res.ok).toBe(true);

    const bus = new PortBus();
    const cpu = new Cpu8086(bus);
    cpu.loadProgram(res);
    const run = cpu.runBatch(5000);
    expect(run.status).toBe('halted');

    const arrSym = res.symbols.find((s) => s.name.toUpperCase() === 'ARR')!;
    const sorted: number[] = [];
    for (let i = 0; i < 8; i++) {
      const b = cpu.readByte(cpu.regs.ds, arrSym.offset + i);
      sorted.push(b >= 128 ? b - 256 : b);
    }
    expect(sorted).toEqual([-18, -5, -1, 0, 7, 12, 25, 42]);

    // Also test signed overflow flag on 7Fh + 01h = 80h -> OF=1, SF=1, AF=1, CF=0
    const flagRes = assemble(`org 100h\nmov al, 7fh\nadd al, 1\nhlt\n`);
    expect(flagRes.ok).toBe(true);
    cpu.loadProgram(flagRes);
    cpu.runBatch(10);
    expect(cpu.regs.ax & 0xff).toBe(0x80);
    expect((cpu.regs.flags & FLAG_MASKS.OF) !== 0).toBe(true);
    expect((cpu.regs.flags & FLAG_MASKS.SF) !== 0).toBe(true);
    expect((cpu.regs.flags & FLAG_MASKS.AF) !== 0).toBe(true);
    expect((cpu.regs.flags & FLAG_MASKS.CF) !== 0).toBe(false);
  });

  it('runs VGA Mode 13h graphics demo and populates A000:0000 pixels', () => {
    const vgaEx = ASM_EXAMPLES.find((e) => e.id === 'vga_mode13h')!;
    const res = assemble(vgaEx.code);
    expect(res.ok).toBe(true);

    const bus = new PortBus();
    const cpu = new Cpu8086(bus);
    cpu.loadProgram(res);
    const run = cpu.runBatch(700000);
    expect(run.status).toBe('halted');
    expect(cpu.screen.mode).toBe(0x13);
    expect(cpu.ram[0xa0000]).toBe((0 + 200) >> 2);
    expect(cpu.ram[0xa0000 + 319]).toBe((319 + 200) >> 2);
  });

  it('auto-detects #start= virtual devices and executes LED + Printer programs end-to-end', () => {
    const ledEx = ASM_EXAMPLES.find((e) => e.id === 'led_counter')!;
    const ledRes = assemble(ledEx.code);
    expect(ledRes.ok).toBe(true);
    expect(ledRes.startDevices).toContain('led_display');

    const bus = new PortBus();
    const mgr = new DeviceManager(bus);
    mgr.enable('led_display');
    const cpu = new Cpu8086(bus);
    cpu.loadProgram(ledRes);
    cpu.runBatch(1000);
    mgr.tickAllOnce();
    expect(mgr.ledDisplay.value).toBe(25);

    // Printer handshake E2E
    const prnEx = ASM_EXAMPLES.find((e) => e.id === 'printer_demo')!;
    const prnRes = assemble(prnEx.code);
    expect(prnRes.ok).toBe(true);
    expect(prnRes.startDevices).toContain('printer');
    mgr.enable('printer');
    cpu.loadProgram(prnRes);
    for (let i = 0; i < 2000 && cpu.status !== 'halted'; i++) {
      cpu.step();
      if (i % 5 === 0) mgr.tickAllOnce();
    }
    expect(cpu.status).toBe('halted');
    expect(mgr.printer.text).toContain('EMU8086 VIRTUAL PRINTER TEST');
  });

  it('supports emu8086 Debug CLI commands (r, d, o, i) and BIOS_ROM hypercall disassembly', () => {
    const bus = new PortBus();
    const cpu = new Cpu8086(bus);
    const res = assemble(`org 100h\nmov ax, 1234h\nhlt\n`);
    cpu.loadProgram(res);

    const rOut = executeDebugCommand(cpu, 'r');
    expect(rOut).toContain('AX=');

    executeDebugCommand(cpu, 'o 6E 5A');
    const iOut = executeDebugCommand(cpu, 'i 6E');
    expect(iOut.toUpperCase()).toContain('5A');

    // Disassemble BIOS INT 21h stub at F400:0200 -> FF FF CD 21
    const biosIns = disassembleOne(cpu.ram, 0xf400, 0x0200);
    expect(biosIns.text.toUpperCase()).toContain('BIOS');
    expect(biosIns.length).toBe(4);
  });

  it('matches real Bottles emu8086.exe MyBuild binaries (hi-world.com_ 97B & test_seg.exe_ 800B MZ+checksum) 100% bit-for-bit', async () => {
    const fs = await import('node:fs');
    const dir = '/home/emir/.var/app/com.usebottles.bottles/data/bottles/bottles/Emu8086/drive_c/emu8086/MyBuild';
    if (!fs.existsSync(`${dir}/hi-world.com_`)) return;

    for (const [asmName, binName] of [
      ['hi-world.com_.~asm', 'hi-world.com_'],
      ['test_seg.exe_.~asm', 'test_seg.exe_'],
    ]) {
      const src = fs.readFileSync(`${dir}/${asmName}`, 'utf8');
      const realBin = new Uint8Array(fs.readFileSync(`${dir}/${binName}`));
      const res = assemble(src);
      expect(res.ok).toBe(true);
      expect(res.binary.length).toBe(realBin.length);
      expect(toHexBytes(res.binary)).toBe(toHexBytes(realBin));
    }
  });

  it('supports out-of-range JCXZ 7-byte widening, OFFSET sym[disp], DD 16-bit MOV, named ENDM, underscore literals, and DoS bounds', () => {
    const src = `
      ORG 100h
      NL EQU 0Dh, 0Ah, '$'
      MASK_VAL EQU 0000_0110b
      PUTC MACRO ch
        MOV AL, ch
      PUTC ENDM
      .data
      msg DB "Hi", NL
      dw_var DD 12345678h
      .code
      MOV DX, OFFSET msg[2]
      MOV W. msg, AL
      MOV W. msg, AX
      MOV AX, dw_var
      MOV DX, [dw_var+2]
      MOV BL, MASK_VAL
      JCXZ far_lbl
      DB 140 DUP(90h)
    far_lbl:
      PUTC 'Z'
      ALIGN 10000h
      RET
    `;
    const res = assemble(src);
    expect(res.errors).toEqual([]);
    expect(res.ok).toBe(true);
    expect(res.format).toBe('com');
    expect(toHexBytes(res.binary.slice(0, 2))).toBe('EB 09');
    expect(toHexBytes(res.binary)).toContain('0B C9 75 03 E9');

    // Unbounded DUP and deep recursion must fail cleanly without throwing/OOM
    const dupRes = assemble('org 100h\ndb 40000000h dup(0)\n');
    expect(dupRes.ok).toBe(false);
    const deepRes = assemble(`org 100h\ndb ${'-'.repeat(500)}1\n`);
    expect(deepRes.ok).toBe(false);
  });
});

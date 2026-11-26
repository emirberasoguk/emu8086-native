import { DecodedInstruction, hex2, hex4, physAddr } from '../types';

const REG8 = ['al', 'cl', 'dl', 'bl', 'ah', 'ch', 'dh', 'bh'] as const;
const REG16 = ['ax', 'cx', 'dx', 'bx', 'sp', 'bp', 'si', 'di'] as const;
const SREG = ['es', 'cs', 'ss', 'ds'] as const;
const RM16_BASE = ['bx+si', 'bx+di', 'bp+si', 'bp+di', 'si', 'di', 'bp', 'bx'] as const;
const ALU_OPS = ['add', 'or', 'adc', 'sbb', 'and', 'sub', 'xor', 'cmp'] as const;
const SHIFT_OPS = ['rol', 'ror', 'rcl', 'rcr', 'shl', 'shr', 'sal', 'sar'] as const;
const JCC_OPS = [
  'jo', 'jno', 'jb', 'jnb', 'jz', 'jnz', 'jbe', 'ja',
  'js', 'jns', 'jp', 'jnp', 'jl', 'jge', 'jle', 'jg',
] as const;

function fmtHex8(v: number): string {
  return `${hex2(v)}h`;
}

function fmtHex16(v: number): string {
  return `${hex4(v)}h`;
}

function sign8(v: number): number {
  const b = v & 0xff;
  return b >= 0x80 ? b - 0x100 : b;
}

function sign16(v: number): number {
  const w = v & 0xffff;
  return w >= 0x8000 ? w - 0x10000 : w;
}

interface Reader {
  seg: number;
  startOff: number;
  curOff: number;
  bytes: number[];
  read8(): number;
  read16(): number;
  peek8(delta?: number): number;
}

function createReader(ram: Uint8Array, seg: number, off: number): Reader {
  const r: Reader = {
    seg: seg & 0xffff,
    startOff: off & 0xffff,
    curOff: off & 0xffff,
    bytes: [],
    read8(): number {
      const b = ram[physAddr(this.seg, this.curOff)];
      this.bytes.push(b);
      this.curOff = (this.curOff + 1) & 0xffff;
      return b;
    },
    read16(): number {
      const lo = this.read8();
      const hi = this.read8();
      return lo | (hi << 8);
    },
    peek8(delta = 0): number {
      return ram[physAddr(this.seg, (this.curOff + delta) & 0xffff)];
    },
  };
  return r;
}

interface ModRmResult {
  mod: number;
  reg: number;
  rm: number;
  isMem: boolean;
  text: string;
}

function decodeModRm(
  reader: Reader,
  isWord: boolean,
  segOverride: string | null,
  sizePrefix: '' | 'byte ptr ' | 'word ptr ' | 'dword ptr ' = '',
): ModRmResult {
  const modrm = reader.read8();
  const mod = (modrm >> 6) & 3;
  const reg = (modrm >> 3) & 7;
  const rm = modrm & 7;

  if (mod === 3) {
    return {
      mod,
      reg,
      rm,
      isMem: false,
      text: isWord ? REG16[rm] : REG8[rm],
    };
  }

  const seg = segOverride ? `${segOverride}:` : '';
  let expr = '';

  if (mod === 0 && rm === 6) {
    const disp16 = reader.read16();
    expr = `[${fmtHex16(disp16)}]`;
  } else {
    const base = RM16_BASE[rm];
    if (mod === 0) {
      expr = `[${base}]`;
    } else if (mod === 1) {
      const d = sign8(reader.read8());
      if (d > 0) expr = `[${base}+${fmtHex8(d)}]`;
      else if (d < 0) expr = `[${base}-${fmtHex8(-d)}]`;
      else expr = `[${base}]`;
    } else {
      const d16 = reader.read16();
      expr = `[${base}+${fmtHex16(d16)}]`;
    }
  }

  return {
    mod,
    reg,
    rm,
    isMem: true,
    text: `${sizePrefix}${seg}${expr}`,
  };
}

export function disassembleOne(ram: Uint8Array, seg: number, off: number): DecodedInstruction {
  const s = seg & 0xffff;
  const o = off & 0xffff;
  const pAddr = physAddr(s, o);
  const reader = createReader(ram, s, o);

  // Recognize emu8086 BIOS hypercall: FF FF CD <int>
  if (
    reader.peek8(0) === 0xff &&
    reader.peek8(1) === 0xff &&
    reader.peek8(2) === 0xcd
  ) {
    reader.read8();
    reader.read8();
    reader.read8();
    const intNum = reader.read8();
    const operands = `DI ${fmtHex8(intNum)}`;
    return {
      physAddr: pAddr,
      segment: s,
      offset: o,
      length: 4,
      bytes: reader.bytes,
      mnemonic: 'BIOS',
      operands,
      text: `BIOS ${operands}`,
      isCall: false,
      isInt: true,
      isHlt: false,
      isRet: false,
    };
  }

  // Parse prefixes (bounded so pathological repeated prefixes can't hang)
  let segOverride: string | null = null;
  let repPrefix: 'rep' | 'repne' | null = null;
  let lockPrefix = false;

  for (let i = 0; i < 6; i++) {
    const b = reader.peek8(0);
    if (b === 0x26) { segOverride = 'es'; reader.read8(); }
    else if (b === 0x2e) { segOverride = 'cs'; reader.read8(); }
    else if (b === 0x36) { segOverride = 'ss'; reader.read8(); }
    else if (b === 0x3e) { segOverride = 'ds'; reader.read8(); }
    else if (b === 0xf0) { lockPrefix = true; reader.read8(); }
    else if (b === 0xf2) { repPrefix = 'repne'; reader.read8(); }
    else if (b === 0xf3) { repPrefix = 'rep'; reader.read8(); }
    else break;
  }

  const op = reader.read8();
  let mnemonic = '';
  let operands = '';
  let isCall = false;
  let isInt = false;
  let isHlt = false;
  let isRet = false;

  const rel8Target = (): string => {
    const rel = sign8(reader.read8());
    const target = (reader.curOff + rel) & 0xffff;
    return fmtHex16(target);
  };

  const rel16Target = (): string => {
    const rel = sign16(reader.read16());
    const target = (reader.curOff + rel) & 0xffff;
    return fmtHex16(target);
  };

  // Standard ALU 00..3F
  if ((op & 0xc4) === 0x00 && (op & 7) < 6) {
    const aluOp = ALU_OPS[(op >> 3) & 7];
    const mode = op & 7;
    mnemonic = aluOp;
    if (mode === 0) {
      const m = decodeModRm(reader, false, segOverride);
      operands = `${m.text}, ${REG8[m.reg]}`;
    } else if (mode === 1) {
      const m = decodeModRm(reader, true, segOverride);
      operands = `${m.text}, ${REG16[m.reg]}`;
    } else if (mode === 2) {
      const m = decodeModRm(reader, false, segOverride);
      operands = `${REG8[m.reg]}, ${m.text}`;
    } else if (mode === 3) {
      const m = decodeModRm(reader, true, segOverride);
      operands = `${REG16[m.reg]}, ${m.text}`;
    } else if (mode === 4) {
      operands = `al, ${fmtHex8(reader.read8())}`;
    } else {
      operands = `ax, ${fmtHex16(reader.read16())}`;
    }
  } else if (op >= 0x40 && op <= 0x47) {
    mnemonic = 'inc';
    operands = REG16[op & 7];
  } else if (op >= 0x48 && op <= 0x4f) {
    mnemonic = 'dec';
    operands = REG16[op & 7];
  } else if (op >= 0x50 && op <= 0x57) {
    mnemonic = 'push';
    operands = REG16[op & 7];
  } else if (op >= 0x58 && op <= 0x5f) {
    mnemonic = 'pop';
    operands = REG16[op & 7];
  } else if (op >= 0x70 && op <= 0x7f) {
    mnemonic = JCC_OPS[op & 0x0f];
    operands = rel8Target();
  } else if (op >= 0x91 && op <= 0x97) {
    mnemonic = 'xchg';
    operands = `ax, ${REG16[op & 7]}`;
  } else if (op >= 0xb0 && op <= 0xb7) {
    mnemonic = 'mov';
    operands = `${REG8[op & 7]}, ${fmtHex8(reader.read8())}`;
  } else if (op >= 0xb8 && op <= 0xbf) {
    mnemonic = 'mov';
    operands = `${REG16[op & 7]}, ${fmtHex16(reader.read16())}`;
  } else if (op >= 0xd8 && op <= 0xdf) {
    const m = decodeModRm(reader, true, segOverride);
    const escCode = ((op - 0xd8) << 3) | m.reg;
    mnemonic = 'esc';
    operands = `${fmtHex8(escCode)}, ${m.text}`;
  } else {
    switch (op) {
      case 0x06: mnemonic = 'push'; operands = 'es'; break;
      case 0x07: mnemonic = 'pop'; operands = 'es'; break;
      case 0x0e: mnemonic = 'push'; operands = 'cs'; break;
      case 0x0f: mnemonic = 'pop'; operands = 'cs'; break;
      case 0x16: mnemonic = 'push'; operands = 'ss'; break;
      case 0x17: mnemonic = 'pop'; operands = 'ss'; break;
      case 0x1e: mnemonic = 'push'; operands = 'ds'; break;
      case 0x1f: mnemonic = 'pop'; operands = 'ds'; break;
      case 0x27: mnemonic = 'daa'; break;
      case 0x2f: mnemonic = 'das'; break;
      case 0x37: mnemonic = 'aaa'; break;
      case 0x3f: mnemonic = 'aas'; break;

      // 80186 instructions
      case 0x60: mnemonic = 'pusha'; break;
      case 0x61: mnemonic = 'popa'; break;
      case 0x62: {
        const m = decodeModRm(reader, true, segOverride);
        mnemonic = 'bound';
        operands = `${REG16[m.reg]}, ${m.text}`;
        break;
      }
      case 0x68:
        mnemonic = 'push';
        operands = fmtHex16(reader.read16());
        break;
      case 0x69: {
        const m = decodeModRm(reader, true, segOverride);
        const imm = reader.read16();
        mnemonic = 'imul';
        operands = `${REG16[m.reg]}, ${m.text}, ${fmtHex16(imm)}`;
        break;
      }
      case 0x6a: {
        const imm = sign8(reader.read8()) & 0xffff;
        mnemonic = 'push';
        operands = imm < 0x80 ? fmtHex8(imm) : fmtHex16(imm);
        break;
      }
      case 0x6b: {
        const m = decodeModRm(reader, true, segOverride);
        const imm = sign8(reader.read8()) & 0xffff;
        mnemonic = 'imul';
        operands = `${REG16[m.reg]}, ${m.text}, ${imm < 0x80 ? fmtHex8(imm) : fmtHex16(imm)}`;
        break;
      }
      case 0x6c: mnemonic = 'insb'; break;
      case 0x6d: mnemonic = 'insw'; break;
      case 0x6e: mnemonic = 'outsb'; break;
      case 0x6f: mnemonic = 'outsw'; break;

      // Immediate ALU groups 80..83
      case 0x80:
      case 0x82: {
        const m = decodeModRm(reader, false, segOverride, 'byte ptr ');
        const imm = reader.read8();
        mnemonic = ALU_OPS[m.reg];
        operands = `${m.text}, ${fmtHex8(imm)}`;
        break;
      }
      case 0x81: {
        const m = decodeModRm(reader, true, segOverride, 'word ptr ');
        const imm = reader.read16();
        mnemonic = ALU_OPS[m.reg];
        operands = `${m.text}, ${fmtHex16(imm)}`;
        break;
      }
      case 0x83: {
        const m = decodeModRm(reader, true, segOverride, 'word ptr ');
        const raw = reader.read8();
        const imm16 = sign8(raw) & 0xffff;
        mnemonic = ALU_OPS[m.reg];
        operands = `${m.text}, ${raw < 0x80 ? fmtHex8(raw) : fmtHex16(imm16)}`;
        break;
      }

      case 0x84: {
        const m = decodeModRm(reader, false, segOverride);
        mnemonic = 'test';
        operands = `${m.text}, ${REG8[m.reg]}`;
        break;
      }
      case 0x85: {
        const m = decodeModRm(reader, true, segOverride);
        mnemonic = 'test';
        operands = `${m.text}, ${REG16[m.reg]}`;
        break;
      }
      case 0x86: {
        const m = decodeModRm(reader, false, segOverride);
        mnemonic = 'xchg';
        operands = `${m.text}, ${REG8[m.reg]}`;
        break;
      }
      case 0x87: {
        const m = decodeModRm(reader, true, segOverride);
        mnemonic = 'xchg';
        operands = `${m.text}, ${REG16[m.reg]}`;
        break;
      }
      case 0x88: {
        const m = decodeModRm(reader, false, segOverride);
        mnemonic = 'mov';
        operands = `${m.text}, ${REG8[m.reg]}`;
        break;
      }
      case 0x89: {
        const m = decodeModRm(reader, true, segOverride);
        mnemonic = 'mov';
        operands = `${m.text}, ${REG16[m.reg]}`;
        break;
      }
      case 0x8a: {
        const m = decodeModRm(reader, false, segOverride);
        mnemonic = 'mov';
        operands = `${REG8[m.reg]}, ${m.text}`;
        break;
      }
      case 0x8b: {
        const m = decodeModRm(reader, true, segOverride);
        mnemonic = 'mov';
        operands = `${REG16[m.reg]}, ${m.text}`;
        break;
      }
      case 0x8c: {
        const m = decodeModRm(reader, true, segOverride);
        mnemonic = 'mov';
        operands = `${m.text}, ${SREG[m.reg & 3]}`;
        break;
      }
      case 0x8d: {
        const m = decodeModRm(reader, true, segOverride);
        mnemonic = 'lea';
        operands = `${REG16[m.reg]}, ${m.text}`;
        break;
      }
      case 0x8e: {
        const m = decodeModRm(reader, true, segOverride);
        mnemonic = 'mov';
        operands = `${SREG[m.reg & 3]}, ${m.text}`;
        break;
      }
      case 0x8f: {
        const m = decodeModRm(reader, true, segOverride, 'word ptr ');
        if (m.reg === 0) {
          mnemonic = 'pop';
          operands = m.text;
        } else {
          mnemonic = 'db';
          operands = fmtHex8(op);
        }
        break;
      }

      case 0x90: mnemonic = 'nop'; break;
      case 0x98: mnemonic = 'cbw'; break;
      case 0x99: mnemonic = 'cwd'; break;
      case 0x9a: {
        const newOff = reader.read16();
        const newSeg = reader.read16();
        mnemonic = 'call';
        operands = `${fmtHex16(newSeg)}:${fmtHex16(newOff)}`;
        isCall = true;
        break;
      }
      case 0x9b: mnemonic = 'wait'; break;
      case 0x9c: mnemonic = 'pushf'; break;
      case 0x9d: mnemonic = 'popf'; break;
      case 0x9e: mnemonic = 'sahf'; break;
      case 0x9f: mnemonic = 'lahf'; break;

      case 0xa0: {
        const addr = reader.read16();
        const segP = segOverride ? `${segOverride}:` : '';
        mnemonic = 'mov';
        operands = `al, ${segP}[${fmtHex16(addr)}]`;
        break;
      }
      case 0xa1: {
        const addr = reader.read16();
        const segP = segOverride ? `${segOverride}:` : '';
        mnemonic = 'mov';
        operands = `ax, ${segP}[${fmtHex16(addr)}]`;
        break;
      }
      case 0xa2: {
        const addr = reader.read16();
        const segP = segOverride ? `${segOverride}:` : '';
        mnemonic = 'mov';
        operands = `${segP}[${fmtHex16(addr)}], al`;
        break;
      }
      case 0xa3: {
        const addr = reader.read16();
        const segP = segOverride ? `${segOverride}:` : '';
        mnemonic = 'mov';
        operands = `${segP}[${fmtHex16(addr)}], ax`;
        break;
      }
      case 0xa4: mnemonic = 'movsb'; break;
      case 0xa5: mnemonic = 'movsw'; break;
      case 0xa6: mnemonic = 'cmpsb'; break;
      case 0xa7: mnemonic = 'cmpsw'; break;
      case 0xa8: mnemonic = 'test'; operands = `al, ${fmtHex8(reader.read8())}`; break;
      case 0xa9: mnemonic = 'test'; operands = `ax, ${fmtHex16(reader.read16())}`; break;
      case 0xaa: mnemonic = 'stosb'; break;
      case 0xab: mnemonic = 'stosw'; break;
      case 0xac: mnemonic = 'lodsb'; break;
      case 0xad: mnemonic = 'lodsw'; break;
      case 0xae: mnemonic = 'scasb'; break;
      case 0xaf: mnemonic = 'scasw'; break;

      // 80186 shift/rotate imm8
      case 0xc0: {
        const m = decodeModRm(reader, false, segOverride, 'byte ptr ');
        const cnt = reader.read8();
        mnemonic = SHIFT_OPS[m.reg];
        operands = `${m.text}, ${fmtHex8(cnt)}`;
        break;
      }
      case 0xc1: {
        const m = decodeModRm(reader, true, segOverride, 'word ptr ');
        const cnt = reader.read8();
        mnemonic = SHIFT_OPS[m.reg];
        operands = `${m.text}, ${fmtHex8(cnt)}`;
        break;
      }
      case 0xc2:
        mnemonic = 'ret';
        operands = fmtHex16(reader.read16());
        isRet = true;
        break;
      case 0xc3:
        mnemonic = 'ret';
        isRet = true;
        break;
      case 0xc4: {
        const m = decodeModRm(reader, true, segOverride);
        mnemonic = 'les';
        operands = `${REG16[m.reg]}, ${m.text}`;
        break;
      }
      case 0xc5: {
        const m = decodeModRm(reader, true, segOverride);
        mnemonic = 'lds';
        operands = `${REG16[m.reg]}, ${m.text}`;
        break;
      }
      case 0xc6: {
        const m = decodeModRm(reader, false, segOverride, 'byte ptr ');
        const imm = reader.read8();
        mnemonic = 'mov';
        operands = `${m.text}, ${fmtHex8(imm)}`;
        break;
      }
      case 0xc7: {
        const m = decodeModRm(reader, true, segOverride, 'word ptr ');
        const imm = reader.read16();
        mnemonic = 'mov';
        operands = `${m.text}, ${fmtHex16(imm)}`;
        break;
      }
      case 0xc8: {
        const size = reader.read16();
        const level = reader.read8();
        mnemonic = 'enter';
        operands = `${fmtHex16(size)}, ${fmtHex8(level)}`;
        break;
      }
      case 0xc9: mnemonic = 'leave'; break;
      case 0xca:
        mnemonic = 'retf';
        operands = fmtHex16(reader.read16());
        isRet = true;
        break;
      case 0xcb:
        mnemonic = 'retf';
        isRet = true;
        break;
      case 0xcc:
        mnemonic = 'int';
        operands = '03h';
        isInt = true;
        break;
      case 0xcd:
        mnemonic = 'int';
        operands = fmtHex8(reader.read8());
        isInt = true;
        break;
      case 0xce:
        mnemonic = 'into';
        isInt = true;
        break;
      case 0xcf:
        mnemonic = 'iret';
        isRet = true;
        break;

      // Shifts & Rotates by 1 / CL
      case 0xd0: {
        const m = decodeModRm(reader, false, segOverride, 'byte ptr ');
        mnemonic = SHIFT_OPS[m.reg];
        operands = `${m.text}, 1`;
        break;
      }
      case 0xd1: {
        const m = decodeModRm(reader, true, segOverride, 'word ptr ');
        mnemonic = SHIFT_OPS[m.reg];
        operands = `${m.text}, 1`;
        break;
      }
      case 0xd2: {
        const m = decodeModRm(reader, false, segOverride, 'byte ptr ');
        mnemonic = SHIFT_OPS[m.reg];
        operands = `${m.text}, cl`;
        break;
      }
      case 0xd3: {
        const m = decodeModRm(reader, true, segOverride, 'word ptr ');
        mnemonic = SHIFT_OPS[m.reg];
        operands = `${m.text}, cl`;
        break;
      }
      case 0xd4: {
        const base = reader.read8();
        mnemonic = 'aam';
        if (base !== 0x0a) operands = fmtHex8(base);
        break;
      }
      case 0xd5: {
        const base = reader.read8();
        mnemonic = 'aad';
        if (base !== 0x0a) operands = fmtHex8(base);
        break;
      }
      case 0xd6: mnemonic = 'salc'; break;
      case 0xd7: mnemonic = 'xlatb'; break;

      case 0xe0: mnemonic = 'loopnz'; operands = rel8Target(); break;
      case 0xe1: mnemonic = 'loopz'; operands = rel8Target(); break;
      case 0xe2: mnemonic = 'loop'; operands = rel8Target(); break;
      case 0xe3: mnemonic = 'jcxz'; operands = rel8Target(); break;
      case 0xe4: mnemonic = 'in'; operands = `al, ${fmtHex8(reader.read8())}`; break;
      case 0xe5: mnemonic = 'in'; operands = `ax, ${fmtHex8(reader.read8())}`; break;
      case 0xe6: mnemonic = 'out'; operands = `${fmtHex8(reader.read8())}, al`; break;
      case 0xe7: mnemonic = 'out'; operands = `${fmtHex8(reader.read8())}, ax`; break;
      case 0xe8:
        mnemonic = 'call';
        operands = rel16Target();
        isCall = true;
        break;
      case 0xe9:
        mnemonic = 'jmp';
        operands = rel16Target();
        break;
      case 0xea: {
        const newOff = reader.read16();
        const newSeg = reader.read16();
        mnemonic = 'jmp';
        operands = `${fmtHex16(newSeg)}:${fmtHex16(newOff)}`;
        break;
      }
      case 0xeb:
        mnemonic = 'jmp';
        operands = rel8Target();
        break;
      case 0xec: mnemonic = 'in'; operands = 'al, dx'; break;
      case 0xed: mnemonic = 'in'; operands = 'ax, dx'; break;
      case 0xee: mnemonic = 'out'; operands = 'dx, al'; break;
      case 0xef: mnemonic = 'out'; operands = 'dx, ax'; break;

      case 0xf4:
        mnemonic = 'hlt';
        isHlt = true;
        break;
      case 0xf5: mnemonic = 'cmc'; break;

      // Group 3 (F6 / F7)
      case 0xf6: {
        const m = decodeModRm(reader, false, segOverride, 'byte ptr ');
        switch (m.reg) {
          case 0:
          case 1:
            mnemonic = 'test';
            operands = `${m.text}, ${fmtHex8(reader.read8())}`;
            break;
          case 2: mnemonic = 'not'; operands = m.text; break;
          case 3: mnemonic = 'neg'; operands = m.text; break;
          case 4: mnemonic = 'mul'; operands = m.text; break;
          case 5: mnemonic = 'imul'; operands = m.text; break;
          case 6: mnemonic = 'div'; operands = m.text; break;
          case 7: mnemonic = 'idiv'; operands = m.text; break;
        }
        break;
      }
      case 0xf7: {
        const m = decodeModRm(reader, true, segOverride, 'word ptr ');
        switch (m.reg) {
          case 0:
          case 1:
            mnemonic = 'test';
            operands = `${m.text}, ${fmtHex16(reader.read16())}`;
            break;
          case 2: mnemonic = 'not'; operands = m.text; break;
          case 3: mnemonic = 'neg'; operands = m.text; break;
          case 4: mnemonic = 'mul'; operands = m.text; break;
          case 5: mnemonic = 'imul'; operands = m.text; break;
          case 6: mnemonic = 'div'; operands = m.text; break;
          case 7: mnemonic = 'idiv'; operands = m.text; break;
        }
        break;
      }

      case 0xf8: mnemonic = 'clc'; break;
      case 0xf9: mnemonic = 'stc'; break;
      case 0xfa: mnemonic = 'cli'; break;
      case 0xfb: mnemonic = 'sti'; break;
      case 0xfc: mnemonic = 'cld'; break;
      case 0xfd: mnemonic = 'std'; break;

      // Group 4 (FE)
      case 0xfe: {
        const m = decodeModRm(reader, false, segOverride, 'byte ptr ');
        if (m.reg === 0) {
          mnemonic = 'inc';
          operands = m.text;
        } else if (m.reg === 1) {
          mnemonic = 'dec';
          operands = m.text;
        } else {
          mnemonic = 'db';
          operands = fmtHex8(op);
        }
        break;
      }

      // Group 5 (FF)
      case 0xff: {
        const m = decodeModRm(reader, true, segOverride, 'word ptr ');
        switch (m.reg) {
          case 0: mnemonic = 'inc'; operands = m.text; break;
          case 1: mnemonic = 'dec'; operands = m.text; break;
          case 2:
            mnemonic = 'call';
            operands = m.text;
            isCall = true;
            break;
          case 3:
            mnemonic = 'call';
            operands = `far ${m.text.replace(/^word ptr /, '')}`;
            isCall = true;
            break;
          case 4: mnemonic = 'jmp'; operands = m.text; break;
          case 5:
            mnemonic = 'jmp';
            operands = `far ${m.text.replace(/^word ptr /, '')}`;
            break;
          case 6: mnemonic = 'push'; operands = m.text; break;
          default:
            mnemonic = 'db';
            operands = fmtHex8(op);
            break;
        }
        break;
      }

      default:
        mnemonic = 'db';
        operands = fmtHex8(op);
        break;
    }
  }

  // Format prefix onto mnemonic
  const prefixParts: string[] = [];
  if (lockPrefix) prefixParts.push('lock');
  if (repPrefix) {
    const isCmpScan = op === 0xa6 || op === 0xa7 || op === 0xae || op === 0xaf;
    if (repPrefix === 'rep') {
      prefixParts.push(isCmpScan ? 'repe' : 'rep');
    } else {
      prefixParts.push('repne');
    }
  }

  const fullMnemonic = prefixParts.length > 0 ? `${prefixParts.join(' ')} ${mnemonic}` : mnemonic;
  const text = operands ? `${fullMnemonic} ${operands}` : fullMnemonic;

  return {
    physAddr: pAddr,
    segment: s,
    offset: o,
    length: reader.bytes.length,
    bytes: reader.bytes,
    mnemonic: fullMnemonic,
    operands,
    text,
    isCall,
    isInt,
    isHlt,
    isRet,
  };
}

export function disassembleRange(
  ram: Uint8Array,
  seg: number,
  startOff: number,
  count: number,
): DecodedInstruction[] {
  const result: DecodedInstruction[] = [];
  let off = startOff & 0xffff;
  for (let i = 0; i < count; i++) {
    const ins = disassembleOne(ram, seg, off);
    result.push(ins);
    off = (off + ins.length) & 0xffff;
  }
  return result;
}

import { Cpu8086 } from './cpu';
import { disassembleOne, disassembleRange } from './disassembler';
import { FLAG_MASKS, SymbolEntry, hex2, hex4, physAddr } from '../types';

const dumpCursors = new WeakMap<Cpu8086, { seg: number; off: number }>();
const unasmCursors = new WeakMap<Cpu8086, { seg: number; off: number }>();

function parseHexOrSym(
  token: string,
  cpu: Cpu8086,
  symbols?: SymbolEntry[],
  defaultSeg?: number,
): { seg: number; off: number } | null {
  const t = token.trim();
  if (!t) return null;

  // Symbol lookup
  if (symbols) {
    const sym = symbols.find((s) => s.name.toLowerCase() === t.toLowerCase());
    if (sym) {
      return { seg: sym.segment & 0xffff, off: sym.offset & 0xffff };
    }
  }

  // seg:off
  const colonIdx = t.indexOf(':');
  if (colonIdx !== -1) {
    const left = t.slice(0, colonIdx).trim();
    const right = t.slice(colonIdx + 1).trim();
    const seg = parseSegOrVal(left, cpu);
    const off = parseSegOrVal(right, cpu);
    if (seg === null || off === null) return null;
    return { seg: seg & 0xffff, off: off & 0xffff };
  }

  const off = parseSegOrVal(t, cpu);
  if (off === null) return null;
  return { seg: (defaultSeg ?? cpu.regs.ds) & 0xffff, off: off & 0xffff };
}

function parseSegOrVal(tok: string, cpu: Cpu8086): number | null {
  const u = tok.trim().toUpperCase();
  const r = cpu.regs;
  switch (u) {
    case 'AX': return r.ax;
    case 'BX': return r.bx;
    case 'CX': return r.cx;
    case 'DX': return r.dx;
    case 'SP': return r.sp;
    case 'BP': return r.bp;
    case 'SI': return r.si;
    case 'DI': return r.di;
    case 'CS': return r.cs;
    case 'DS': return r.ds;
    case 'ES': return r.es;
    case 'SS': return r.ss;
    case 'IP': return r.ip;
    case 'AL': return r.ax & 0xff;
    case 'AH': return (r.ax >> 8) & 0xff;
    case 'BL': return r.bx & 0xff;
    case 'BH': return (r.bx >> 8) & 0xff;
    case 'CL': return r.cx & 0xff;
    case 'CH': return (r.cx >> 8) & 0xff;
    case 'DL': return r.dx & 0xff;
    case 'DH': return (r.dx >> 8) & 0xff;
  }
  return parseNumeric(u);
}

function parseNumeric(raw: string): number | null {
  const s = raw.trim();
  if (!s) return null;
  if (/^0X[0-9A-F]+$/i.test(s)) return parseInt(s.slice(2), 16);
  if (/^[0-9A-F]+H$/i.test(s)) return parseInt(s.slice(0, -1), 16);
  if (/^[01]+B$/i.test(s)) return parseInt(s.slice(0, -1), 2);
  if (/^[0-9A-F]+$/i.test(s)) return parseInt(s, 16);
  return null;
}

function formatFlagsLine(flags: number): string {
  const parts = [
    (flags & FLAG_MASKS.OF) ? 'OV' : 'NV',
    (flags & FLAG_MASKS.DF) ? 'DN' : 'UP',
    (flags & FLAG_MASKS.IF) ? 'EI' : 'DI',
    (flags & FLAG_MASKS.SF) ? 'NG' : 'PL',
    (flags & FLAG_MASKS.ZF) ? 'ZR' : 'NZ',
    (flags & FLAG_MASKS.AF) ? 'AC' : 'NA',
    (flags & FLAG_MASKS.PF) ? 'PE' : 'PO',
    (flags & FLAG_MASKS.CF) ? 'CY' : 'NC',
  ];
  return parts.join(' ');
}

function formatRegisters(cpu: Cpu8086): string {
  const r = cpu.regs;
  const next = disassembleOne(cpu.ram, r.cs, r.ip);
  const bytesHex = next.bytes.map(hex2).join('').padEnd(14, ' ');
  return [
    `AX=${hex4(r.ax)}  BX=${hex4(r.bx)}  CX=${hex4(r.cx)}  DX=${hex4(r.dx)}  SP=${hex4(r.sp)}  BP=${hex4(r.bp)}  SI=${hex4(r.si)}  DI=${hex4(r.di)}`,
    `DS=${hex4(r.ds)}  ES=${hex4(r.es)}  SS=${hex4(r.ss)}  CS=${hex4(r.cs)}  IP=${hex4(r.ip)}   ${formatFlagsLine(r.flags)}  FLAGS=${hex4(r.flags)}`,
    `${hex4(r.cs)}:${hex4(r.ip)} ${bytesHex} ${next.text}`,
  ].join('\n');
}

function formatDump(cpu: Cpu8086, seg: number, startOff: number, length = 128): string {
  const lines: string[] = [];
  for (let i = 0; i < length; i += 16) {
    const off = (startOff + i) & 0xffff;
    const hexParts: string[] = [];
    let ascii = '';
    for (let j = 0; j < 16 && i + j < length; j++) {
      const b = cpu.ram[physAddr(seg, (off + j) & 0xffff)];
      hexParts.push(hex2(b));
      ascii += b >= 0x20 && b <= 0x7e ? String.fromCharCode(b) : '.';
    }
    const leftHex = hexParts.slice(0, 8).join(' ').padEnd(23, ' ');
    const rightHex = hexParts.slice(8).join(' ').padEnd(23, ' ');
    lines.push(`${hex4(seg)}:${hex4(off)}  ${leftHex}-${rightHex}  ${ascii}`);
  }
  return lines.join('\n');
}

const FLAG_MAP: Record<string, number> = {
  CF: FLAG_MASKS.CF,
  PF: FLAG_MASKS.PF,
  AF: FLAG_MASKS.AF,
  ZF: FLAG_MASKS.ZF,
  SF: FLAG_MASKS.SF,
  TF: FLAG_MASKS.TF,
  IF: FLAG_MASKS.IF,
  DF: FLAG_MASKS.DF,
  OF: FLAG_MASKS.OF,
};

export function executeDebugCommand(
  cpu: Cpu8086,
  cmd: string,
  symbols?: SymbolEntry[],
): string {
  const trimmed = cmd.trim();
  if (!trimmed) return '';

  const tokens = trimmed.split(/\s+/);
  const op = tokens[0].toLowerCase();
  const args = tokens.slice(1);

  switch (op) {
    case 'help':
    case '?':
      return [
        'emu8086 Debug CLI Commands:',
        '  d [addr] [len]    Dump memory (hex + ASCII)',
        '  r [reg [val]]     Show or modify register',
        '  rf [flag [0|1]]   Show or modify flags (CF,PF,AF,ZF,SF,TF,IF,DF,OF)',
        '  t [count]         Single-step trace',
        '  p [count]         Proceed / step over CALL & LOOP',
        '  c [steps]         Continue execution (alias: g)',
        '  sb                Step back one instruction',
        '  u [addr]          Disassemble 16 instructions',
        '  i <port>          Read byte from I/O port',
        '  iw <port>         Read word from I/O port',
        '  o <port> <val>    Write byte to I/O port',
        '  ow <port> <val>   Write word to I/O port',
        '  help              Show this help',
      ].join('\n');

    case 'd': {
      let seg = cpu.regs.ds;
      let off = 0;
      let len = 128;
      if (args.length === 0) {
        const cur = dumpCursors.get(cpu);
        if (cur) {
          seg = cur.seg;
          off = cur.off;
        }
      } else {
        const parsed = parseHexOrSym(args[0], cpu, symbols, cpu.regs.ds);
        if (!parsed) return `Error: invalid address '${args[0]}'`;
        seg = parsed.seg;
        off = parsed.off;
        if (args[1]) {
          const l = parseNumeric(args[1]);
          if (l !== null && l > 0) len = Math.min(1024, l);
        }
      }
      dumpCursors.set(cpu, { seg, off: (off + len) & 0xffff });
      return formatDump(cpu, seg, off, len);
    }

    case 'u': {
      let seg = cpu.regs.cs;
      let off = cpu.regs.ip;
      if (args.length === 0) {
        const cur = unasmCursors.get(cpu);
        if (cur) {
          seg = cur.seg;
          off = cur.off;
        }
      } else {
        const parsed = parseHexOrSym(args[0], cpu, symbols, cpu.regs.cs);
        if (!parsed) return `Error: invalid address '${args[0]}'`;
        seg = parsed.seg;
        off = parsed.off;
      }
      const list = disassembleRange(cpu.ram, seg, off, 16);
      const last = list[list.length - 1];
      if (last) {
        unasmCursors.set(cpu, { seg, off: (last.offset + last.length) & 0xffff });
      }
      return list
        .map((ins) => {
          const bytesStr = ins.bytes.map(hex2).join('').padEnd(14, ' ');
          return `${hex4(ins.segment)}:${hex4(ins.offset)} ${bytesStr} ${ins.text}`;
        })
        .join('\n');
    }

    case 'r': {
      if (args.length === 0) {
        return formatRegisters(cpu);
      }
      const regExpr = args.join(' ');
      const eqIdx = regExpr.indexOf('=');
      let regName = args[0].toLowerCase();
      let valStr = args[1];
      if (eqIdx !== -1) {
        regName = regExpr.slice(0, eqIdx).trim().toLowerCase();
        valStr = regExpr.slice(eqIdx + 1).trim();
      }
      const validRegs = new Set([
        'ax', 'bx', 'cx', 'dx', 'sp', 'bp', 'si', 'di',
        'cs', 'ds', 'es', 'ss', 'ip', 'flags',
      ]);
      if (!validRegs.has(regName)) {
        return `Error: unknown register '${regName}'`;
      }
      const key = regName as keyof typeof cpu.regs;
      if (valStr === undefined) {
        return `${regName.toUpperCase()}=${hex4(cpu.regs[key])}`;
      }
      const val = parseNumeric(valStr);
      if (val === null) return `Error: invalid value '${valStr}'`;
      cpu.regs[key] = val & 0xffff;
      return `${regName.toUpperCase()}=${hex4(cpu.regs[key])}`;
    }

    case 'rf': {
      if (args.length === 0) {
        const list = Object.entries(FLAG_MAP)
          .map(([k, m]) => `${k}=${(cpu.regs.flags & m) ? 1 : 0}`)
          .join('  ');
        return `${list}  (FLAGS=${hex4(cpu.regs.flags)})`;
      }
      const name = args[0].toUpperCase();
      const mask = FLAG_MAP[name];
      if (!mask) return `Error: unknown flag '${args[0]}'`;
      if (args[1] === undefined) {
        cpu.regs.flags ^= mask;
      } else if (args[1] === '1' || args[1].toLowerCase() === 'true') {
        cpu.regs.flags |= mask;
      } else if (args[1] === '0' || args[1].toLowerCase() === 'false') {
        cpu.regs.flags &= ~mask;
      } else {
        return `Error: expected 0 or 1, got '${args[1]}'`;
      }
      return `${name}=${(cpu.regs.flags & mask) ? 1 : 0}  FLAGS=${hex4(cpu.regs.flags)}`;
    }

    case 't': {
      const count = args[0] ? Math.max(1, Math.min(1000, parseInt(args[0], 10) || 1)) : 1;
      const lines: string[] = [];
      for (let i = 0; i < count; i++) {
        const res = cpu.step();
        if (res.executed) {
          lines.push(`${hex4(res.executed.segment)}:${hex4(res.executed.offset)} ${res.executed.text}`);
        }
        if (res.status === 'halted' || res.status === 'error' || res.status === 'waiting_key') {
          lines.push(`[CPU ${res.status}${res.error ? ': ' + res.error : ''}]`);
          break;
        }
      }
      lines.push(formatRegisters(cpu));
      return lines.join('\n');
    }

    case 'p': {
      const count = args[0] ? Math.max(1, Math.min(1000, parseInt(args[0], 10) || 1)) : 1;
      const lines: string[] = [];
      for (let i = 0; i < count; i++) {
        const res = cpu.stepOver();
        if (res.executed) {
          lines.push(`${hex4(res.executed.segment)}:${hex4(res.executed.offset)} ${res.executed.text}`);
        }
        if (res.status === 'halted' || res.status === 'error' || res.status === 'waiting_key') {
          lines.push(`[CPU ${res.status}${res.error ? ': ' + res.error : ''}]`);
          break;
        }
      }
      lines.push(formatRegisters(cpu));
      return lines.join('\n');
    }

    case 'c':
    case 'g': {
      const steps = args[0] ? Math.max(1, parseInt(args[0], 10) || 10000) : 10000;
      const res = cpu.runBatch(steps);
      return `[CPU ${res.status} after ${cpu.stepCount} total steps${res.error ? ': ' + res.error : ''}]\n${formatRegisters(cpu)}`;
    }

    case 'sb': {
      const ok = cpu.stepBack();
      if (!ok) return 'No step-back history available.';
      return `Stepped back.\n${formatRegisters(cpu)}`;
    }

    case 'i': {
      if (!args[0]) return 'Usage: i <port>';
      const port = parseNumeric(args[0]);
      if (port === null) return `Error: invalid port '${args[0]}'`;
      const val = cpu.portBus.readByte(port);
      return `IN [${hex4(port)}] -> ${hex2(val)}h (${val})`;
    }

    case 'iw': {
      if (!args[0]) return 'Usage: iw <port>';
      const port = parseNumeric(args[0]);
      if (port === null) return `Error: invalid port '${args[0]}'`;
      const val = cpu.portBus.readWord(port);
      return `INW [${hex4(port)}] -> ${hex4(val)}h (${val})`;
    }

    case 'o': {
      if (args.length < 2) return 'Usage: o <port> <val>';
      const port = parseNumeric(args[0]);
      const val = parseNumeric(args[1]);
      if (port === null || val === null) return 'Error: invalid port or value';
      cpu.portBus.writeByte(port, val);
      return `OUT [${hex4(port)}] <- ${hex2(val)}h`;
    }

    case 'ow': {
      if (args.length < 2) return 'Usage: ow <port> <val>';
      const port = parseNumeric(args[0]);
      const val = parseNumeric(args[1]);
      if (port === null || val === null) return 'Error: invalid port or value';
      cpu.portBus.writeWord(port, val);
      return `OUTW [${hex4(port)}] <- ${hex4(val)}h`;
    }

    default:
      return `Unknown debug command '${op}'. Type 'help' for commands.`;
  }
}

#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { assemble } from '../core/assembler';
import { Cpu8086, disassembleRange } from '../core/cpu';
import { PortBus, DeviceManager } from '../devices';
import { hex4 } from '../core/types';

function usage(): void {
  console.log(`emu8086-replica CLI v4.08
Usage:
  emu8086-cli assemble <file.asm> [-o <out>] [--list] [--symbol]
  emu8086-cli run <file.asm> [--stdin <text>] [--max-steps <n>] [--trace]
  emu8086-cli disasm <file.com> [--org <hex>]
`);
}

function main(): void {
  const args = process.argv.slice(2);
  if (args.length < 2) {
    usage();
    process.exit(1);
  }
  const cmd = args[0];
  const filePath = args[1];

  if (cmd === 'assemble') {
    const src = fs.readFileSync(filePath, 'utf8');
    const res = assemble(src);
    if (!res.ok) {
      for (const e of res.errors) {
        console.error(`Line ${e.line}: ${e.severity.toUpperCase()}: ${e.message}`);
      }
      process.exit(1);
    }
    const outIdx = args.indexOf('-o');
    const base = filePath.replace(/\.asm$/i, '');
    const outPath = outIdx >= 0 && args[outIdx + 1] ? args[outIdx + 1] : `${base}.${res.format}`;
    fs.writeFileSync(outPath, res.binary);
    console.log(`Assembled ${res.format.toUpperCase()} (${res.binary.length} bytes) -> ${outPath}`);
    if (args.includes('--list')) {
      fs.writeFileSync(`${outPath}_.list`, res.listingText, 'utf8');
    }
    if (args.includes('--symbol')) {
      fs.writeFileSync(`${outPath}_.symbol`, res.symbolText, 'utf8');
    }
    return;
  }

  if (cmd === 'run') {
    const src = fs.readFileSync(filePath, 'utf8');
    const res = assemble(src);
    if (!res.ok) {
      for (const e of res.errors) {
        console.error(`Line ${e.line}: ${e.severity.toUpperCase()}: ${e.message}`);
      }
      process.exit(1);
    }
    const portBus = new PortBus();
    const devices = new DeviceManager(portBus);
    for (const dev of res.startDevices) devices.enable(dev);
    const cpu = new Cpu8086(portBus);
    cpu.loadProgram(res);

    const stdinIdx = args.indexOf('--stdin');
    if (stdinIdx >= 0 && args[stdinIdx + 1]) {
      cpu.pushString(args[stdinIdx + 1].replace(/\\n/g, '\r'));
    }
    const maxIdx = args.indexOf('--max-steps');
    const maxSteps = maxIdx >= 0 ? parseInt(args[maxIdx + 1], 10) || 100000 : 100000;
    const trace = args.includes('--trace');

    let steps = 0;
    while (steps < maxSteps && cpu.status !== 'halted' && cpu.status !== 'error' && cpu.status !== 'waiting_key') {
      const sr = cpu.step();
      steps++;
      if (steps % 4 === 0) devices.tickAllOnce();
      if (trace && sr.executed) {
        const r = cpu.regs;
        console.log(
          `${hex4(sr.executed.segment)}:${hex4(sr.executed.offset)}  ${sr.executed.text.padEnd(28)} ` +
            `AX=${hex4(r.ax)} BX=${hex4(r.bx)} CX=${hex4(r.cx)} DX=${hex4(r.dx)} FL=${hex4(r.flags)}`
        );
      }
    }
    if (cpu.screen.stdoutLog) {
      process.stdout.write(cpu.screen.stdoutLog);
      if (!cpu.screen.stdoutLog.endsWith('\n')) process.stdout.write('\n');
    }
    const r = cpu.regs;
    console.log(
      `[Status: ${cpu.status} | Steps: ${steps}] AX=${hex4(r.ax)} BX=${hex4(r.bx)} CX=${hex4(r.cx)} DX=${hex4(r.dx)} ` +
        `CS:IP=${hex4(r.cs)}:${hex4(r.ip)} SS:SP=${hex4(r.ss)}:${hex4(r.sp)} FLAGS=${hex4(r.flags)}`
    );
    return;
  }

  if (cmd === 'disasm') {
    const bin = fs.readFileSync(filePath);
    const orgIdx = args.indexOf('--org');
    const org = orgIdx >= 0 ? parseInt(args[orgIdx + 1], 16) || 0x100 : 0x100;
    const ram = new Uint8Array(0x110000);
    const base = (0x0100 << 4) + org;
    ram.set(bin, base);
    const list = disassembleRange(ram, 0x0100, org, Math.min(200, bin.length));
    let consumed = 0;
    for (const ins of list) {
      if (consumed >= bin.length) break;
      const bytesHex = ins.bytes.map((b) => b.toString(16).toUpperCase().padStart(2, '0')).join(' ');
      console.log(`${hex4(ins.segment)}:${hex4(ins.offset)}  ${bytesHex.padEnd(18)} ${ins.text}`);
      consumed += ins.length;
    }
    return;
  }

  usage();
  process.exit(1);
}

main();

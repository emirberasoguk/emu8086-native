import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Cpu8086, disassembleRange } from '../core/cpu';
import { cp437ToChar } from '../core/palettes';
import { hex2, hex4, physAddr, type AssemblerResult, type DecodedInstruction } from '../core/types';

export interface DisassemblyPanelProps {
  cpu: Cpu8086;
  program: AssemblerResult | null;
  sourceCode: string;
  version: number;
  onToggleBreakpoint: (phys: number) => void;
  onCpuMutate?: () => void;
  onStopWaitingInput?: () => void;
  theme?: 'studio' | 'classic';
}

function parseSegOff(raw: string, fallbackSeg: number, fallbackOff: number): { seg: number; off: number } {
  const cleaned = raw.trim().replace(/h$/i, '');
  if (cleaned.includes(':')) {
    const [sPart, oPart] = cleaned.split(':');
    const s = parseInt(sPart.trim(), 16);
    const o = parseInt(oPart.trim(), 16);
    return {
      seg: Number.isNaN(s) ? fallbackSeg : s & 0xffff,
      off: Number.isNaN(o) ? fallbackOff : o & 0xffff,
    };
  }
  const o = parseInt(cleaned, 16);
  return {
    seg: fallbackSeg,
    off: Number.isNaN(o) ? fallbackOff : o & 0xffff,
  };
}

export const DisassemblyPanel: React.FC<DisassemblyPanelProps> = ({
  cpu,
  version,
  onToggleBreakpoint,
  onCpuMutate,
  onStopWaitingInput,
  theme = 'classic',
}) => {
  const isClassic = theme === 'classic';
  const cs = cpu.regs.cs;
  const ip = cpu.regs.ip;
  const curPhys = physAddr(cs, ip);

  // Disassembly anchor state (follows CS:IP unless user navigates)
  const [disSeg, setDisSeg] = useState<number>(cs);
  const [anchorOff, setAnchorOff] = useState<number>(ip);
  const [disAddrInput, setDisAddrInput] = useState<string>(`${hex4(cs)}:${hex4(ip)}`);

  // Integrated Raw Memory Strip state (follows CS:IP by default)
  const [memSeg, setMemSeg] = useState<number>(cs);
  const [memOff, setMemOff] = useState<number>(ip);
  const [memFollowIp, setMemFollowIp] = useState<boolean>(true);
  const [memAddrInput, setMemAddrInput] = useState<string>(`${hex4(cs)}:${hex4(ip)}`);
  const [editingMemRow, setEditingMemRow] = useState<{ off: number; draft: string } | null>(null);

  const activeDisasmRef = useRef<HTMLDivElement>(null);
  const activeMemRef = useRef<HTMLDivElement>(null);

  // Keep disassembly aligned with CS:IP on step/load
  useEffect(() => {
    setDisSeg(cs);
    setDisAddrInput(`${hex4(cs)}:${hex4(ip)}`);
  }, [cs, ip]);

  useEffect(() => {
    if (memFollowIp) {
      setMemSeg(cs);
      setMemOff(Math.max(0, (ip - 4) & 0xffff));
      setMemAddrInput(`${hex4(cs)}:${hex4(ip)}`);
    }
  }, [cs, ip, memFollowIp]);

  const instructions = useMemo<DecodedInstruction[]>(() => {
    const attempt: DecodedInstruction[] = disassembleRange(cpu.ram, disSeg, anchorOff, 46);
    if (disSeg === cs) {
      const foundAtIp = attempt.some((ins: DecodedInstruction) => ins.offset === ip);
      if (foundAtIp) return attempt;
      return disassembleRange(cpu.ram, cs, ip, 46);
    }
    return attempt;
  }, [cpu.ram, disSeg, cs, ip, anchorOff, version]);

  useEffect(() => {
    if (disSeg !== cs) return;
    const found = instructions.some((ins: DecodedInstruction) => ins.offset === ip);
    if (!found) {
      setAnchorOff(ip);
    } else if (instructions.length > 6) {
      const idx = instructions.findIndex((ins: DecodedInstruction) => ins.offset === ip);
      if (idx > instructions.length - 5 || idx < 0) {
        setAnchorOff(ip);
      }
    }
  }, [ip, cs, disSeg, instructions]);

  useEffect(() => {
    activeDisasmRef.current?.scrollIntoView({ block: 'nearest' });
  }, [curPhys]);

  useEffect(() => {
    if (memFollowIp) {
      activeMemRef.current?.scrollIntoView({ block: 'nearest' });
    }
  }, [curPhys, memFollowIp]);

  // Build continuous 48-byte raw memory strip (Seg:Off | Hex | Dec | Char)
  const memRows = useMemo(() => {
    const rows: Array<{ off: number; phys: number; byte: number; ch: string }> = [];
    for (let i = 0; i < 48; i++) {
      const off = (memOff + i) & 0xffff;
      const phys = physAddr(memSeg, off);
      const byte = cpu.readByte(memSeg, off);
      rows.push({
        off,
        phys,
        byte,
        ch: byte < 32 ? '.' : cp437ToChar(byte),
      });
    }
    return rows;
  }, [cpu, memSeg, memOff, version]);

  const handleMemAddrSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const { seg, off } = parseSegOff(memAddrInput, memSeg, memOff);
    setMemFollowIp(false);
    setMemSeg(seg);
    setMemOff(off);
    setMemAddrInput(`${hex4(seg)}:${hex4(off)}`);
  };

  const handleDisAddrSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    const { seg, off } = parseSegOff(disAddrInput, disSeg, anchorOff);
    setDisSeg(seg);
    setAnchorOff(off);
    setDisAddrInput(`${hex4(seg)}:${hex4(off)}`);
  };

  const jumpToCsIp = () => {
    setDisSeg(cs);
    setAnchorOff(ip);
    setDisAddrInput(`${hex4(cs)}:${hex4(ip)}`);
    setMemFollowIp(true);
    setMemSeg(cs);
    setMemOff(Math.max(0, (ip - 4) & 0xffff));
    setMemAddrInput(`${hex4(cs)}:${hex4(ip)}`);
  };

  return (
    <div
      className="flex flex-col h-full select-none overflow-hidden"
      style={{ backgroundColor: 'var(--bg-panel)', color: 'var(--text-main)' }}
    >
      {/* Top Address Inputs Row (authentic txtIntegratedMemoryAddr + txtDisAddr) */}
      <div className="flex items-center gap-1 pb-1 shrink-0">
        {/* Left: Raw Memory Strip Address */}
        <form onSubmit={handleMemAddrSubmit} className="flex items-center gap-0.5 w-[150px] shrink-0">
          <input
            type="text"
            value={memAddrInput}
            onChange={(e) => setMemAddrInput(e.target.value.toUpperCase())}
            title="Integrated Memory Address (SEG:OFF) — press Enter"
            className="win32-sunken font-mono text-[11px] h-[20px] px-1 w-[82px] outline-none"
            style={{ backgroundColor: 'var(--bg-surface)', color: 'var(--text-main)' }}
          />
          <button
            type="button"
            onClick={() => {
              setMemFollowIp(false);
              setMemOff((o) => (o - 16) & 0xffff);
            }}
            className="win32-btn text-[9px] h-[20px] px-1 leading-none"
            title="Scroll memory up 16 bytes"
          >
            ▲
          </button>
          <button
            type="button"
            onClick={() => {
              setMemFollowIp(false);
              setMemOff((o) => (o + 16) & 0xffff);
            }}
            className="win32-btn text-[9px] h-[20px] px-1 leading-none"
            title="Scroll memory down 16 bytes"
          >
            ▼
          </button>
          <button
            type="button"
            onClick={() => setMemFollowIp((f) => !f)}
            className={`win32-btn text-[9px] h-[20px] px-1 leading-none ${
              memFollowIp ? 'win32-btn-active font-bold' : ''
            }`}
            title="Auto-track CS:IP"
          >
            IP
          </button>
        </form>

        {/* Right: Disassembler Address */}
        <form onSubmit={handleDisAddrSubmit} className="flex items-center gap-1 flex-1 min-w-0">
          <input
            type="text"
            value={disAddrInput}
            onChange={(e) => setDisAddrInput(e.target.value.toUpperCase())}
            title="Disassembler Address (SEG:OFF) — press Enter"
            className="win32-sunken font-mono text-[11px] h-[20px] px-1 w-[84px] outline-none"
            style={{ backgroundColor: 'var(--bg-surface)', color: 'var(--text-main)' }}
          />
          <button
            type="button"
            onClick={jumpToCsIp}
            className="win32-btn text-[10px] h-[20px] px-1.5 leading-none"
            title="Show current instruction (CS:IP)"
          >
            CS:IP
          </button>
          <span
            className="text-[10px] truncate ml-auto pr-0.5"
            style={{ color: 'var(--text-muted)' }}
            title="Click any instruction row to toggle breakpoint"
          >
            click = BP
          </span>
        </form>
      </div>

      {/* Main Split: Left Raw Byte Strip + Right Disassembly Table */}
      <div className="flex-1 min-h-0 flex gap-1 overflow-hidden">
        {/* Left Strip (~150px): Continuous Raw Byte List (0700:0100 | B8 | 184 | ¸) */}
        <div
          className="win32-sunken w-[150px] shrink-0 overflow-y-auto font-mono text-[11px] leading-[17px]"
          style={{ backgroundColor: 'var(--bg-surface)' }}
          onWheel={(e) => {
            if (Math.abs(e.deltaY) > 0) {
              setMemFollowIp(false);
              setMemOff((o) => (o + (e.deltaY > 0 ? 4 : -4)) & 0xffff);
            }
          }}
        >
          {memRows.map((row) => {
            const isIp = row.phys === curPhys;
            const isEditing = editingMemRow?.off === row.off;
            return (
              <div
                key={`${memSeg}-${row.off}`}
                ref={isIp ? activeMemRef : undefined}
                onClick={() => {
                  if (!isEditing) {
                    setEditingMemRow({ off: row.off, draft: hex2(row.byte) });
                  }
                }}
                title={`${hex4(memSeg)}:${hex4(row.off)} = ${hex2(row.byte)}h (${row.byte}) '${row.ch}' — click to edit byte`}
                style={{
                  backgroundColor: isIp
                    ? isClassic
                      ? '#ffff00'
                      : 'rgba(250, 204, 21, 0.25)'
                    : undefined,
                  color: isIp && isClassic ? '#000000' : 'var(--text-main)',
                }}
                className={`grid grid-cols-[62px_22px_24px_14px] items-center gap-0.5 px-1 cursor-pointer border-b ${
                  isClassic ? 'border-[#f0f0f0] hover:bg-[#e8f0fe]' : 'border-white/[0.04] hover:bg-white/[0.05]'
                } ${isIp ? 'font-bold' : ''}`}
              >
                <span className="text-[10px]" style={{ color: isClassic ? '#404040' : '#7dd3fc' }}>
                  {hex4(memSeg).slice(1)}:{hex4(row.off)}
                </span>
                {isEditing ? (
                  <input
                    autoFocus
                    maxLength={2}
                    value={editingMemRow.draft}
                    onClick={(e) => e.stopPropagation()}
                    onChange={(e) =>
                      setEditingMemRow({
                        off: row.off,
                        draft: e.target.value.replace(/[^0-9a-fA-F]/g, '').toUpperCase(),
                      })
                    }
                    onBlur={() => {
                      const v = parseInt(editingMemRow.draft, 16);
                      if (!Number.isNaN(v)) {
                        cpu.writeByte(memSeg, row.off, v & 0xff);
                        onCpuMutate?.();
                      }
                      setEditingMemRow(null);
                    }}
                    onKeyDown={(e) => {
                      if (e.key === 'Enter') e.currentTarget.blur();
                      if (e.key === 'Escape') setEditingMemRow(null);
                    }}
                    className="w-[22px] text-center bg-[#0a246a] text-white outline-none text-[11px] leading-none"
                  />
                ) : (
                  <span
                    className="text-center font-semibold"
                    style={{ color: isClassic ? (row.byte === 0 ? '#808080' : '#000080') : undefined }}
                  >
                    {hex2(row.byte)}
                  </span>
                )}
                <span className="text-right text-[10px]" style={{ color: 'var(--text-muted)' }}>
                  {String(row.byte).padStart(3, '0')}
                </span>
                <span className="text-center" style={{ color: isClassic ? '#006000' : '#34d399' }}>
                  {row.ch}
                </span>
              </div>
            );
          })}
        </div>

        {/* Right Table (flex-1): Disassembly List (picDisList) */}
        <div
          className="win32-sunken flex-1 min-w-0 overflow-y-auto font-mono text-[11.5px] leading-[18px]"
          style={{ backgroundColor: 'var(--bg-surface)' }}
        >
          {instructions.map((ins: DecodedInstruction) => {
            const isCurrent = ins.physAddr === curPhys;
            const hasBp = cpu.breakpoints.has(ins.physAddr);
            const bytesHex = ins.bytes.map((b: number) => hex2(b)).join(' ');

            let rowBg: string | undefined;
            let rowFg: string | undefined;
            if (isCurrent) {
              rowBg = isClassic ? '#ffff00' : 'rgba(250, 204, 21, 0.25)';
              rowFg = isClassic ? '#000000' : '#fef08a';
            } else if (hasBp) {
              rowBg = isClassic ? '#ff4444' : 'rgba(239, 68, 68, 0.28)';
              rowFg = isClassic ? '#ffffff' : '#fecaca';
            }

            return (
              <div
                key={`${ins.physAddr}-${ins.offset}`}
                ref={isCurrent ? activeDisasmRef : undefined}
                onClick={() => onToggleBreakpoint(ins.physAddr)}
                onDoubleClick={() => onToggleBreakpoint(ins.physAddr)}
                title={`${hex4(ins.segment)}:${hex4(ins.offset)} [${bytesHex}] ${ins.text} — Click to toggle breakpoint`}
                style={{
                  backgroundColor: rowBg,
                  color: rowFg ?? 'var(--text-main)',
                }}
                className={`flex items-center gap-1.5 px-1 cursor-pointer border-b whitespace-nowrap ${
                  isClassic ? 'border-[#f0f0f0] hover:bg-[#e8f0fe]' : 'border-white/[0.04] hover:bg-white/[0.05]'
                } ${isCurrent ? 'font-bold' : ''}`}
              >
                {/* Breakpoint / Current IP Indicator */}
                <span className="w-3 shrink-0 flex items-center justify-center text-[9px]">
                  {hasBp ? (
                    <span
                      className={`inline-block w-2 h-2 rounded-full ${
                        isCurrent ? 'bg-red-600 border border-black' : 'bg-white border border-red-900'
                      }`}
                    />
                  ) : isCurrent ? (
                    <span style={{ color: isClassic ? '#000000' : '#facc15' }}>▶</span>
                  ) : null}
                </span>

                {/* Seg:Off */}
                <span
                  className="w-[64px] shrink-0 text-[10.5px]"
                  style={{
                    color: rowFg
                      ? rowFg
                      : isClassic
                      ? '#000080'
                      : '#7dd3fc',
                  }}
                >
                  {hex4(ins.segment)}:{hex4(ins.offset)}
                </span>

                {/* Raw Machine Bytes */}
                <span
                  className="w-[58px] shrink-0 truncate text-[10px]"
                  style={{
                    color: rowFg ? rowFg : 'var(--text-muted)',
                    opacity: rowFg ? 0.85 : 1,
                  }}
                >
                  {bytesHex}
                </span>

                {/* Mnemonic + Operands */}
                <span
                  className="w-[42px] shrink-0 font-bold"
                  style={{
                    color: rowFg
                      ? rowFg
                      : isClassic
                      ? '#0000ff'
                      : '#fcd34d',
                  }}
                >
                  {ins.mnemonic}
                </span>
                <span className="truncate">{ins.operands}</span>
              </div>
            );
          })}
        </div>
      </div>

      {/* Authentic picWaitingForInput Banner (from frmEmulation) */}
      {cpu.status === 'waiting_key' && (
        <div
          className="mt-1 px-2 py-1 win32-raised flex items-center justify-between gap-2 text-[11px] font-bold shrink-0"
          style={{
            backgroundColor: isClassic ? '#ffff99' : '#451a03',
            color: isClassic ? '#800000' : '#fde68a',
          }}
        >
          <span>waiting for input — click original screen and press a key</span>
          {onStopWaitingInput && (
            <button
              type="button"
              onClick={onStopWaitingInput}
              className="win32-btn px-2 py-0.5 text-[10px]"
            >
              stop
            </button>
          )}
        </div>
      )}
    </div>
  );
};

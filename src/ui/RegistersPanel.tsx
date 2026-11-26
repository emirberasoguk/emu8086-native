import React, { useEffect, useState } from 'react';
import { FLAG_MASKS, hex2, hex4, type RegisterState } from '../core/types';

export interface RegistersPanelProps {
  regs: RegisterState;
  prevRegs: RegisterState;
  onUpdateReg: (key: keyof RegisterState, value: number) => void;
  onOpenFlagAnalyzer?: () => void;
  showFlags?: boolean;
  disabled?: boolean;
  theme?: 'studio' | 'classic';
}

interface HexInputProps {
  value: number;
  digits: 2 | 4;
  changed?: boolean;
  disabled?: boolean;
  title?: string;
  isClassic: boolean;
  onCommit: (next: number) => void;
}

const HexEditInput: React.FC<HexInputProps> = ({
  value,
  digits,
  changed = false,
  disabled = false,
  title,
  isClassic,
  onCommit,
}) => {
  const formatted = digits === 2 ? hex2(value) : hex4(value);
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(formatted);

  useEffect(() => {
    if (!editing) setDraft(formatted);
  }, [formatted, editing]);

  const commit = () => {
    setEditing(false);
    const parsed = parseInt(draft.trim(), 16);
    if (!Number.isNaN(parsed)) {
      const mask = digits === 2 ? 0xff : 0xffff;
      const next = parsed & mask;
      if (next !== (value & mask)) {
        onCommit(next);
      }
      setDraft(digits === 2 ? hex2(next) : hex4(next));
    } else {
      setDraft(formatted);
    }
  };

  return (
    <input
      type="text"
      value={editing ? draft : formatted}
      disabled={disabled}
      title={title}
      maxLength={digits}
      onFocus={(e) => {
        setEditing(true);
        setDraft(formatted);
        e.currentTarget.select();
      }}
      onChange={(e) => setDraft(e.target.value.replace(/[^0-9a-fA-F]/g, '').toUpperCase())}
      onBlur={commit}
      onKeyDown={(e) => {
        if (e.key === 'Enter') {
          e.currentTarget.blur();
        } else if (e.key === 'Escape') {
          setEditing(false);
          setDraft(formatted);
          e.currentTarget.blur();
        }
      }}
      style={{
        backgroundColor: changed
          ? isClassic
            ? '#ffffcc'
            : 'rgba(56, 189, 248, 0.22)'
          : 'var(--bg-surface)',
        color: changed
          ? isClassic
            ? '#0000ff'
            : '#38bdf8'
          : 'var(--text-main)',
      }}
      className={`win32-sunken font-mono text-[12px] leading-[16px] h-[20px] text-center px-1 outline-none ${
        digits === 2 ? 'w-[34px]' : 'w-[70px]'
      } ${changed ? 'font-bold' : ''}`}
    />
  );
};

const GP_REGS: Array<{ name: string; key: 'ax' | 'bx' | 'cx' | 'dx'; hi: string; lo: string }> = [
  { name: 'AX', key: 'ax', hi: 'AH', lo: 'AL' },
  { name: 'BX', key: 'bx', hi: 'BH', lo: 'BL' },
  { name: 'CX', key: 'cx', hi: 'CH', lo: 'CL' },
  { name: 'DX', key: 'dx', hi: 'DH', lo: 'DL' },
];

const PTR_SEG_REGS: Array<{ name: string; key: keyof RegisterState }> = [
  { name: 'CS', key: 'cs' },
  { name: 'IP', key: 'ip' },
  { name: 'SS', key: 'ss' },
  { name: 'SP', key: 'sp' },
  { name: 'BP', key: 'bp' },
  { name: 'SI', key: 'si' },
  { name: 'DI', key: 'di' },
  { name: 'DS', key: 'ds' },
  { name: 'ES', key: 'es' },
];

const FLAG_ITEMS: Array<{ short: string; label: string; mask: number; desc: string }> = [
  { short: 'C', label: 'CF', mask: FLAG_MASKS.CF, desc: 'Carry Flag (bit 0)' },
  { short: 'Z', label: 'ZF', mask: FLAG_MASKS.ZF, desc: 'Zero Flag (bit 6)' },
  { short: 'S', label: 'SF', mask: FLAG_MASKS.SF, desc: 'Sign Flag (bit 7)' },
  { short: 'O', label: 'OF', mask: FLAG_MASKS.OF, desc: 'Overflow Flag (bit 11)' },
  { short: 'P', label: 'PF', mask: FLAG_MASKS.PF, desc: 'Parity Flag (bit 2)' },
  { short: 'A', label: 'AF', mask: FLAG_MASKS.AF, desc: 'Auxiliary Carry Flag (bit 4)' },
  { short: 'I', label: 'IF', mask: FLAG_MASKS.IF, desc: 'Interrupt Enable Flag (bit 9)' },
  { short: 'D', label: 'DF', mask: FLAG_MASKS.DF, desc: 'Direction Flag (bit 10)' },
];

export const RegistersPanel: React.FC<RegistersPanelProps> = ({
  regs,
  prevRegs,
  onUpdateReg,
  onOpenFlagAnalyzer,
  showFlags = true,
  disabled = false,
  theme = 'classic',
}) => {
  const isClassic = theme === 'classic';
  const signed16 = (v: number) => ((v & 0xffff) > 0x7fff ? (v & 0xffff) - 0x10000 : v & 0xffff);

  const toggleFlag = (mask: number) => {
    if (disabled) return;
    onUpdateReg('flags', (regs.flags ^ mask) & 0xffff);
  };

  return (
    <div
      className="flex flex-col gap-1.5 select-none h-full overflow-y-auto px-1 py-0.5"
      style={{ backgroundColor: 'var(--bg-panel)', color: 'var(--text-main)' }}
    >
      {/* Classic emu8086 Registers GroupBox (fraRegisters) */}
      <div className="win32-groupbox">
        <span className="win32-groupbox-legend">Registers</span>

        <div className="space-y-1">
          {/* H / L Column Header */}
          <div
            className="grid grid-cols-[24px_34px_34px_1fr] items-center gap-1 text-[10px] font-mono leading-none mb-0.5"
            style={{ color: 'var(--text-muted)' }}
          >
            <span />
            <span className="text-center font-bold">H</span>
            <span className="text-center font-bold">L</span>
            <span className="text-right text-[9px] pr-0.5">DEC</span>
          </div>

          {/* General Purpose Registers: AX, BX, CX, DX (split H | L) */}
          {GP_REGS.map(({ name, key, hi, lo }) => {
            const val = regs[key] & 0xffff;
            const prev = prevRegs[key] & 0xffff;
            const hiVal = (val >> 8) & 0xff;
            const loVal = val & 0xff;
            const hiChanged = hiVal !== ((prev >> 8) & 0xff);
            const loChanged = loVal !== (prev & 0xff);
            const s16 = signed16(val);

            return (
              <div
                key={key}
                className="grid grid-cols-[24px_34px_34px_1fr] items-center gap-1"
                title={`${name} = ${hex4(val)}h | Unsigned: ${val} | Signed: ${s16} | Bin: ${val.toString(2).padStart(16, '0')}`}
              >
                <span className="font-mono text-[11px] font-bold">{name}</span>
                <HexEditInput
                  value={hiVal}
                  digits={2}
                  changed={hiChanged}
                  disabled={disabled}
                  isClassic={isClassic}
                  title={`${hi}: ${hex2(hiVal)}h (${hiVal})`}
                  onCommit={(nextHi) => onUpdateReg(key, ((nextHi & 0xff) << 8) | loVal)}
                />
                <HexEditInput
                  value={loVal}
                  digits={2}
                  changed={loChanged}
                  disabled={disabled}
                  isClassic={isClassic}
                  title={`${lo}: ${hex2(loVal)}h (${loVal})`}
                  onCommit={(nextLo) => onUpdateReg(key, (hiVal << 8) | (nextLo & 0xff))}
                />
                <span
                  className="font-mono text-[10px] text-right truncate pr-0.5"
                  style={{ color: 'var(--text-muted)' }}
                >
                  {val}
                </span>
              </div>
            );
          })}

          <div
            className="my-1.5 border-t"
            style={{
              borderTopColor: 'var(--border-main)',
              boxShadow: isClassic ? '0 1px 0 #ffffff' : undefined,
            }}
          />

          {/* Segment & Pointer Registers: CS, IP, SS, SP, BP, SI, DI, DS, ES */}
          <div className="space-y-1">
            {PTR_SEG_REGS.map(({ name, key }) => {
              const val = regs[key] & 0xffff;
              const prev = prevRegs[key] & 0xffff;
              const changed = val !== prev;
              const s16 = signed16(val);
              return (
                <div
                  key={key}
                  className="grid grid-cols-[24px_72px_1fr] items-center gap-1"
                  title={`${name} = ${hex4(val)}h | Unsigned: ${val} | Signed: ${s16}`}
                >
                  <span className="font-mono text-[11px] font-bold">{name}</span>
                  <HexEditInput
                    value={val}
                    digits={4}
                    changed={changed}
                    disabled={disabled}
                    isClassic={isClassic}
                    title={`${name}: ${hex4(val)}h (${val})`}
                    onCommit={(next) => onUpdateReg(key, next)}
                  />
                  <span
                    className="font-mono text-[10px] text-right truncate pr-0.5"
                    style={{ color: 'var(--text-muted)' }}
                  >
                    {val}
                  </span>
                </div>
              );
            })}
          </div>
        </div>
      </div>

      {/* Classic emu8086 Flags GroupBox (bottom-left) */}
      {showFlags && (
        <div className="win32-groupbox">
          <span className="win32-groupbox-legend">Flags</span>

          <div className="space-y-1.5">
            <div className="grid grid-cols-4 gap-1">
              {FLAG_ITEMS.map(({ short, label, mask, desc }) => {
                const isSet = (regs.flags & mask) !== 0;
                const wasSet = (prevRegs.flags & mask) !== 0;
                const changed = isSet !== wasSet;

                return (
                  <button
                    key={label}
                    type="button"
                    disabled={disabled}
                    title={`${desc} (${label}) = ${isSet ? '1' : '0'} — click to toggle`}
                    onClick={() => toggleFlag(mask)}
                    className="flex flex-col items-center p-0 border-0 bg-transparent cursor-pointer"
                  >
                    <span
                      className="text-[10px] font-bold leading-tight"
                      style={{ color: isClassic ? '#000000' : 'var(--text-muted)' }}
                    >
                      {short}
                    </span>
                    <span
                      className="win32-sunken w-full text-center font-mono text-[11px] leading-[17px] h-[19px]"
                      style={{
                        backgroundColor: changed
                          ? isClassic
                            ? '#ffffcc'
                            : 'rgba(250, 204, 21, 0.25)'
                          : isSet
                          ? isClassic
                            ? '#ffffff'
                            : 'rgba(59, 130, 246, 0.22)'
                          : 'var(--bg-surface)',
                        color: changed
                          ? isClassic
                            ? '#d00000'
                            : '#facc15'
                          : isSet
                          ? isClassic
                            ? '#0000ff'
                            : '#60a5fa'
                          : 'var(--text-main)',
                        fontWeight: isSet || changed ? 700 : 400,
                      }}
                    >
                      {isSet ? '1' : '0'}
                    </span>
                  </button>
                );
              })}
            </div>

            <div className="flex items-center justify-between gap-1 pt-0.5">
              <span className="font-mono text-[10px]" style={{ color: 'var(--text-muted)' }}>
                F={hex4(regs.flags)}h
              </span>
              {onOpenFlagAnalyzer && (
                <button
                  type="button"
                  onClick={onOpenFlagAnalyzer}
                  className="win32-btn px-1.5 py-0.5 text-[10px]"
                  title="Open Lexical Flag Analyzer"
                >
                  analyse
                </button>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
};

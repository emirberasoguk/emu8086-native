import React, { useEffect, useMemo, useRef } from 'react';
import { Cpu8086 } from '../core/cpu';
import { physAddr, type AssemblerResult } from '../core/types';

export interface OriginalSourcePanelProps {
  cpu: Cpu8086;
  program: AssemblerResult | null;
  sourceCode: string;
  version: number;
  onToggleBreakpoint: (phys: number) => void;
  theme?: 'studio' | 'classic';
}

export const OriginalSourcePanel: React.FC<OriginalSourcePanelProps> = ({
  cpu,
  program,
  sourceCode,
  version,
  onToggleBreakpoint,
  theme = 'classic',
}) => {
  const isClassic = theme === 'classic';
  const activeRef = useRef<HTMLDivElement>(null);

  const curPhys = physAddr(cpu.regs.cs, cpu.regs.ip);
  const activeSourceLine = useMemo(() => {
    void version;
    return program?.addrToLine.get(curPhys) ?? null;
  }, [program, curPhys, version]);

  const lines = useMemo(() => sourceCode.split('\n'), [sourceCode]);

  useEffect(() => {
    activeRef.current?.scrollIntoView({ block: 'nearest' });
  }, [activeSourceLine]);

  return (
    <div
      className="win32-groupbox flex flex-col h-full min-h-0"
      style={{ backgroundColor: 'var(--bg-panel)', color: 'var(--text-main)' }}
    >
      <span className="win32-groupbox-legend">original source code</span>

      <div
        className="win32-sunken flex-1 min-h-0 overflow-auto font-mono text-[12px] leading-[18px] select-none"
        style={{ backgroundColor: 'var(--bg-surface)' }}
      >
        {lines.map((lineText, idx) => {
          const lineNum = idx + 1;
          const lineAddr = program?.lineToAddr.get(lineNum);
          const isCurrent = activeSourceLine === lineNum;
          const hasBp = lineAddr !== undefined && cpu.breakpoints.has(lineAddr);

          return (
            <div
              key={lineNum}
              ref={isCurrent ? activeRef : undefined}
              onClick={() => {
                if (lineAddr !== undefined) onToggleBreakpoint(lineAddr);
              }}
              title={
                lineAddr !== undefined
                  ? `Line ${lineNum} (Phys 0x${lineAddr.toString(16).toUpperCase()}) — click to toggle breakpoint`
                  : `Line ${lineNum}`
              }
              style={{
                backgroundColor: isCurrent
                  ? isClassic
                    ? '#0a246a'
                    : 'rgba(59, 130, 246, 0.35)'
                  : hasBp
                  ? isClassic
                    ? '#ffd6d6'
                    : 'rgba(239, 68, 68, 0.2)'
                  : undefined,
                color: isCurrent
                  ? '#ffffff'
                  : 'var(--text-main)',
              }}
              className={`flex items-center px-1 whitespace-pre ${
                lineAddr !== undefined ? 'cursor-pointer' : ''
              } ${isCurrent ? 'font-bold' : ''}`}
            >
              {/* Line number & BP gutter */}
              <span
                className="w-10 shrink-0 pr-1.5 mr-1.5 text-right border-r flex items-center justify-end gap-1 text-[11px]"
                style={{
                  borderColor: isClassic ? '#c0c0c0' : '#2a3040',
                  backgroundColor: isCurrent
                    ? isClassic
                      ? '#0a246a'
                      : undefined
                    : isClassic
                    ? '#ece9d8'
                    : 'rgba(255,255,255,0.03)',
                  color: isCurrent ? '#ffff00' : 'var(--text-muted)',
                }}
              >
                {hasBp && (
                  <span className="inline-block w-2 h-2 rounded-full bg-red-600 shrink-0" />
                )}
                {isCurrent && !hasBp && (
                  <span className="text-[9px] text-yellow-300">▶</span>
                )}
                <span>{lineNum}</span>
              </span>

              <span className="truncate">{lineText || ' '}</span>
            </div>
          );
        })}
      </div>
    </div>
  );
};

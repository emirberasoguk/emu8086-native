import React from 'react';
import { Bell, Trash2 } from 'lucide-react';
import type { PrinterModel } from './deviceModels';

export interface PrinterDeviceProps {
  model: PrinterModel;
  onMutate?: () => void;
}

export const PrinterDevice: React.FC<PrinterDeviceProps> = ({ model, onMutate }) => {
  const handleClear = () => {
    model.clear();
    onMutate?.();
  };

  return (
    <div className="flex flex-col gap-2 select-none">
      {/* Top control strip */}
      <div className="flex items-center justify-between gap-2 text-[11px] font-mono">
        <div className="flex items-center gap-2">
          <span className="text-slate-400">Page #{model.pageCount}</span>
          <span
            className={`inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] ${
              model.beepCount > 0
                ? 'bg-amber-500/20 text-amber-300 border border-amber-500/40'
                : 'bg-[#161b26] text-slate-500 border border-[#252d3e]'
            }`}
            title="BEL (ASCII 7) count"
          >
            <Bell className="w-3 h-3" />
            {model.beepCount}
          </span>
        </div>

        <button
          type="button"
          onClick={handleClear}
          className="flex items-center gap-1 px-2 py-1 rounded text-[11px] font-sans font-medium bg-[#161b26] border border-[#2a3142] text-slate-300 hover:bg-[#1e2534] transition-colors cursor-pointer"
        >
          <Trash2 className="w-3 h-3" />
          Clear (FF)
        </button>
      </div>

      {/* Continuous tractor-feed dot-matrix paper */}
      <div className="rounded-md border border-[#3a404d] overflow-hidden bg-[#f4f2e8] text-[#1a1f24] shadow-inner flex">
        {/* Left tractor holes */}
        <div className="w-5 shrink-0 bg-[#e8e5d8] border-r border-dashed border-[#c4c0b0] flex flex-col items-center justify-around py-2">
          {Array.from({ length: 7 }).map((_, i) => (
            <span key={i} className="w-2 h-2 rounded-full bg-[#222834]/80 block" />
          ))}
        </div>

        {/* Paper text area */}
        <div
          className="flex-1 min-h-[150px] max-h-[240px] overflow-auto px-3 py-2 font-mono text-xs leading-5 whitespace-pre select-text"
          style={{
            backgroundImage:
              'repeating-linear-gradient(to bottom, transparent 0px, transparent 20px, rgba(34, 139, 94, 0.08) 20px, rgba(34, 139, 94, 0.08) 40px)',
          }}
        >
          {model.lines.map((line, idx) => (
            <div key={idx} className="min-h-[20px]">
              {line}
              {idx === model.cursorRow && (
                <span className="inline-block w-1.5 h-3.5 bg-emerald-700/75 align-middle ml-0.5 animate-pulse" />
              )}
            </div>
          ))}
        </div>

        {/* Right tractor holes */}
        <div className="w-5 shrink-0 bg-[#e8e5d8] border-l border-dashed border-[#c4c0b0] flex flex-col items-center justify-around py-2">
          {Array.from({ length: 7 }).map((_, i) => (
            <span key={i} className="w-2 h-2 rounded-full bg-[#222834]/80 block" />
          ))}
        </div>
      </div>

      {/* Footer status */}
      <div className="flex items-center justify-between text-[11px] font-mono bg-[#11141c] border border-[#252b38] rounded px-2.5 py-1.5 text-slate-300">
        <span className="text-slate-400">PORT 130</span>
        <span className="text-slate-400">
          Pos {model.cursorRow}:{model.cursorCol}
        </span>
        <span className="text-emerald-400">Chars: {model.totalChars}</span>
      </div>
    </div>
  );
};

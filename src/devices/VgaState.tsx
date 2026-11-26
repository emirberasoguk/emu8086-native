import React from 'react';
import { RefreshCw } from 'lucide-react';
import { hex2 } from '../core/types';
import { VgaStateModel } from './deviceModels';

export interface VgaStateProps {
  model: VgaStateModel;
  onMutate?: () => void;
}

export const VgaState: React.FC<VgaStateProps> = ({ model, onMutate }) => {
  const isHigh = model.value === 255;

  const handleToggle = () => {
    model.toggle();
    onMutate?.();
  };

  return (
    <div className="flex flex-col gap-2.5 select-none">
      <div className="rounded-lg bg-[#0d1017] border border-[#252c3b] p-3 flex items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <div
            className={`w-5 h-5 rounded-full border-2 transition-all ${
              isHigh
                ? 'bg-emerald-400 border-emerald-200 shadow-[0_0_10px_rgba(52,211,153,0.9)]'
                : 'bg-slate-800 border-slate-600'
            }`}
          />
          <div className="font-mono">
            <div className="text-[11px] text-slate-400">V-RETRACE (BIT 3)</div>
            <div className={`text-sm font-bold ${isHigh ? 'text-emerald-400' : 'text-slate-400'}`}>
              {isHigh ? 'ACTIVE (FFh)' : 'IDLE (00h)'}
            </div>
          </div>
        </div>

        <button
          type="button"
          onClick={handleToggle}
          className="flex items-center gap-1.5 px-2.5 py-1.5 rounded text-xs font-medium bg-[#171d2a] border border-[#2b3548] text-slate-200 hover:bg-[#222a3d] transition-colors cursor-pointer"
        >
          <RefreshCw className="w-3.5 h-3.5" />
          Toggle
        </button>
      </div>

      <div className="flex items-center justify-between text-[11px] font-mono bg-[#11141c] border border-[#252b38] rounded px-2.5 py-1.5 text-slate-300">
        <span className="text-slate-400">PORT 986 (03DAh)</span>
        <span className="text-amber-300">{hex2(model.value)}h</span>
        <span className="text-slate-400">Toggles: {model.toggleCount}</span>
      </div>
    </div>
  );
};

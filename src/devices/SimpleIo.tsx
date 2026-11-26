import React, { useState } from 'react';
import { hex2, hex4 } from '../core/types';
import { parseNumericInput, type SimpleIoModel } from './deviceModels';

export interface SimpleIoProps {
  model: SimpleIoModel;
  onMutate?: () => void;
}

export const SimpleIo: React.FC<SimpleIoProps> = ({ model, onMutate }) => {
  const [byteInput, setByteInput] = useState('0');
  const [wordInput, setWordInput] = useState('0');

  const applyByte = (raw: string) => {
    setByteInput(raw);
    const parsed = parseNumericInput(raw);
    if (parsed !== null) {
      model.writeByte110(parsed);
      onMutate?.();
    }
  };

  const applyWord = (raw: string) => {
    setWordInput(raw);
    const parsed = parseNumericInput(raw);
    if (parsed !== null) {
      model.writeWord112(parsed);
      onMutate?.();
    }
  };

  const bin8 = (model.byte110 & 0xff).toString(2).padStart(8, '0');
  const bin16 = (model.word112 & 0xffff).toString(2).padStart(16, '0');

  return (
    <div className="flex flex-col gap-3 select-none font-mono text-xs">
      {/* Port 110 (Byte) */}
      <div className="rounded-lg bg-[#11141c] border border-[#252b38] p-2.5 flex flex-col gap-2">
        <div className="flex items-center justify-between">
          <span className="text-[11px] font-semibold text-sky-400">PORT 110 (BYTE)</span>
          <span className="text-amber-300 font-semibold">{hex2(model.byte110)}h</span>
        </div>

        <div className="flex items-center gap-2">
          <label className="text-[11px] text-slate-400 shrink-0" htmlFor="simple-io-byte-110">
            Write:
          </label>
          <input
            id="simple-io-byte-110"
            type="text"
            value={byteInput}
            onChange={(e) => applyByte(e.target.value)}
            placeholder="e.g. 42, FFh, 0x2A"
            className="flex-1 min-w-0 bg-[#0b0e14] border border-[#2b3446] focus:border-sky-500 rounded px-2 py-1 text-xs text-slate-100 outline-none"
          />
        </div>

        <div className="flex items-center justify-between text-[11px] text-slate-400 pt-0.5 border-t border-[#1e2432]">
          <span>Dec: {model.byte110}</span>
          <span className="text-emerald-400">{bin8}b</span>
        </div>
      </div>

      {/* Ports 112..113 (Word) */}
      <div className="rounded-lg bg-[#11141c] border border-[#252b38] p-2.5 flex flex-col gap-2">
        <div className="flex items-center justify-between">
          <span className="text-[11px] font-semibold text-violet-400">PORTS 112..113 (WORD)</span>
          <span className="text-amber-300 font-semibold">{hex4(model.word112)}h</span>
        </div>

        <div className="flex items-center gap-2">
          <label className="text-[11px] text-slate-400 shrink-0" htmlFor="simple-io-word-112">
            Write:
          </label>
          <input
            id="simple-io-word-112"
            type="text"
            value={wordInput}
            onChange={(e) => applyWord(e.target.value)}
            placeholder="e.g. 1234, ABCDh, -5"
            className="flex-1 min-w-0 bg-[#0b0e14] border border-[#2b3446] focus:border-violet-500 rounded px-2 py-1 text-xs text-slate-100 outline-none"
          />
        </div>

        <div className="flex flex-wrap items-center justify-between gap-1 text-[11px] text-slate-400 pt-0.5 border-t border-[#1e2432]">
          <span>
            U:{model.word112} / S:{model.signedWord112}
          </span>
          <span className="text-emerald-400 text-[10px]">
            {bin16.slice(0, 8)} {bin16.slice(8)}b
          </span>
        </div>
      </div>
    </div>
  );
};

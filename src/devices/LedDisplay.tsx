import React from 'react';
import { hex4 } from '../core/types';
import type { LedDisplayModel } from './deviceModels';

export interface LedDisplayProps {
  model: LedDisplayModel;
}

// Segment map: [a (top), b (top-right), c (bottom-right), d (bottom), e (bottom-left), f (top-left), g (middle)]
const DIGIT_SEGMENTS: Record<number, readonly [boolean, boolean, boolean, boolean, boolean, boolean, boolean]> = {
  0: [true, true, true, true, true, true, false],
  1: [false, true, true, false, false, false, false],
  2: [true, true, false, true, true, false, true],
  3: [true, true, true, true, false, false, true],
  4: [false, true, true, false, false, true, true],
  5: [true, false, true, true, false, true, true],
  6: [true, false, true, true, true, true, true],
  7: [true, true, true, false, false, false, false],
  8: [true, true, true, true, true, true, true],
  9: [true, true, true, true, false, true, true],
};

function SevenSegmentDigit({ digit }: { digit: number }) {
  const segs = DIGIT_SEGMENTS[digit] ?? DIGIT_SEGMENTS[0];
  const onFill = '#ff2e2e';
  const offFill = '#2a1215';
  const glow = 'drop-shadow(0 0 4px rgba(255, 46, 46, 0.85))';

  const poly = (active: boolean, points: string, key: string) => (
    <polygon
      key={key}
      points={points}
      fill={active ? onFill : offFill}
      style={active ? { filter: glow } : undefined}
    />
  );

  return (
    <svg viewBox="0 0 38 64" className="w-8 h-14 shrink-0" aria-label={`Digit ${digit}`}>
      {/* a: top */}
      {poly(segs[0], '7,4 31,4 27,9 11,9', 'a')}
      {/* b: top-right */}
      {poly(segs[1], '32,5 35,8 33,29 29,31 27,27 28,10', 'b')}
      {/* c: bottom-right */}
      {poly(segs[2], '29,33 33,35 31,56 28,59 25,54 26,37', 'c')}
      {/* d: bottom */}
      {poly(segs[3], '7,60 27,60 24,55 10,55', 'd')}
      {/* e: bottom-left */}
      {poly(segs[4], '5,35 9,33 10,37 9,54 5,59 3,56', 'e')}
      {/* f: top-left */}
      {poly(segs[5], '6,5 10,10 9,27 7,31 4,29 5,8', 'f')}
      {/* g: middle */}
      {poly(segs[6], '8,32 11,29 27,29 30,32 27,35 11,35', 'g')}
    </svg>
  );
}

export const LedDisplay: React.FC<LedDisplayProps> = ({ model }) => {
  return (
    <div className="flex flex-col gap-2.5 select-none">
      {/* Classic dark LED bezel */}
      <div className="rounded-lg bg-[#0b0c10] border-2 border-[#262b36] px-3 py-3 shadow-inner flex items-center justify-center gap-1.5">
        {/* Minus indicator */}
        <svg viewBox="0 0 22 64" className="w-5 h-14 shrink-0" aria-label={model.isNegative ? 'Minus' : 'Positive'}>
          <polygon
            points="3,32 6,29 18,29 21,32 18,35 6,35"
            fill={model.isNegative ? '#ff2e2e' : '#2a1215'}
            style={model.isNegative ? { filter: 'drop-shadow(0 0 4px rgba(255,46,46,0.85))' } : undefined}
          />
        </svg>

        {model.digits.map((d, idx) => (
          <SevenSegmentDigit key={idx} digit={d} />
        ))}
      </div>

      {/* Port 199..200 telemetry */}
      <div className="flex items-center justify-between text-[11px] font-mono bg-[#11141c] border border-[#252b38] rounded px-2.5 py-1.5 text-slate-300">
        <span className="text-slate-400">PORT 199</span>
        <div className="flex items-center gap-2.5">
          <span className="text-amber-300">{hex4(model.rawWord)}h</span>
          <span className="text-slate-500">|</span>
          <span className="text-red-400 font-semibold">{model.value}</span>
        </div>
      </div>
    </div>
  );
};

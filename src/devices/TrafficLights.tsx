import React from 'react';
import { hex4 } from '../core/types';
import { TRAFFIC_LAMPS, TrafficLightsModel, type TrafficLampColor } from './deviceModels';

export interface TrafficLightsProps {
  model: TrafficLightsModel;
}

const LAMP_COLORS: Record<TrafficLampColor, { on: string; glow: string }> = {
  red: { on: '#ff3333', glow: 'rgba(255, 51, 51, 0.9)' },
  yellow: { on: '#ffd426', glow: 'rgba(255, 212, 38, 0.9)' },
  green: { on: '#22e564', glow: 'rgba(34, 229, 100, 0.9)' },
};

export const TrafficLights: React.FC<TrafficLightsProps> = ({ model }) => {
  const { B_T, R_L, T_B, L_R } = model.cars;
  const bin12 = (model.bits & 0x0fff).toString(2).padStart(12, '0');

  return (
    <div className="flex flex-col gap-2 select-none">
      <div className="rounded-lg overflow-hidden border border-[#2a3142] bg-[#1e2430] flex justify-center">
        <svg
          viewBox={`0 0 ${TrafficLightsModel.CANVAS_WIDTH} ${TrafficLightsModel.CANVAS_HEIGHT}`}
          className="w-full max-w-[300px] h-auto block"
          role="img"
          aria-label="4-way traffic lights intersection"
        >
          {/* Grass / sidewalk quadrants */}
          <rect x="0" y="0" width="218" height="194" fill="#2d4a36" />

          {/* Road surface: vertical + horizontal */}
          <rect x="74" y="0" width="68" height="194" fill="#323741" />
          <rect x="0" y="58" width="218" height="68" fill="#323741" />

          {/* Sidewalk curbs */}
          <rect x="0" y="0" width="74" height="58" fill="#36573f" stroke="#5b6472" strokeWidth="1.5" />
          <rect x="142" y="0" width="76" height="58" fill="#36573f" stroke="#5b6472" strokeWidth="1.5" />
          <rect x="0" y="126" width="74" height="68" fill="#36573f" stroke="#5b6472" strokeWidth="1.5" />
          <rect x="142" y="126" width="76" height="68" fill="#36573f" stroke="#5b6472" strokeWidth="1.5" />

          {/* Center lane dashed dividers */}
          <line x1="108" y1="0" x2="108" y2="54" stroke="#d4b445" strokeWidth="1.5" strokeDasharray="5 5" />
          <line x1="108" y1="130" x2="108" y2="194" stroke="#d4b445" strokeWidth="1.5" strokeDasharray="5 5" />
          <line x1="0" y1="92" x2="70" y2="92" stroke="#d4b445" strokeWidth="1.5" strokeDasharray="5 5" />
          <line x1="146" y1="92" x2="218" y2="92" stroke="#d4b445" strokeWidth="1.5" strokeDasharray="5 5" />

          {/* Stop lines */}
          <line x1="109" y1="134" x2="140" y2="134" stroke="#e2e8f0" strokeWidth="2" />
          <line x1="159" y1="60" x2="159" y2="91" stroke="#e2e8f0" strokeWidth="2" />
          <line x1="76" y1="43" x2="107" y2="43" stroke="#e2e8f0" strokeWidth="2" />
          <line x1="64" y1="93" x2="64" y2="124" stroke="#e2e8f0" strokeWidth="2" />

          {/* Traffic signal housings */}
          <rect x="139" y="128" width="12" height="36" rx="3" fill="#181b22" stroke="#475569" strokeWidth="1" />
          <rect x="153" y="52" width="35" height="12" rx="3" fill="#181b22" stroke="#475569" strokeWidth="1" />
          <rect x="72" y="14" width="12" height="35" rx="3" fill="#181b22" stroke="#475569" strokeWidth="1" />
          <rect x="34" y="114" width="36" height="12" rx="3" fill="#181b22" stroke="#475569" strokeWidth="1" />

          {/* 12 Lamps at exact emu8086 coordinates */}
          {TRAFFIC_LAMPS.map((lamp) => {
            const on = model.isLampOn(lamp.bit);
            const palette = LAMP_COLORS[lamp.color];
            return (
              <circle
                key={lamp.bit}
                cx={lamp.x}
                cy={lamp.y}
                r={4}
                fill={on ? palette.on : '#6b7280'}
                stroke="#0f172a"
                strokeWidth="0.7"
                style={on ? { filter: `drop-shadow(0 0 3.5px ${palette.glow})` } : undefined}
              />
            );
          })}

          {/* Car B_T (moving Up) */}
          <g transform={`translate(${B_T.left}, ${B_T.top})`}>
            <rect width={B_T.width} height={B_T.height} rx="3" fill="#38bdf8" stroke="#0c4a6e" strokeWidth="1" />
            <rect x="2.5" y="4" width="11" height="5" rx="1" fill="#e0f2fe" />
            <circle cx="3.5" cy="1.5" r="1.2" fill="#fef08a" />
            <circle cx="12.5" cy="1.5" r="1.2" fill="#fef08a" />
          </g>

          {/* Car R_L (moving Left) */}
          <g transform={`translate(${R_L.left}, ${R_L.top})`}>
            <rect width={R_L.width} height={R_L.height} rx="3" fill="#f97316" stroke="#7c2d12" strokeWidth="1" />
            <rect x="4" y="2.5" width="5" height="11" rx="1" fill="#ffedd5" />
            <circle cx="1.5" cy="3.5" r="1.2" fill="#fef08a" />
            <circle cx="1.5" cy="12.5" r="1.2" fill="#fef08a" />
          </g>

          {/* Car T_B (moving Down) */}
          <g transform={`translate(${T_B.left}, ${T_B.top})`}>
            <rect width={T_B.width} height={T_B.height} rx="3" fill="#a78bfa" stroke="#4c1d95" strokeWidth="1" />
            <rect x="2.5" y="15" width="11" height="5" rx="1" fill="#ede9fe" />
            <circle cx="3.5" cy="22.5" r="1.2" fill="#fef08a" />
            <circle cx="12.5" cy="22.5" r="1.2" fill="#fef08a" />
          </g>

          {/* Car L_R (moving Right) */}
          <g transform={`translate(${L_R.left}, ${L_R.top})`}>
            <rect width={L_R.width} height={L_R.height} rx="3" fill="#fb7185" stroke="#881337" strokeWidth="1" />
            <rect x="15" y="2.5" width="5" height="11" rx="1" fill="#ffe4e6" />
            <circle cx="22.5" cy="3.5" r="1.2" fill="#fef08a" />
            <circle cx="22.5" cy="12.5" r="1.2" fill="#fef08a" />
          </g>
        </svg>
      </div>

      {/* Port 4..5 readout */}
      <div className="flex items-center justify-between text-[11px] font-mono bg-[#11141c] border border-[#252b38] rounded px-2.5 py-1.5 text-slate-300">
        <span className="text-slate-400">PORT 4</span>
        <span className="text-amber-300">{hex4(model.wordValue)}h</span>
        <span className="text-emerald-400 tracking-wider">{bin12}b</span>
      </div>
    </div>
  );
};

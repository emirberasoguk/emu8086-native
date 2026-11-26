import React from 'react';
import { hex2 } from '../core/types';
import { STEPPER_DOT_POSITIONS, type StepperMotorModel } from './deviceModels';

export interface StepperMotorProps {
  model: StepperMotorModel;
}

export const StepperMotor: React.FC<StepperMotorProps> = ({ model }) => {
  const [dotX, dotY] = model.dotCoords;
  const bit0 = (model.coilBits & 0x01) !== 0; // Right magnet
  const bit1 = (model.coilBits & 0x02) !== 0; // Center magnet
  const bit2 = (model.coilBits & 0x04) !== 0; // Left magnet

  const centerX = 43;
  const centerY = 43;
  const rotorAngleDeg = (model.dotPos / 32) * 360;

  return (
    <div className="flex flex-col gap-2 select-none">
      <div className="rounded-lg bg-[#0d1017] border border-[#272e3d] p-2.5 flex items-center justify-center gap-4">
        {/* Authentic 88x128 VB6 coordinate system scaled cleanly */}
        <svg viewBox="0 0 88 122" className="w-36 h-48 shrink-0" role="img" aria-label="Stepper motor">
          {/* Direction indicator at top-left */}
          <text x="2" y="10" fill="#94a3b8" fontSize="9" fontFamily="monospace" fontWeight="bold">
            {model.directionText}
          </text>

          {/* Outer stator ring */}
          <circle cx={centerX} cy={centerY} r="39" fill="#181e2c" stroke="#475569" strokeWidth="1.5" />

          {/* 32-position perimeter ticks */}
          {STEPPER_DOT_POSITIONS.map(([px, py], i) => (
            <circle
              key={i}
              cx={px}
              cy={py}
              r={i === model.dotPos ? 2.6 : 0.9}
              fill={i === model.dotPos ? '#22c55e' : '#475569'}
            />
          ))}

          {/* Rotating toothed rotor graphic */}
          <g transform={`rotate(${rotorAngleDeg} ${centerX} ${centerY})`}>
            <circle cx={centerX} cy={centerY} r="24" fill="#263147" stroke="#64748b" strokeWidth="1.2" />
            <line x1={centerX} y1={centerY - 22} x2={centerX} y2={centerY + 22} stroke="#475569" strokeWidth="2" />
            <line x1={centerX - 22} y1={centerY} x2={centerX + 22} y2={centerY} stroke="#475569" strokeWidth="2" />
          </g>

          {/* Exact green indicator needle from (dotX, dotY) to center (43, 43) */}
          <line
            x1={dotX}
            y1={dotY}
            x2={centerX}
            y2={centerY}
            stroke="#22c55e"
            strokeWidth="2.2"
            strokeLinecap="round"
            style={{ filter: 'drop-shadow(0 0 3px rgba(34,197,94,0.85))' }}
          />
          <circle cx={centerX} cy={centerY} r="4" fill="#94a3b8" stroke="#0f172a" strokeWidth="1" />

          {/* 3 Stator Coils (bit2=left, bit1=center, bit0=right) */}
          {/* Left magnet (bit 2): (centerX - 25, 93) */}
          <g>
            <rect
              x={centerX - 25 - 5}
              y={90}
              width="12"
              height="12"
              rx="2"
              fill={bit2 ? '#ef4444' : '#2563eb'}
              stroke="#0f172a"
              strokeWidth="1"
              style={bit2 ? { filter: 'drop-shadow(0 0 4px rgba(239,68,68,0.85))' } : undefined}
            />
            <text x={centerX - 24} y="112" fill="#94a3b8" fontSize="7" fontFamily="monospace" textAnchor="middle">
              b2
            </text>
          </g>

          {/* Center magnet (bit 1): (centerX, 100) */}
          <g>
            <rect
              x={centerX - 6}
              y={96}
              width="12"
              height="12"
              rx="2"
              fill={bit1 ? '#ef4444' : '#2563eb'}
              stroke="#0f172a"
              strokeWidth="1"
              style={bit1 ? { filter: 'drop-shadow(0 0 4px rgba(239,68,68,0.85))' } : undefined}
            />
            <text x={centerX} y="118" fill="#94a3b8" fontSize="7" fontFamily="monospace" textAnchor="middle">
              b1
            </text>
          </g>

          {/* Right magnet (bit 0): (centerX + 25, 93) */}
          <g>
            <rect
              x={centerX + 25 - 7}
              y={90}
              width="12"
              height="12"
              rx="2"
              fill={bit0 ? '#ef4444' : '#2563eb'}
              stroke="#0f172a"
              strokeWidth="1"
              style={bit0 ? { filter: 'drop-shadow(0 0 4px rgba(239,68,68,0.85))' } : undefined}
            />
            <text x={centerX + 24} y="112" fill="#94a3b8" fontSize="7" fontFamily="monospace" textAnchor="middle">
              b0
            </text>
          </g>
        </svg>

        {/* Right telemetry column */}
        <div className="flex flex-col gap-2 text-[11px] font-mono min-w-[96px]">
          <div className="flex items-center gap-1.5">
            <span
              className={`w-2.5 h-2.5 rounded-full ${
                model.ready
                  ? 'bg-red-500 shadow-[0_0_6px_rgba(239,68,68,0.85)]'
                  : 'bg-blue-500 shadow-[0_0_6px_rgba(59,130,246,0.85)]'
              }`}
            />
            <span className={model.ready ? 'text-red-400 font-semibold' : 'text-blue-400 font-semibold'}>
              {model.ready ? 'READY' : 'BUSY'}
            </span>
          </div>

          <div className="bg-[#131824] border border-[#252d3e] rounded px-2 py-1">
            <div className="text-[10px] text-slate-400">DOT POS</div>
            <div className="text-emerald-400 font-semibold">{model.dotPos} / 31</div>
          </div>

          <div className="bg-[#131824] border border-[#252d3e] rounded px-2 py-1">
            <div className="text-[10px] text-slate-400">COILS (2..0)</div>
            <div className="text-amber-300 font-semibold">
              {model.coilBits.toString(2).padStart(3, '0')}b
            </div>
          </div>

          <div className="bg-[#131824] border border-[#252d3e] rounded px-2 py-1">
            <div className="text-[10px] text-slate-400">STEPS</div>
            <div className="text-slate-200">{model.stepCount}</div>
          </div>
        </div>
      </div>

      {/* Port 7 readout */}
      <div className="flex items-center justify-between text-[11px] font-mono bg-[#11141c] border border-[#252b38] rounded px-2.5 py-1.5 text-slate-300">
        <span className="text-slate-400">PORT 7</span>
        <span className="text-amber-300">{hex2(model.statusRegister)}h</span>
        <span className="text-slate-400">Dir: {model.directionText}</span>
      </div>
    </div>
  );
};

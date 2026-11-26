import React from 'react';
import { Flame } from 'lucide-react';
import { hex2 } from '../core/types';
import { getMercuryHeightPx, ThermometerModel } from './deviceModels';

export interface ThermometerProps {
  model: ThermometerModel;
  onMutate?: () => void;
}

const SCALE_TICKS = [120, 80, 40, 0, -40, -65];

export const Thermometer: React.FC<ThermometerProps> = ({ model, onMutate }) => {
  const mercuryPx = getMercuryHeightPx(model.temperature);
  // Map 0..315 px height onto tube range y=18..178 (160 SVG units)
  const tubeTop = 18;
  const tubeHeight = 160;
  const fillHeight = (mercuryPx / 315) * tubeHeight;
  const fillTop = tubeTop + (tubeHeight - fillHeight);

  const handleToggleFlame = () => {
    model.toggleFlame();
    onMutate?.();
  };

  const handleAirChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const val = parseInt(e.target.value, 10);
    if (!Number.isNaN(val)) {
      model.setAirTemperature(val);
      onMutate?.();
    }
  };

  return (
    <div className="flex flex-col gap-2.5 select-none">
      <div className="rounded-lg bg-[#0d1017] border border-[#262d3d] p-3 flex items-center justify-around gap-3">
        {/* Thermometer tube + burner flame */}
        <svg viewBox="0 0 110 245" className="w-28 h-56 shrink-0" role="img" aria-label="Thermometer">
          {/* Scale markings */}
          {SCALE_TICKS.map((tick) => {
            const h = getMercuryHeightPx(tick);
            const y = tubeTop + (tubeHeight - (h / 315) * tubeHeight);
            return (
              <g key={tick}>
                <line x1="56" y1={y} x2="65" y2={y} stroke="#64748b" strokeWidth="1.2" />
                <text x="69" y={y + 3} fill="#94a3b8" fontSize="9" fontFamily="monospace">
                  {tick}°
                </text>
              </g>
            );
          })}

          {/* Glass stem background */}
          <rect x="38" y={tubeTop - 6} width="16" height={tubeHeight + 14} rx="8" fill="#1e293b" stroke="#64748b" strokeWidth="1.5" />

          {/* Mercury column */}
          <rect
            x="42"
            y={fillTop}
            width="8"
            height={Math.max(2, fillHeight + 10)}
            rx="3"
            fill="#ef4444"
            style={{ filter: 'drop-shadow(0 0 3px rgba(239,68,68,0.65))' }}
          />

          {/* Bulb */}
          <circle cx="46" cy="194" r="14" fill="#1e293b" stroke="#64748b" strokeWidth="1.5" />
          <circle
            cx="46"
            cy="194"
            r="10.5"
            fill="#ef4444"
            style={{ filter: 'drop-shadow(0 0 5px rgba(239,68,68,0.8))' }}
          />
          <circle cx="42" cy="190" r="2.5" fill="#fca5a5" opacity="0.7" />

          {/* Burner base */}
          <rect x="28" y="232" width="36" height="8" rx="2" fill="#334155" stroke="#475569" strokeWidth="1" />

          {/* Animated burner flame */}
          {model.isFlame && (
            <g
              transform={model.flameBlink ? 'translate(0, 0) scale(1)' : 'translate(2.3, 4) scale(0.95, 0.88)'}
              style={{ transformOrigin: '46px 232px' }}
            >
              <path
                d="M46 208 C54 217 57 224 53 232 L39 232 C35 224 38 217 46 208 Z"
                fill="#f97316"
                style={{ filter: 'drop-shadow(0 0 6px rgba(249,115,22,0.9))' }}
              />
              <path d="M46 215 C50 221 51 226 49 232 L43 232 C41 226 42 221 46 215 Z" fill="#fef08a" />
            </g>
          )}
        </svg>

        {/* Controls & Readouts */}
        <div className="flex flex-col gap-2.5 flex-1 min-w-[120px]">
          <div className="bg-[#131824] border border-[#252d3e] rounded-md px-3 py-2 text-center">
            <div className="text-[10px] font-mono text-slate-400">TEMPERATURE</div>
            <div className="text-2xl font-mono font-bold text-red-400">
              {model.temperature}°C
            </div>
          </div>

          <button
            type="button"
            onClick={handleToggleFlame}
            className={`flex items-center justify-center gap-1.5 px-3 py-1.5 rounded text-xs font-medium transition-colors cursor-pointer border ${
              model.isFlame
                ? 'bg-orange-600/25 border-orange-500/60 text-orange-300 hover:bg-orange-600/35'
                : 'bg-slate-800 border-slate-700 text-slate-300 hover:bg-slate-700'
            }`}
          >
            <Flame className={`w-3.5 h-3.5 ${model.isFlame ? 'text-orange-400' : 'text-slate-500'}`} />
            {model.isFlame ? 'Flame: ON' : 'Flame: OFF'}
          </button>

          <div className="flex flex-col gap-1 bg-[#131824] border border-[#252d3e] rounded-md px-2.5 py-2">
            <div className="flex items-center justify-between text-[11px] font-mono">
              <span className="text-slate-400">AIR TEMP</span>
              <span className="text-sky-300">{model.airTemperature}°C</span>
            </div>
            <input
              type="range"
              min={ThermometerModel.MIN_TEMP}
              max={ThermometerModel.MAX_TEMP}
              value={model.airTemperature}
              onChange={handleAirChange}
              className="w-full accent-sky-500 cursor-pointer"
              aria-label="Ambient air temperature"
            />
          </div>
        </div>
      </div>

      {/* Port 125 & 127 status bar */}
      <div className="flex items-center justify-between text-[11px] font-mono bg-[#11141c] border border-[#252b38] rounded px-2.5 py-1.5 text-slate-300">
        <span>
          P125: <strong className="text-amber-300">{hex2(model.port125Byte)}h</strong>
        </span>
        <span>
          P127: <strong className={model.isFlame ? 'text-orange-400' : 'text-slate-400'}>{model.isFlame ? '01h' : '00h'}</strong>
        </span>
      </div>
    </div>
  );
};

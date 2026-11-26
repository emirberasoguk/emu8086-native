import React, { useState } from 'react';
import { Pencil, RotateCcw } from 'lucide-react';
import { hex2 } from '../core/types';
import {
  ROBOT_CELL,
  ROBOT_GRID_HEIGHT,
  ROBOT_GRID_WIDTH,
  type RobotModel,
} from './deviceModels';

export interface RobotDeviceProps {
  model: RobotModel;
  onMutate?: () => void;
}

const CELL_SIZE = 32;

export const RobotDevice: React.FC<RobotDeviceProps> = ({ model, onMutate }) => {
  const [editMode, setEditMode] = useState(false);

  const handleCellClick = (x: number, y: number) => {
    if (!editMode) return;
    model.cycleCell(x, y);
    onMutate?.();
  };

  const handleReset = () => {
    model.resetMap();
    onMutate?.();
  };

  // Convert emu8086 direction (0=East, 90=North, 180=West, 270=South) to SVG rotation (0=Right, -90=Up)
  const svgRotation = -model.visualAngle;
  const robotCx = model.robotX * CELL_SIZE + CELL_SIZE / 2 + model.moveOffsetPx.x;
  const robotCy = model.robotY * CELL_SIZE + CELL_SIZE / 2 + model.moveOffsetPx.y;

  return (
    <div className="flex flex-col gap-2 select-none">
      {/* Controls bar */}
      <div className="flex items-center justify-between gap-2">
        <button
          type="button"
          onClick={() => setEditMode((v) => !v)}
          className={`flex items-center gap-1.5 px-2.5 py-1 rounded text-[11px] font-medium border transition-colors cursor-pointer ${
            editMode
              ? 'bg-sky-600/25 border-sky-500/60 text-sky-300'
              : 'bg-[#161b26] border-[#2a3142] text-slate-300 hover:bg-[#1e2534]'
          }`}
        >
          <Pencil className="w-3 h-3" />
          {editMode ? 'Edit Map: ON' : 'Edit Map'}
        </button>

        <button
          type="button"
          onClick={handleReset}
          className="flex items-center gap-1.5 px-2.5 py-1 rounded text-[11px] font-medium bg-[#161b26] border border-[#2a3142] text-slate-300 hover:bg-[#1e2534] transition-colors cursor-pointer"
        >
          <RotateCcw className="w-3 h-3" />
          Reset Map
        </button>
      </div>

      {/* 9x6 Arena SVG (288x192) */}
      <div className="rounded-lg overflow-hidden border border-[#2a3142] bg-[#131823]">
        <svg
          viewBox={`0 0 ${ROBOT_GRID_WIDTH * CELL_SIZE} ${ROBOT_GRID_HEIGHT * CELL_SIZE}`}
          className="w-full h-auto block"
          role="img"
          aria-label="Robot 9x6 grid arena"
        >
          {/* Grid cells */}
          {Array.from({ length: ROBOT_GRID_HEIGHT }).map((_, y) =>
            Array.from({ length: ROBOT_GRID_WIDTH }).map((__, x) => {
              const cell = model.getCell(x, y);
              const px = x * CELL_SIZE;
              const py = y * CELL_SIZE;

              return (
                <g
                  key={`${x}-${y}`}
                  onClick={() => handleCellClick(x, y)}
                  className={editMode ? 'cursor-pointer' : undefined}
                >
                  <rect
                    x={px}
                    y={py}
                    width={CELL_SIZE}
                    height={CELL_SIZE}
                    fill={(x + y) % 2 === 0 ? '#181f2c' : '#151b27'}
                    stroke="#252f42"
                    strokeWidth="0.8"
                  />

                  {/* Wall */}
                  {cell === ROBOT_CELL.WALL && (
                    <g>
                      <rect
                        x={px + 2}
                        y={py + 2}
                        width={CELL_SIZE - 4}
                        height={CELL_SIZE - 4}
                        rx="3"
                        fill="#7f3d2d"
                        stroke="#b4533c"
                        strokeWidth="1"
                      />
                      <line x1={px + 2} y1={py + 12} x2={px + CELL_SIZE - 2} y2={py + 12} stroke="#4b2016" strokeWidth="1" />
                      <line x1={px + 2} y1={py + 21} x2={px + CELL_SIZE - 2} y2={py + 21} stroke="#4b2016" strokeWidth="1" />
                      <line x1={px + 16} y1={py + 2} x2={px + 16} y2={py + 12} stroke="#4b2016" strokeWidth="1" />
                      <line x1={px + 10} y1={py + 12} x2={px + 10} y2={py + 21} stroke="#4b2016" strokeWidth="1" />
                      <line x1={px + 22} y1={py + 12} x2={px + 22} y2={py + 21} stroke="#4b2016" strokeWidth="1" />
                    </g>
                  )}

                  {/* Lamp ON */}
                  {cell === ROBOT_CELL.LAMP_ON && (
                    <g>
                      <circle
                        cx={px + 16}
                        cy={py + 14}
                        r="9"
                        fill="#facc15"
                        style={{ filter: 'drop-shadow(0 0 6px rgba(250,204,21,0.95))' }}
                      />
                      <circle cx={px + 13} cy={py + 11} r="2.5" fill="#fef9c3" />
                      <rect x={px + 12} y={py + 22} width="8" height="5" rx="1" fill="#64748b" />
                    </g>
                  )}

                  {/* Lamp OFF */}
                  {cell === ROBOT_CELL.LAMP_OFF && (
                    <g>
                      <circle
                        cx={px + 16}
                        cy={py + 14}
                        r="8.5"
                        fill="#334155"
                        stroke="#64748b"
                        strokeWidth="1.2"
                      />
                      <path
                        d={`M ${px + 13} ${py + 14} L ${px + 16} ${py + 11} L ${px + 19} ${py + 14}`}
                        fill="none"
                        stroke="#94a3b8"
                        strokeWidth="1"
                      />
                      <rect x={px + 12} y={py + 22} width="8" height="5" rx="1" fill="#475569" />
                    </g>
                  )}
                </g>
              );
            }),
          )}

          {/* Robot sprite with animated translation and orientation */}
          <g
            transform={`translate(${robotCx}, ${robotCy}) rotate(${svgRotation})`}
            style={{ pointerEvents: 'none' }}
          >
            {/* Treads */}
            <rect x="-11" y="-12" width="22" height="4" rx="1.5" fill="#475569" />
            <rect x="-11" y="8" width="22" height="4" rx="1.5" fill="#475569" />
            {/* Chassis */}
            <rect x="-10" y="-8" width="20" height="16" rx="4" fill="#38bdf8" stroke="#0c4a6e" strokeWidth="1.4" />
            {/* Directional visor / sensor facing +X */}
            <polygon points="4,-5 12,0 4,5" fill="#fef08a" stroke="#854d0e" strokeWidth="0.8" />
            {/* Center status eye */}
            <circle cx="-2" cy="0" r="3" fill={model.hasError ? '#ef4444' : model.isBusy ? '#f59e0b' : '#22c55e'} />
          </g>
        </svg>
      </div>

      {editMode && (
        <div className="text-[10px] text-sky-300/90 text-center">
          Click cells to cycle Empty / Wall / Lamp Off / Lamp On. Click robot to rotate.
        </div>
      )}

      {/* Ports 9 / 10 / 11 status badges */}
      <div className="flex flex-wrap items-center justify-between gap-1.5 text-[11px] font-mono bg-[#11141c] border border-[#252b38] rounded px-2.5 py-1.5 text-slate-300">
        <div className="flex items-center gap-2">
          <span>
            P9:<strong className="text-sky-300 ml-0.5">{hex2(model.commandRegister)}h</strong>
          </span>
          <span>
            P10:<strong className="text-amber-300 ml-0.5">{hex2(model.dataRegister)}h</strong>
          </span>
          <span>
            P11:<strong className="text-emerald-300 ml-0.5">{hex2(model.statusRegister)}h</strong>
          </span>
        </div>

        <div className="flex items-center gap-1">
          <span
            className={`px-1.5 py-0.5 rounded text-[9px] font-semibold ${
              model.hasDataReady ? 'bg-emerald-500/20 text-emerald-300' : 'bg-slate-800 text-slate-500'
            }`}
          >
            DATA
          </span>
          <span
            className={`px-1.5 py-0.5 rounded text-[9px] font-semibold ${
              model.isBusy ? 'bg-amber-500/20 text-amber-300' : 'bg-slate-800 text-slate-500'
            }`}
          >
            BUSY
          </span>
          <span
            className={`px-1.5 py-0.5 rounded text-[9px] font-semibold ${
              model.hasError ? 'bg-red-500/20 text-red-300' : 'bg-slate-800 text-slate-500'
            }`}
          >
            ERR
          </span>
        </div>
      </div>
    </div>
  );
};

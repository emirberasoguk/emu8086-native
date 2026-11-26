import React, { useEffect, useRef, useState } from 'react';
import { Monitor } from 'lucide-react';
import type { Cpu8086 } from '../core/cpu';
import { CGA_16_HEX, VGA_256_ABGR, cp437ToChar } from '../core/palettes';
import type { KeyEvent8086 } from '../core/types';

export interface ScreenPanelProps {
  cpu: Cpu8086;
  version: number;
  onKeySent?: () => void;
  onCpuMutate?: () => void;
  onClose?: () => void;
  compact?: boolean;
  theme?: 'studio' | 'classic';
}

const ASCII_SCANCODE_MAP: Record<string, number> = {
  '1': 0x02, '2': 0x03, '3': 0x04, '4': 0x05, '5': 0x06, '6': 0x07, '7': 0x08, '8': 0x09, '9': 0x0a, '0': 0x0b,
  '-': 0x0c, '=': 0x0d,
  q: 0x10, w: 0x11, e: 0x12, r: 0x13, t: 0x14, y: 0x15, u: 0x16, i: 0x17, o: 0x18, p: 0x19, '[': 0x1a, ']': 0x1b,
  a: 0x1e, s: 0x1f, d: 0x20, f: 0x21, g: 0x22, h: 0x23, j: 0x24, k: 0x25, l: 0x26, ';': 0x27, "'": 0x28, '`': 0x29,
  '\\': 0x2b,
  z: 0x2c, x: 0x2d, c: 0x2e, v: 0x2f, b: 0x30, n: 0x31, m: 0x32, ',': 0x33, '.': 0x34, '/': 0x35,
  ' ': 0x39,
};

function mapDomKeyTo8086(e: React.KeyboardEvent): KeyEvent8086 | null {
  switch (e.key) {
    case 'Enter':
      return { ascii: 0x0d, scancode: 0x1c };
    case 'Backspace':
      return { ascii: 0x08, scancode: 0x0e };
    case 'Tab':
      return { ascii: 0x09, scancode: 0x0f };
    case 'Escape':
      return { ascii: 0x1b, scancode: 0x01 };
    case 'ArrowUp':
      return { ascii: 0x00, scancode: 0x48 };
    case 'ArrowDown':
      return { ascii: 0x00, scancode: 0x50 };
    case 'ArrowLeft':
      return { ascii: 0x00, scancode: 0x4b };
    case 'ArrowRight':
      return { ascii: 0x00, scancode: 0x4d };
    case 'Home':
      return { ascii: 0x00, scancode: 0x47 };
    case 'End':
      return { ascii: 0x00, scancode: 0x4f };
    case 'PageUp':
      return { ascii: 0x00, scancode: 0x49 };
    case 'PageDown':
      return { ascii: 0x00, scancode: 0x51 };
    case 'Insert':
      return { ascii: 0x00, scancode: 0x52 };
    case 'Delete':
      return { ascii: 0x00, scancode: 0x53 };
    default:
      break;
  }

  if (/^F([1-9]|10)$/.test(e.key)) {
    const num = parseInt(e.key.slice(1), 10);
    return { ascii: 0x00, scancode: 0x3a + num };
  }

  if (e.ctrlKey && e.key.length === 1) {
    const code = e.key.toUpperCase().charCodeAt(0);
    if (code >= 65 && code <= 90) {
      return { ascii: code - 64, scancode: ASCII_SCANCODE_MAP[e.key.toLowerCase()] ?? 0 };
    }
  }

  if (e.key.length === 1) {
    const ascii = e.key.charCodeAt(0) & 0xff;
    const scancode = ASCII_SCANCODE_MAP[e.key.toLowerCase()] ?? 0;
    return { ascii, scancode };
  }

  return null;
}

export const ScreenPanel: React.FC<ScreenPanelProps> = ({
  cpu,
  version,
  onKeySent,
  onCpuMutate,
  onClose,
  compact = false,
  theme = 'classic',
}) => {
  const isClassic = theme === 'classic';
  const containerRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const vgaImgRef = useRef<ImageData | null>(null);
  const [focused, setFocused] = useState(false);
  const [cursorOn, setCursorOn] = useState(true);
  const [copiedFlash, setCopiedFlash] = useState(false);
  const [mouseReadout, setMouseReadout] = useState<{ x: number; y: number; buttons: number }>({
    x: 0,
    y: 0,
    buttons: 0,
  });

  const screen = cpu.screen;
  const isVga = screen.mode === 0x13;
  const isWaitingKey = cpu.status === 'waiting_key';

  // Blinking cursor timer for text modes
  useEffect(() => {
    if (isVga) return;
    const id = window.setInterval(() => {
      setCursorOn((prev) => !prev);
    }, 520);
    return () => window.clearInterval(id);
  }, [isVga]);

  // Auto-focus when CPU enters waiting_key
  useEffect(() => {
    if (isWaitingKey && containerRef.current) {
      containerRef.current.focus();
    }
  }, [isWaitingKey]);

  // Render Text Mode or VGA Mode 13h directly from cpu.ram
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    if (isVga) {
      if (canvas.width !== 320 || canvas.height !== 200) {
        canvas.width = 320;
        canvas.height = 200;
        vgaImgRef.current = null;
      }
      if (!vgaImgRef.current) {
        vgaImgRef.current = ctx.createImageData(320, 200);
      }
      const img = vgaImgRef.current;
      const buf32 = new Uint32Array(img.data.buffer);
      const ram = cpu.ram;
      for (let i = 0; i < 64000; i++) {
        buf32[i] = VGA_256_ABGR[ram[0xa0000 + i]];
      }
      ctx.putImageData(img, 0, 0);
      return;
    }

    // Text mode (00h 40x25 or 03h 80x25)
    const cols = screen.cols || 80;
    const rows = screen.rows || 25;
    const cellW = cols <= 40 ? 14 : 9;
    const cellH = 16;
    const cssW = cols * cellW;
    const cssH = rows * cellH;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);

    if (canvas.width !== cssW * dpr || canvas.height !== cssH * dpr) {
      canvas.width = cssW * dpr;
      canvas.height = cssH * dpr;
    }

    ctx.save();
    ctx.scale(dpr, dpr);
    ctx.textBaseline = 'top';
    ctx.font = `14px "Courier New", "Consolas", monospace`;

    const pageBase = 0xb8000 + (screen.activePage & 0x07) * 0x1000;
    const ram = cpu.ram;
    const cur = screen.cursors[screen.activePage] ?? { row: 0, col: 0 };

    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        const offset = pageBase + (r * cols + c) * 2;
        const chCode = ram[offset] ?? 0x20;
        const attr = ram[offset + 1] ?? 0x07;
        const fg = attr & 0x0f;
        const bg = (attr >> 4) & 0x07;

        const x = c * cellW;
        const y = r * cellH;

        ctx.fillStyle = CGA_16_HEX[bg];
        ctx.fillRect(x, y, cellW, cellH);

        if (chCode !== 0 && chCode !== 32) {
          ctx.fillStyle = CGA_16_HEX[fg];
          ctx.fillText(cp437ToChar(chCode), x + (cols <= 40 ? 2 : 0.5), y + 1);
        }

        // Blinking hardware cursor
        if (screen.cursorVisible && cursorOn && r === cur.row && c === cur.col) {
          const startLine = Math.max(0, Math.min(7, screen.cursorStart & 0x0f));
          const endLine = Math.max(startLine, Math.min(7, screen.cursorEnd & 0x0f));
          const curTop = y + Math.floor((startLine / 8) * cellH);
          const curHeight = Math.max(2, Math.ceil(((endLine - startLine + 1) / 8) * cellH));
          ctx.fillStyle = CGA_16_HEX[fg === bg ? 7 : fg];
          ctx.fillRect(x, curTop, cellW, curHeight);
        }
      }
    }

    ctx.restore();
  }, [cpu, version, isVga, screen.mode, screen.cols, screen.rows, screen.activePage, screen.textVersion, screen.vgaVersion, screen.cursorVisible, cursorOn]);

  const handleKeyDown = (e: React.KeyboardEvent<HTMLDivElement>) => {
    if (['F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10'].includes(e.key)) {
      return;
    }
    const mapped = mapDomKeyTo8086(e);
    if (!mapped) return;
    e.preventDefault();
    e.stopPropagation();
    cpu.pushKey(mapped);
    onKeySent?.();
  };

  const handleMouseEvent = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    const maxW = isVga ? 320 : 640;
    const maxH = 200;
    const x = Math.max(0, Math.min(maxW - 1, Math.floor(((e.clientX - rect.left) / rect.width) * maxW)));
    const y = Math.max(0, Math.min(maxH - 1, Math.floor(((e.clientY - rect.top) / rect.height) * maxH)));
    const buttons = e.buttons & 0x07;
    setMouseReadout({ x, y, buttons });
    cpu.setMouse(x, y, buttons);
  };

  const handleClearScreen = () => {
    if (isVga) {
      cpu.ram.fill(0, 0xa0000, 0xa0000 + 64000);
      screen.vgaVersion += 1;
    } else {
      const cols = screen.cols || 80;
      const rows = screen.rows || 25;
      const pageBase = 0xb8000 + (screen.activePage & 0x07) * 0x1000;
      for (let i = 0; i < cols * rows; i++) {
        cpu.ram[pageBase + i * 2] = 0x20;
        cpu.ram[pageBase + i * 2 + 1] = 0x07;
      }
      if (screen.cursors[screen.activePage]) {
        screen.cursors[screen.activePage].row = 0;
        screen.cursors[screen.activePage].col = 0;
      }
      screen.textVersion += 1;
    }
    onCpuMutate?.();
  };

  const handleCopyText = () => {
    const cols = screen.cols || 80;
    const rows = screen.rows || 25;
    const pageBase = 0xb8000 + (screen.activePage & 0x07) * 0x1000;
    const lines: string[] = [];
    for (let r = 0; r < rows; r++) {
      let line = '';
      for (let c = 0; c < cols; c++) {
        const ch = cpu.ram[pageBase + (r * cols + c) * 2] ?? 0x20;
        line += ch === 0 ? ' ' : cp437ToChar(ch);
      }
      lines.push(line.replace(/\s+$/, ''));
    }
    while (lines.length > 0 && lines[lines.length - 1] === '') lines.pop();
    navigator.clipboard?.writeText(lines.join('\n'));
    setCopiedFlash(true);
    window.setTimeout(() => setCopiedFlash(false), 1200);
  };

  const curPos = screen.cursors[screen.activePage] ?? { row: 0, col: 0 };

  return (
    <div
      ref={containerRef}
      tabIndex={0}
      onFocus={() => setFocused(true)}
      onBlur={() => setFocused(false)}
      onKeyDown={handleKeyDown}
      className={`win32-raised flex flex-col outline-none overflow-hidden ${
        isWaitingKey ? 'ring-2 ring-yellow-400' : ''
      }`}
      style={{ backgroundColor: 'var(--bg-panel)', color: 'var(--text-main)' }}
    >
      {/* Classic Win32 Popup Titlebar: original screen (80x25 chars) */}
      <div className="win32-titlebar flex items-center justify-between px-1.5 py-[3px] shrink-0">
        <div className="flex items-center gap-1.5 min-w-0">
          <Monitor className="w-3.5 h-3.5 shrink-0 text-white" />
          <span className="truncate">
            {isVga
              ? 'original screen (VGA 320x200x256)'
              : `original screen (${screen.cols}x${screen.rows} chars)`}
          </span>
        </div>
        <div className="flex items-center gap-0.5 shrink-0">
          {!isVga && (
            <span className="text-[10px] font-normal font-mono opacity-90 mr-1.5">
              pg:{screen.activePage} ({curPos.row},{curPos.col})
            </span>
          )}
          {onClose && (
            <button
              type="button"
              onClick={onClose}
              className="win32-winbtn"
              title="Close screen window"
              aria-label="Close screen window"
            >
              ×
            </button>
          )}
        </div>
      </div>

      {/* Black DOS CRT Canvas Area inside Sunken Win32 Bezel */}
      <div className="p-1 bg-[#000000] flex items-center justify-center overflow-auto">
        <canvas
          ref={canvasRef}
          onClick={() => containerRef.current?.focus()}
          onMouseMove={handleMouseEvent}
          onMouseDown={(e) => {
            containerRef.current?.focus();
            handleMouseEvent(e);
          }}
          onMouseUp={handleMouseEvent}
          onContextMenu={(e) => e.preventDefault()}
          style={{
            imageRendering: isVga ? 'pixelated' : 'auto',
            width: isVga ? (compact ? '360px' : '560px') : '100%',
            maxWidth: isVga ? '100%' : compact ? '600px' : '720px',
            aspectRatio: isVga ? '320 / 200' : undefined,
          }}
          className="block bg-black cursor-crosshair"
        />
      </div>

      {/* Classic Win32 Bottom Button Strip: clear | copy | keyboard input ready */}
      <div
        className="flex flex-wrap items-center justify-between gap-1.5 px-1.5 py-1 border-t text-[10px] select-none shrink-0"
        style={{
          backgroundColor: 'var(--bg-face)',
          borderColor: 'var(--border-main)',
        }}
      >
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={handleClearScreen}
            className="win32-btn px-2 py-0.5 text-[10px]"
            title="Clear video screen buffer"
          >
            clear
          </button>
          <button
            type="button"
            onClick={handleCopyText}
            className="win32-btn px-2 py-0.5 text-[10px]"
            title="Copy text screen contents to clipboard"
          >
            {copiedFlash ? 'copied!' : 'copy'}
          </button>
          <span
            className={`win32-sunken-thin px-1.5 py-0.5 font-mono text-[10px] ${
              isWaitingKey ? 'animate-pulse font-bold' : ''
            }`}
            style={{
              backgroundColor: isWaitingKey
                ? isClassic
                  ? '#ffff00'
                  : '#78350f'
                : focused
                ? isClassic
                  ? '#e6ffe6'
                  : '#064e3b'
                : 'var(--bg-panel)',
              color: isWaitingKey
                ? isClassic
                  ? '#800000'
                  : '#fde68a'
                : focused
                ? isClassic
                  ? '#006000'
                  : '#6ee7b7'
                : 'var(--text-muted)',
            }}
          >
            {isWaitingKey
              ? 'WAITING FOR KEY INPUT'
              : focused
              ? 'keyboard active'
              : 'keyboard input ready'}
          </span>
        </div>

        <span className="font-mono text-[10px]" style={{ color: 'var(--text-muted)' }}>
          mouse: {mouseReadout.x},{mouseReadout.y} b={mouseReadout.buttons}
        </span>
      </div>
    </div>
  );
};

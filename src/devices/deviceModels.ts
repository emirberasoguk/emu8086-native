import type { VirtualDeviceId } from '../core/types';
import { PortBus } from './portBus';

export function toSigned16(u: number): number {
  const w = u & 0xffff;
  return w > 0x7fff ? w - 0x10000 : w;
}

export function toSigned8(u: number): number {
  const b = u & 0xff;
  return b > 0x7f ? b - 0x100 : b;
}

export interface DeviceMetadata {
  id: VirtualDeviceId;
  title: string;
  executable: string;
  portsLabel: string;
  description: string;
}

export const DEVICE_METADATA: Record<VirtualDeviceId, DeviceMetadata> = {
  led_display: {
    id: 'led_display',
    title: 'LED Display',
    executable: 'LED_Display.exe',
    portsLabel: 'Ports 199..200 (Word)',
    description: '5-digit signed 7-segment display (-32768..+32767).',
  },
  traffic_lights: {
    id: 'traffic_lights',
    title: 'Traffic Lights',
    executable: 'Traffic_Lights.exe',
    portsLabel: 'Ports 4..5 (Word)',
    description: '4-way intersection with 12 lamps (bits 0..11) and animated cars.',
  },
  stepper_motor: {
    id: 'stepper_motor',
    title: 'Stepper Motor',
    executable: 'Stepper_motor.exe',
    portsLabel: 'Port 7 (Byte)',
    description: '3 stator coils (bits 0..2) + ready handshake bit 7 (80h).',
  },
  thermometer: {
    id: 'thermometer',
    title: 'Thermometer',
    executable: 'Thermometer.exe',
    portsLabel: 'Port 125 (In) / 127 (Out)',
    description: 'Signed °C temperature (-65..+120) on port 125; heater flame bit 0 on port 127.',
  },
  robot: {
    id: 'robot',
    title: 'Robot',
    executable: 'Robot.exe',
    portsLabel: 'Ports 9 (Cmd), 10 (Data), 11 (Status)',
    description: '9x6 grid arena with walls, lamps, and robot commands 0..6.',
  },
  printer: {
    id: 'printer',
    title: 'Printer',
    executable: 'Printer.exe',
    portsLabel: 'Port 130 (Byte)',
    description: 'Dot-matrix printer; writes 0 back to port 130 when ready.',
  },
  simple: {
    id: 'simple',
    title: 'Simple I/O',
    executable: 'Simple.exe',
    portsLabel: 'Port 110 (Byte), 112..113 (Word)',
    description: 'Bidirectional byte/word I/O port test bench.',
  },
  vga_state: {
    id: 'vga_state',
    title: 'VGA State',
    executable: 'VGA_STATE.exe',
    portsLabel: 'Port 986 / 03DAh (Byte)',
    description: 'Alternates vertical retrace status (00h / FFh) on port 03DAh.',
  },
};

export function resolveDeviceId(rawName: string): VirtualDeviceId | null {
  const cleaned = rawName
    .trim()
    .replace(/^["'#]+|["'#]+$/g, '')
    .split(/[\\/]/)
    .pop()
    ?.toLowerCase()
    .replace(/\.exe$/i, '');

  if (!cleaned) return null;

  switch (cleaned) {
    case 'led_display':
    case 'led':
      return 'led_display';
    case 'traffic_lights':
    case 'traffic':
      return 'traffic_lights';
    case 'stepper_motor':
    case 'stepper':
      return 'stepper_motor';
    case 'thermometer':
      return 'thermometer';
    case 'robot':
      return 'robot';
    case 'printer':
      return 'printer';
    case 'simple':
    case 'simple_io':
      return 'simple';
    case 'vga_state':
    case 'vga':
      return 'vga_state';
    default:
      return null;
  }
}

export function parseStartDirectives(source: string): VirtualDeviceId[] {
  const found: VirtualDeviceId[] = [];
  const seen = new Set<VirtualDeviceId>();
  const re = /#start=([^#\r\n]+)#/gi;
  let match: RegExpExecArray | null;
  while ((match = re.exec(source)) !== null) {
    const id = resolveDeviceId(match[1]);
    if (id && !seen.has(id)) {
      seen.add(id);
      found.push(id);
    }
  }
  return found;
}

export interface HeadlessDevice {
  readonly id: VirtualDeviceId;
  onActivate(): void;
  tick(dtMs: number): boolean;
  tickOnce(): boolean;
  reset(): void;
}

// ============================================================================
// 1. LED Display (Ports 199..200, Signed 16-bit Word)
// ============================================================================

export class LedDisplayModel implements HeadlessDevice {
  readonly id: VirtualDeviceId = 'led_display';
  static readonly POLL_INTERVAL_MS = 300;

  rawWord = 0;
  value = 0;
  isNegative = false;
  digits: [number, number, number, number, number] = [0, 0, 0, 0, 0];

  private accMs = 0;

  constructor(private readonly bus: PortBus) {}

  onActivate(): void {
    this.tickOnce();
  }

  tick(dtMs: number): boolean {
    this.accMs += dtMs;
    let changed = false;
    while (this.accMs >= LedDisplayModel.POLL_INTERVAL_MS) {
      this.accMs -= LedDisplayModel.POLL_INTERVAL_MS;
      if (this.tickOnce()) changed = true;
    }
    return changed;
  }

  tickOnce(): boolean {
    const raw = this.bus.readWord(199);
    const signed = toSigned16(raw);
    const changed = raw !== this.rawWord || signed !== this.value;
    this.rawWord = raw;
    this.value = signed;
    this.isNegative = signed < 0;

    let absVal = Math.abs(signed);
    const d0 = absVal % 10;
    absVal = Math.floor(absVal / 10);
    const d1 = absVal % 10;
    absVal = Math.floor(absVal / 10);
    const d2 = absVal % 10;
    absVal = Math.floor(absVal / 10);
    const d3 = absVal % 10;
    absVal = Math.floor(absVal / 10);
    const d4 = absVal % 10;
    this.digits = [d4, d3, d2, d1, d0];
    return changed;
  }

  reset(): void {
    this.accMs = 0;
    this.rawWord = 0;
    this.value = 0;
    this.isNegative = false;
    this.digits = [0, 0, 0, 0, 0];
  }
}

// ============================================================================
// 2. Traffic Lights (Ports 4..5, 12 Lamps + 4 Cars)
// ============================================================================

export type TrafficLane = 'B_T' | 'R_L' | 'T_B' | 'L_R';
export type TrafficLampColor = 'red' | 'yellow' | 'green';

export interface TrafficLampSpec {
  bit: number;
  lane: TrafficLane;
  color: TrafficLampColor;
  x: number;
  y: number;
}

export const TRAFFIC_LAMPS: readonly TrafficLampSpec[] = [
  { bit: 0, lane: 'B_T', color: 'red', x: 145, y: 134 },
  { bit: 1, lane: 'B_T', color: 'yellow', x: 145, y: 146 },
  { bit: 2, lane: 'B_T', color: 'green', x: 145, y: 158 },
  { bit: 3, lane: 'R_L', color: 'red', x: 159, y: 58 },
  { bit: 4, lane: 'R_L', color: 'yellow', x: 170, y: 58 },
  { bit: 5, lane: 'R_L', color: 'green', x: 182, y: 58 },
  { bit: 6, lane: 'T_B', color: 'red', x: 78, y: 43 },
  { bit: 7, lane: 'T_B', color: 'yellow', x: 78, y: 32 },
  { bit: 8, lane: 'T_B', color: 'green', x: 78, y: 20 },
  { bit: 9, lane: 'L_R', color: 'red', x: 64, y: 120 },
  { bit: 10, lane: 'L_R', color: 'yellow', x: 52, y: 120 },
  { bit: 11, lane: 'L_R', color: 'green', x: 40, y: 120 },
];

export interface CarState {
  left: number;
  top: number;
  width: number;
  height: number;
  stopped: boolean;
}

export class TrafficLightsModel implements HeadlessDevice {
  readonly id: VirtualDeviceId = 'traffic_lights';
  static readonly CANVAS_WIDTH = 218;
  static readonly CANVAS_HEIGHT = 194;
  static readonly POLL_INTERVAL_MS = 111;
  static readonly CAR_INTERVAL_MS = 50;
  static readonly CAR_SPEED_PX = 5;

  wordValue = 0;
  bits = 0;
  cars: Record<TrafficLane, CarState> = this.initialCars();

  private pollAccMs = 0;
  private carAccMs = 0;

  constructor(private readonly bus: PortBus) {}

  private initialCars(): Record<TrafficLane, CarState> {
    return {
      B_T: { left: 118, top: 165, width: 16, height: 24, stopped: false },
      R_L: { left: 185, top: 68, width: 24, height: 16, stopped: false },
      T_B: { left: 84, top: 5, width: 16, height: 24, stopped: false },
      L_R: { left: 5, top: 104, width: 24, height: 16, stopped: false },
    };
  }

  isLampOn(bit: number): boolean {
    return (this.bits & (1 << bit)) !== 0;
  }

  onActivate(): void {
    this.pollLights();
  }

  tick(dtMs: number): boolean {
    let changed = false;

    this.pollAccMs += dtMs;
    while (this.pollAccMs >= TrafficLightsModel.POLL_INTERVAL_MS) {
      this.pollAccMs -= TrafficLightsModel.POLL_INTERVAL_MS;
      if (this.pollLights()) changed = true;
    }

    this.carAccMs += dtMs;
    while (this.carAccMs >= TrafficLightsModel.CAR_INTERVAL_MS) {
      this.carAccMs -= TrafficLightsModel.CAR_INTERVAL_MS;
      if (this.stepCars()) changed = true;
    }

    return changed;
  }

  tickOnce(): boolean {
    const lightsChanged = this.pollLights();
    const carsMoved = this.stepCars();
    return lightsChanged || carsMoved;
  }

  private pollLights(): boolean {
    const w = this.bus.readWord(4);
    const b = w & 0x0fff;
    const changed = w !== this.wordValue || b !== this.bits;
    this.wordValue = w;
    this.bits = b;
    return changed;
  }

  private stepCars(): boolean {
    let anyMoved = false;
    const step = TrafficLightsModel.CAR_SPEED_PX;
    const W = TrafficLightsModel.CANVAS_WIDTH;
    const H = TrafficLightsModel.CANVAS_HEIGHT;

    // B_T: moves upward (-top); bit 2 == 0 stops if top in [134, 140]
    const stopBT = !this.isLampOn(2);
    const bt = this.cars.B_T;
    if (stopBT && bt.top >= 134 && bt.top <= 140) {
      if (!bt.stopped) {
        bt.stopped = true;
        anyMoved = true;
      }
    } else {
      bt.stopped = false;
      bt.top -= step;
      if (bt.top < -bt.height - 10) bt.top = H + 10;
      anyMoved = true;
    }

    // R_L: moves leftward (-left); bit 5 == 0 stops if left in [159, 165]
    const stopRL = !this.isLampOn(5);
    const rl = this.cars.R_L;
    if (stopRL && rl.left >= 159 && rl.left <= 165) {
      if (!rl.stopped) {
        rl.stopped = true;
        anyMoved = true;
      }
    } else {
      rl.stopped = false;
      rl.left -= step;
      if (rl.left < -rl.width - 10) rl.left = W + 10;
      anyMoved = true;
    }

    // T_B: moves downward (+top); bit 8 == 0 stops if (top + height) in [37, 43]
    const stopTB = !this.isLampOn(8);
    const tb = this.cars.T_B;
    const tbBottom = tb.top + tb.height;
    if (stopTB && tbBottom >= 37 && tbBottom <= 43) {
      if (!tb.stopped) {
        tb.stopped = true;
        anyMoved = true;
      }
    } else {
      tb.stopped = false;
      tb.top += step;
      if (tb.top > H + 10) tb.top = -tb.height - 10;
      anyMoved = true;
    }

    // L_R: moves rightward (+left); bit 11 == 0 stops if (left + width) in [58, 64]
    const stopLR = !this.isLampOn(11);
    const lr = this.cars.L_R;
    const lrRight = lr.left + lr.width;
    if (stopLR && lrRight >= 58 && lrRight <= 64) {
      if (!lr.stopped) {
        lr.stopped = true;
        anyMoved = true;
      }
    } else {
      lr.stopped = false;
      lr.left += step;
      if (lr.left > W + 10) lr.left = -lr.width - 10;
      anyMoved = true;
    }

    return anyMoved;
  }

  reset(): void {
    this.pollAccMs = 0;
    this.carAccMs = 0;
    this.wordValue = 0;
    this.bits = 0;
    this.cars = this.initialCars();
  }
}

// ============================================================================
// 3. Stepper Motor (Port 7, 8x4 Rotor Table + 32-Pos Dot + Bit-7 Handshake)
// ============================================================================

export type RotorIndex = 0 | 1 | 2 | 3;

export const STEPPER_TRANSITION_TABLE: ReadonlyArray<
  ReadonlyArray<readonly [RotorIndex, number]>
> = [
  // uTEMP = 0 (000b)
  [
    [0, 0],
    [1, 0],
    [2, 0],
    [3, 0],
  ],
  // uTEMP = 1 (001b)
  [
    [1, 2],
    [1, 0],
    [1, 1],
    [1, -1],
  ],
  // uTEMP = 2 (010b)
  [
    [0, 0],
    [1, 0],
    [0, -1],
    [0, 1],
  ],
  // uTEMP = 3 (011b)
  [
    [3, -1],
    [3, 1],
    [3, -2],
    [3, 0],
  ],
  // uTEMP = 4 (100b)
  [
    [1, -2],
    [1, 0],
    [1, 1],
    [1, -1],
  ],
  // uTEMP = 5 (101b)
  [
    [0, 0],
    [1, 0],
    [1, 1],
    [1, -1],
  ],
  // uTEMP = 6 (110b)
  [
    [2, 1],
    [2, -1],
    [2, 0],
    [2, 2],
  ],
  // uTEMP = 7 (111b)
  [
    [0, 0],
    [1, 0],
    [0, -1],
    [0, 1],
  ],
];

export const STEPPER_DOT_POSITIONS: ReadonlyArray<readonly [number, number]> = [
  [43, 86],
  [34, 85],
  [26, 83],
  [20, 78],
  [14, 74],
  [8, 67],
  [4, 59],
  [2, 52],
  [1, 44],
  [2, 36],
  [3, 27],
  [7, 20],
  [13, 14],
  [19, 9],
  [26, 5],
  [34, 2],
  [42, 2],
  [50, 2],
  [58, 5],
  [65, 9],
  [71, 14],
  [77, 20],
  [81, 27],
  [84, 35],
  [85, 43],
  [84, 51],
  [81, 60],
  [77, 67],
  [73, 73],
  [66, 78],
  [58, 82],
  [51, 85],
];

export class StepperMotorModel implements HeadlessDevice {
  readonly id: VirtualDeviceId = 'stepper_motor';
  static readonly POLL_INTERVAL_MS = 107;

  rotorState: RotorIndex = 0;
  dotPos = 0;
  coilBits = 0;
  lastMoves = 0;
  stepCount = 0;
  ready = true;
  statusRegister = 0x80;
  statusRegisterPrev = 0x80;

  private accMs = 0;

  constructor(private readonly bus: PortBus) {}

  get directionText(): '->' | '<-' | '-' {
    if (this.lastMoves > 0) return '->';
    if (this.lastMoves < 0) return '<-';
    return '-';
  }

  get dotCoords(): readonly [number, number] {
    return STEPPER_DOT_POSITIONS[this.dotPos] ?? STEPPER_DOT_POSITIONS[0];
  }

  onActivate(): void {
    this.initPortHandshake();
  }

  private initPortHandshake(): void {
    // Matches Form_Load -> update_DEVICE: sets bit 7 (80h) on port 7 and prev = 80h
    const current = this.bus.readByte(7);
    const uTemp = current & 0x07;
    this.coilBits = uTemp;
    const withReady = (current | 0x80) & 0xff;
    this.statusRegister = withReady;
    this.statusRegisterPrev = withReady;
    this.ready = true;
    this.bus.writeByte(7, withReady);
  }

  tick(dtMs: number): boolean {
    this.accMs += dtMs;
    let changed = false;
    while (this.accMs >= StepperMotorModel.POLL_INTERVAL_MS) {
      this.accMs -= StepperMotorModel.POLL_INTERVAL_MS;
      if (this.tickOnce()) changed = true;
    }
    return changed;
  }

  tickOnce(): boolean {
    const val = this.bus.readByte(7);
    if (val === this.statusRegisterPrev) {
      return false;
    }

    this.ready = false;
    const uTemp = val & 0x07;
    this.coilBits = uTemp;

    const [iNew, iMoves] = STEPPER_TRANSITION_TABLE[uTemp][this.rotorState];
    this.rotorState = iNew;
    this.lastMoves = iMoves;
    this.dotPos = (((this.dotPos + iMoves) % 32) + 32) % 32;
    if (iMoves !== 0) {
      this.stepCount += 1;
    }

    const outByte = (val | 0x80) & 0xff;
    this.statusRegister = outByte;
    this.statusRegisterPrev = outByte;
    this.bus.writeByte(7, outByte);
    this.ready = true;
    return true;
  }

  reset(): void {
    this.accMs = 0;
    this.rotorState = 0;
    this.dotPos = 0;
    this.coilBits = 0;
    this.lastMoves = 0;
    this.stepCount = 0;
    this.ready = true;
    this.statusRegister = 0x80;
    this.statusRegisterPrev = 0x80;
  }
}

// ============================================================================
// 4. Thermometer (Ports 125 & 127)
// ============================================================================

export function getMercuryHeightPx(tempC: number): number {
  for (let i = 0; i <= 315; i++) {
    const threshold = -65 + i * 0.587;
    if (threshold >= tempC) {
      return i;
    }
  }
  return 315;
}

export class ThermometerModel implements HeadlessDevice {
  readonly id: VirtualDeviceId = 'thermometer';
  static readonly MIN_TEMP = -65;
  static readonly MAX_TEMP = 120;
  static readonly PORT127_POLL_MS = 20;
  static readonly HEAT_INTERVAL_MS = 200;
  static readonly COOL_INTERVAL_MS = 1000;
  static readonly ANIM_INTERVAL_MS = 500;

  temperature = 0;
  airTemperature = 0;
  isFlame = true;
  flameBlink = true;

  private port127AccMs = 0;
  private tempAccMs = 0;
  private animAccMs = 0;

  constructor(private readonly bus: PortBus) {}

  onActivate(): void {
    this.isFlame = true;
    this.bus.writeByte(127, 1);
    this.writeTemperaturePort();
  }

  setTemperature(tempC: number): boolean {
    const t = Math.trunc(tempC);
    if (t < ThermometerModel.MIN_TEMP || t > ThermometerModel.MAX_TEMP) {
      return false;
    }
    const changed = t !== this.temperature;
    this.temperature = t;
    this.writeTemperaturePort();
    return changed;
  }

  setAirTemperature(tempC: number): void {
    const t = Math.trunc(tempC);
    this.airTemperature = Math.max(
      ThermometerModel.MIN_TEMP,
      Math.min(ThermometerModel.MAX_TEMP, t),
    );
  }

  setFlame(on: boolean, syncPort127 = false): boolean {
    const changed = this.isFlame !== on;
    if (changed) {
      this.isFlame = on;
      this.tempAccMs = 0;
      if (!on) this.flameBlink = false;
      else this.flameBlink = true;
    }
    if (syncPort127) {
      this.bus.writeByte(127, on ? 1 : 0);
    }
    return changed;
  }

  toggleFlame(): void {
    this.setFlame(!this.isFlame, true);
  }

  get port125Byte(): number {
    return this.temperature >= 0 ? this.temperature & 0xff : (256 + this.temperature) & 0xff;
  }

  private writeTemperaturePort(): void {
    this.bus.writeByte(125, this.port125Byte);
  }

  private pollPort127(): boolean {
    const m = this.bus.readByte(127);
    return this.setFlame((m & 1) === 1, false);
  }

  private stepThermal(): boolean {
    if (this.isFlame) {
      if (this.temperature < ThermometerModel.MAX_TEMP) {
        return this.setTemperature(this.temperature + 1);
      }
      return false;
    }

    if (this.temperature > this.airTemperature) {
      return this.setTemperature(this.temperature - 1);
    }
    if (this.temperature < this.airTemperature) {
      return this.setTemperature(this.temperature + 1);
    }
    return false;
  }

  tick(dtMs: number): boolean {
    let changed = false;

    this.port127AccMs += dtMs;
    while (this.port127AccMs >= ThermometerModel.PORT127_POLL_MS) {
      this.port127AccMs -= ThermometerModel.PORT127_POLL_MS;
      if (this.pollPort127()) changed = true;
    }

    const thermalPeriod = this.isFlame
      ? ThermometerModel.HEAT_INTERVAL_MS
      : ThermometerModel.COOL_INTERVAL_MS;

    this.tempAccMs += dtMs;
    while (this.tempAccMs >= thermalPeriod) {
      this.tempAccMs -= thermalPeriod;
      if (this.stepThermal()) changed = true;
    }

    this.animAccMs += dtMs;
    while (this.animAccMs >= ThermometerModel.ANIM_INTERVAL_MS) {
      this.animAccMs -= ThermometerModel.ANIM_INTERVAL_MS;
      if (this.isFlame) {
        this.flameBlink = !this.flameBlink;
        changed = true;
      }
    }

    return changed;
  }

  tickOnce(): boolean {
    const flameChanged = this.pollPort127();
    const tempChanged = this.stepThermal();
    if (this.isFlame) this.flameBlink = !this.flameBlink;
    return flameChanged || tempChanged;
  }

  reset(): void {
    this.port127AccMs = 0;
    this.tempAccMs = 0;
    this.animAccMs = 0;
    this.temperature = 0;
    this.airTemperature = 0;
    this.isFlame = true;
    this.flameBlink = true;
  }
}

// ============================================================================
// 5. Robot (Ports 9, 10, 11 — 9x6 Grid Arena)
// ============================================================================

export const ROBOT_GRID_WIDTH = 9;
export const ROBOT_GRID_HEIGHT = 6;

export const ROBOT_CELL = {
  EMPTY: 0,
  ROBOT_0: 1,
  ROBOT_90: 2,
  ROBOT_180: 3,
  ROBOT_270: 4,
  WALL: 7,
  LAMP_ON: 10,
  LAMP_OFF: 11,
} as const;

export type RobotCellId = (typeof ROBOT_CELL)[keyof typeof ROBOT_CELL];
export type RobotDirection = 0 | 90 | 180 | 270;

export const DEFAULT_ROBOT_MAP: readonly number[] = [
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0b, 0x00, // y=0
  0x00, 0x0b, 0x00, 0x00, 0x07, 0x00, 0x00, 0x00, 0x07, // y=1
  0x0b, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, // y=2
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // y=3
  0x00, 0x00, 0x07, 0x00, 0x00, 0x00, 0x00, 0x0b, 0x00, // y=4
  0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // y=5
];

function directionToCellId(dir: RobotDirection): RobotCellId {
  switch (dir) {
    case 0:
      return ROBOT_CELL.ROBOT_0;
    case 90:
      return ROBOT_CELL.ROBOT_90;
    case 180:
      return ROBOT_CELL.ROBOT_180;
    case 270:
      return ROBOT_CELL.ROBOT_270;
  }
}

function cellIdToDirection(cell: number): RobotDirection | null {
  switch (cell) {
    case ROBOT_CELL.ROBOT_0:
      return 0;
    case ROBOT_CELL.ROBOT_90:
      return 90;
    case ROBOT_CELL.ROBOT_180:
      return 180;
    case ROBOT_CELL.ROBOT_270:
      return 270;
    default:
      return null;
  }
}

export class RobotModel implements HeadlessDevice {
  readonly id: VirtualDeviceId = 'robot';
  static readonly POLL_INTERVAL_MS = 117;
  static readonly MOVE_DURATION_MS = 32;
  static readonly TURN_DURATION_MS = 250;

  grid: number[] = [...DEFAULT_ROBOT_MAP];
  robotX = 3;
  robotY = 2;
  direction: RobotDirection = 90;
  visualAngle: number = 90;
  moveOffsetPx: { x: number; y: number } = { x: 0, y: 0 };

  commandRegister = 0;
  dataRegister = 0;
  statusRegister = 0;

  private pollAccMs = 0;
  private animType: 'none' | 'move' | 'turn_left' | 'turn_right' = 'none';
  private animElapsedMs = 0;
  private moveDelta: { dx: number; dy: number } = { dx: 0, dy: 0 };

  constructor(private readonly bus: PortBus) {
    this.syncRobotFromGrid();
  }

  get hasDataReady(): boolean {
    return (this.statusRegister & 0x01) !== 0;
  }

  get isBusy(): boolean {
    return (this.statusRegister & 0x02) !== 0;
  }

  get hasError(): boolean {
    return (this.statusRegister & 0x04) !== 0;
  }

  getCell(x: number, y: number): number {
    if (x < 0 || x >= ROBOT_GRID_WIDTH || y < 0 || y >= ROBOT_GRID_HEIGHT) {
      return ROBOT_CELL.WALL;
    }
    return this.grid[y * ROBOT_GRID_WIDTH + x];
  }

  setCell(x: number, y: number, cell: RobotCellId): void {
    if (x < 0 || x >= ROBOT_GRID_WIDTH || y < 0 || y >= ROBOT_GRID_HEIGHT) return;
    const dir = cellIdToDirection(cell);
    if (dir !== null) {
      for (let i = 0; i < this.grid.length; i++) {
        if (cellIdToDirection(this.grid[i]) !== null) {
          this.grid[i] = ROBOT_CELL.EMPTY;
        }
      }
      this.grid[y * ROBOT_GRID_WIDTH + x] = cell;
      this.robotX = x;
      this.robotY = y;
      this.direction = dir;
      this.visualAngle = dir;
      return;
    }
    // Don't overwrite the robot silently unless replacing with another cell and finding fallback
    if (cellIdToDirection(this.grid[y * ROBOT_GRID_WIDTH + x]) !== null) {
      return;
    }
    this.grid[y * ROBOT_GRID_WIDTH + x] = cell;
  }

  cycleCell(x: number, y: number): void {
    if (x < 0 || x >= ROBOT_GRID_WIDTH || y < 0 || y >= ROBOT_GRID_HEIGHT) return;
    const cur = this.getCell(x, y);
    const dir = cellIdToDirection(cur);
    if (dir !== null) {
      const nextDir = ((dir + 90) % 360) as RobotDirection;
      this.direction = nextDir;
      this.visualAngle = nextDir;
      this.grid[y * ROBOT_GRID_WIDTH + x] = directionToCellId(nextDir);
      return;
    }
    let next: RobotCellId = ROBOT_CELL.WALL;
    if (cur === ROBOT_CELL.EMPTY) next = ROBOT_CELL.WALL;
    else if (cur === ROBOT_CELL.WALL) next = ROBOT_CELL.LAMP_OFF;
    else if (cur === ROBOT_CELL.LAMP_OFF) next = ROBOT_CELL.LAMP_ON;
    else if (cur === ROBOT_CELL.LAMP_ON) next = ROBOT_CELL.EMPTY;
    this.grid[y * ROBOT_GRID_WIDTH + x] = next;
  }

  exportMapBytes(): Uint8Array {
    return Uint8Array.from(this.grid);
  }

  importMapBytes(bytes: ArrayLike<number>): void {
    if (bytes.length < 54) return;
    for (let i = 0; i < 54; i++) {
      this.grid[i] = bytes[i] & 0xff;
    }
    this.syncRobotFromGrid();
  }

  private syncRobotFromGrid(): void {
    for (let y = 0; y < ROBOT_GRID_HEIGHT; y++) {
      for (let x = 0; x < ROBOT_GRID_WIDTH; x++) {
        const cell = this.grid[y * ROBOT_GRID_WIDTH + x];
        const dir = cellIdToDirection(cell);
        if (dir !== null) {
          this.robotX = x;
          this.robotY = y;
          this.direction = dir;
          this.visualAngle = dir;
          return;
        }
      }
    }
  }

  onActivate(): void {
    this.commandRegister = this.bus.readByte(9);
    this.dataRegister = this.bus.readByte(10);
    this.bus.writeByte(11, this.statusRegister);
  }

  private frontCoords(): { x: number; y: number; dx: number; dy: number } {
    let dx = 0;
    let dy = 0;
    switch (this.direction) {
      case 0:
        dx = 1;
        break;
      case 90:
        dy = -1;
        break;
      case 180:
        dx = -1;
        break;
      case 270:
        dy = 1;
        break;
    }
    return { x: this.robotX + dx, y: this.robotY + dy, dx, dy };
  }

  private writeStatus(): void {
    this.bus.writeByte(11, this.statusRegister & 0xff);
  }

  private setBusy(busy: boolean): void {
    if (busy) this.statusRegister |= 0x02;
    else this.statusRegister &= ~0x02;
  }

  private setError(err: boolean): void {
    if (err) this.statusRegister |= 0x04;
    else this.statusRegister &= ~0x04;
  }

  private executeCommand(cmd: number): void {
    if (cmd === 0) return;

    if (this.isBusy) {
      this.setError(true);
      this.writeStatus();
      return;
    }

    // Clear error bit at start of accepted do_ROBOT_COMMAND
    this.setError(false);

    switch (cmd) {
      case 1: {
        // Move forward 1 cell
        const { x: tx, y: ty, dx, dy } = this.frontCoords();
        if (
          tx < 0 ||
          tx >= ROBOT_GRID_WIDTH ||
          ty < 0 ||
          ty >= ROBOT_GRID_HEIGHT ||
          this.getCell(tx, ty) !== ROBOT_CELL.EMPTY
        ) {
          this.setError(true);
          this.writeStatus();
          return;
        }

        const oldIdx = this.robotY * ROBOT_GRID_WIDTH + this.robotX;
        const newIdx = ty * ROBOT_GRID_WIDTH + tx;
        this.grid[oldIdx] = ROBOT_CELL.EMPTY;
        this.grid[newIdx] = directionToCellId(this.direction);
        this.robotX = tx;
        this.robotY = ty;

        this.animType = 'move';
        this.animElapsedMs = 0;
        this.moveDelta = { dx, dy };
        this.moveOffsetPx = { x: -dx * 32, y: -dy * 32 };
        this.setBusy(true);
        this.writeStatus();
        return;
      }

      case 2: {
        // Turn left (+90 deg CCW)
        this.direction = ((this.direction + 90) % 360) as RobotDirection;
        this.grid[this.robotY * ROBOT_GRID_WIDTH + this.robotX] = directionToCellId(
          this.direction,
        );
        this.visualAngle = (this.direction - 45 + 360) % 360;
        this.animType = 'turn_left';
        this.animElapsedMs = 0;
        this.setBusy(true);
        this.writeStatus();
        return;
      }

      case 3: {
        // Turn right (-90 deg CW)
        this.direction = ((this.direction + 270) % 360) as RobotDirection;
        this.grid[this.robotY * ROBOT_GRID_WIDTH + this.robotX] = directionToCellId(
          this.direction,
        );
        this.visualAngle = (this.direction + 45) % 360;
        this.animType = 'turn_right';
        this.animElapsedMs = 0;
        this.setBusy(true);
        this.writeStatus();
        return;
      }

      case 4: {
        // Examine cell in front
        const { x: tx, y: ty } = this.frontCoords();
        let result = 255;
        if (tx >= 0 && tx < ROBOT_GRID_WIDTH && ty >= 0 && ty < ROBOT_GRID_HEIGHT) {
          const cell = this.getCell(tx, ty);
          if (cell === ROBOT_CELL.EMPTY) result = 0;
          else if (cell === ROBOT_CELL.LAMP_ON) result = 7;
          else if (cell === ROBOT_CELL.LAMP_OFF) result = 8;
          else result = 255;
        }
        this.dataRegister = result;
        this.bus.writeByte(10, result);
        // Bit 0 stays 1 forever after first examine (exact VB6 quirk)
        this.statusRegister |= 0x01;
        this.setBusy(false);
        this.writeStatus();
        return;
      }

      case 5: {
        // Switch ON lamp in front
        const { x: tx, y: ty } = this.frontCoords();
        if (
          tx >= 0 &&
          tx < ROBOT_GRID_WIDTH &&
          ty >= 0 &&
          ty < ROBOT_GRID_HEIGHT &&
          this.getCell(tx, ty) === ROBOT_CELL.LAMP_OFF
        ) {
          this.grid[ty * ROBOT_GRID_WIDTH + tx] = ROBOT_CELL.LAMP_ON;
          this.writeStatus();
        } else {
          this.setError(true);
          this.writeStatus();
        }
        return;
      }

      case 6: {
        // Switch OFF lamp in front
        const { x: tx, y: ty } = this.frontCoords();
        if (
          tx >= 0 &&
          tx < ROBOT_GRID_WIDTH &&
          ty >= 0 &&
          ty < ROBOT_GRID_HEIGHT &&
          this.getCell(tx, ty) === ROBOT_CELL.LAMP_ON
        ) {
          this.grid[ty * ROBOT_GRID_WIDTH + tx] = ROBOT_CELL.LAMP_OFF;
          this.writeStatus();
        } else {
          this.setError(true);
          this.writeStatus();
        }
        return;
      }

      default: {
        this.setError(true);
        this.writeStatus();
      }
    }
  }

  private advanceAnimation(dtMs: number): boolean {
    if (this.animType === 'none') return false;

    this.animElapsedMs += dtMs;
    if (this.animType === 'move') {
      if (this.animElapsedMs >= RobotModel.MOVE_DURATION_MS) {
        this.animType = 'none';
        this.moveOffsetPx = { x: 0, y: 0 };
        this.setBusy(false);
        this.writeStatus();
      } else {
        const remaining = RobotModel.MOVE_DURATION_MS - this.animElapsedMs;
        this.moveOffsetPx = {
          x: -this.moveDelta.dx * remaining,
          y: -this.moveDelta.dy * remaining,
        };
      }
      return true;
    }

    // turn_left or turn_right (250 ms)
    if (this.animElapsedMs >= RobotModel.TURN_DURATION_MS) {
      this.animType = 'none';
      this.visualAngle = this.direction;
      this.setBusy(false);
      this.writeStatus();
      return true;
    }

    return false;
  }

  tick(dtMs: number): boolean {
    let changed = this.advanceAnimation(dtMs);

    this.pollAccMs += dtMs;
    while (this.pollAccMs >= RobotModel.POLL_INTERVAL_MS) {
      this.pollAccMs -= RobotModel.POLL_INTERVAL_MS;
      const byteT = this.bus.readByte(9);
      if (byteT !== this.commandRegister) {
        this.commandRegister = byteT;
        this.executeCommand(byteT);
        changed = true;
      }
    }

    return changed;
  }

  tickOnce(completeAnimations = true): boolean {
    let changed = false;
    if (completeAnimations && this.animType !== 'none') {
      this.advanceAnimation(1000);
      changed = true;
    }

    const byteT = this.bus.readByte(9);
    if (byteT !== this.commandRegister) {
      this.commandRegister = byteT;
      this.executeCommand(byteT);
      changed = true;
    }

    if (completeAnimations && this.animType !== 'none') {
      this.advanceAnimation(1000);
      changed = true;
    }
    return changed;
  }

  resetMap(): void {
    this.grid = [...DEFAULT_ROBOT_MAP];
    this.syncRobotFromGrid();
    this.animType = 'none';
    this.animElapsedMs = 0;
    this.moveOffsetPx = { x: 0, y: 0 };
    this.commandRegister = 0;
    this.dataRegister = 0;
    this.statusRegister = 0;
    this.bus.writeByte(9, 0);
    this.bus.writeByte(10, 0);
    this.bus.writeByte(11, 0);
  }

  reset(): void {
    this.pollAccMs = 0;
    this.grid = [...DEFAULT_ROBOT_MAP];
    this.syncRobotFromGrid();
    this.animType = 'none';
    this.animElapsedMs = 0;
    this.moveOffsetPx = { x: 0, y: 0 };
    this.commandRegister = 0;
    this.dataRegister = 0;
    this.statusRegister = 0;
  }
}

// ============================================================================
// 6. Printer (Port 130, Handshaked Byte)
// ============================================================================

export class PrinterModel implements HeadlessDevice {
  readonly id: VirtualDeviceId = 'printer';
  static readonly POLL_INTERVAL_MS = 200;
  static readonly MAX_COLS = 80;

  lines: string[] = [''];
  cursorRow = 0;
  cursorCol = 0;
  pageCount = 1;
  beepCount = 0;
  lastBeepTimestamp = 0;
  totalChars = 0;

  private accMs = 0;

  constructor(private readonly bus: PortBus) {}

  get text(): string {
    return this.lines.join('\n');
  }

  onActivate(): void {
    this.tickOnce();
  }

  clear(): void {
    this.lines = [''];
    this.cursorRow = 0;
    this.cursorCol = 0;
    this.pageCount += 1;
  }

  printByte(byteChar: number): void {
    const code = byteChar & 0xff;
    if (code === 0) return;

    if (code === 7) {
      // BEL
      this.beepCount += 1;
      this.lastBeepTimestamp = Date.now();
      return;
    }

    if (code === 9) {
      // TAB: VB6 frmPrinter outputs 4 newlines
      for (let i = 0; i < 4; i++) {
        this.newline();
      }
      return;
    }

    if (code === 12) {
      // FF: new page
      this.clear();
      return;
    }

    if (code === 13) {
      // CR: CurrentX = 0 without line feed
      this.cursorCol = 0;
      return;
    }

    if (code === 10) {
      // LF: advance line
      this.newline();
      return;
    }

    // Wrap check before printing printable/other character
    if (this.cursorCol >= PrinterModel.MAX_COLS) {
      this.newline();
    }

    const ch = String.fromCharCode(code);
    const curLine = this.lines[this.cursorRow] ?? '';
    if (this.cursorCol >= curLine.length) {
      const padded = curLine.padEnd(this.cursorCol, ' ');
      this.lines[this.cursorRow] = padded + ch;
    } else {
      this.lines[this.cursorRow] =
        curLine.slice(0, this.cursorCol) + ch + curLine.slice(this.cursorCol + 1);
    }
    this.cursorCol += 1;
    this.totalChars += 1;
  }

  private newline(): void {
    this.cursorRow += 1;
    this.cursorCol = 0;
    while (this.lines.length <= this.cursorRow) {
      this.lines.push('');
    }
  }

  tick(dtMs: number): boolean {
    this.accMs += dtMs;
    let changed = false;
    while (this.accMs >= PrinterModel.POLL_INTERVAL_MS) {
      this.accMs -= PrinterModel.POLL_INTERVAL_MS;
      if (this.tickOnce()) changed = true;
    }
    return changed;
  }

  tickOnce(): boolean {
    const byteChar = this.bus.readByte(130);
    if (byteChar === 0) return false;
    this.printByte(byteChar);
    this.bus.writeByte(130, 0);
    return true;
  }

  reset(): void {
    this.accMs = 0;
    this.lines = [''];
    this.cursorRow = 0;
    this.cursorCol = 0;
    this.pageCount = 1;
    this.beepCount = 0;
    this.lastBeepTimestamp = 0;
    this.totalChars = 0;
  }
}

// ============================================================================
// 7. Simple I/O (Port 110 Byte, Ports 112..113 Word)
// ============================================================================

export function parseNumericInput(raw: string): number | null {
  const s = raw.trim();
  if (!s) return null;
  if (/^-?0x[0-9a-f]+$/i.test(s)) {
    const sign = s.startsWith('-') ? -1 : 1;
    const body = s.replace(/^-?0x/i, '');
    return sign * parseInt(body, 16);
  }
  if (/^-?[0-9a-f]+h$/i.test(s)) {
    const sign = s.startsWith('-') ? -1 : 1;
    const body = s.replace(/^-/, '').slice(0, -1);
    return sign * parseInt(body, 16);
  }
  if (/^-?\d+$/.test(s)) {
    return parseInt(s, 10);
  }
  return null;
}

export class SimpleIoModel implements HeadlessDevice {
  readonly id: VirtualDeviceId = 'simple';
  static readonly POLL_INTERVAL_MS = 100;

  byte110 = 0;
  word112 = 0;
  signedWord112 = 0;

  private accMs = 0;

  constructor(private readonly bus: PortBus) {}

  onActivate(): void {
    this.tickOnce();
  }

  writeByte110(value: number): void {
    this.bus.writeByte(110, value);
    this.tickOnce();
  }

  writeWord112(value: number): void {
    this.bus.writeWord(112, value);
    this.tickOnce();
  }

  tick(dtMs: number): boolean {
    this.accMs += dtMs;
    let changed = false;
    while (this.accMs >= SimpleIoModel.POLL_INTERVAL_MS) {
      this.accMs -= SimpleIoModel.POLL_INTERVAL_MS;
      if (this.tickOnce()) changed = true;
    }
    return changed;
  }

  tickOnce(): boolean {
    const b = this.bus.readByte(110);
    const w = this.bus.readWord(112);
    const sw = toSigned16(w);
    const changed = b !== this.byte110 || w !== this.word112;
    this.byte110 = b;
    this.word112 = w;
    this.signedWord112 = sw;
    return changed;
  }

  reset(): void {
    this.accMs = 0;
    this.byte110 = 0;
    this.word112 = 0;
    this.signedWord112 = 0;
  }
}

// ============================================================================
// 8. VGA State (Port 986 / 03DAh Toggle 00h <-> FFh)
// ============================================================================

export class VgaStateModel implements HeadlessDevice {
  readonly id: VirtualDeviceId = 'vga_state';
  static readonly PORT = 986; // 0x03DA
  static readonly POLL_INTERVAL_MS = 1000;

  value: 0 | 255 = 0;
  toggleCount = 0;

  private accMs = 0;

  constructor(private readonly bus: PortBus) {}

  onActivate(): void {
    this.value = this.bus.readByte(VgaStateModel.PORT) === 0xff ? 255 : 0;
  }

  toggle(): boolean {
    this.value = this.value === 0 ? 255 : 0;
    this.toggleCount += 1;
    this.bus.writeByte(VgaStateModel.PORT, this.value);
    return true;
  }

  tick(dtMs: number): boolean {
    this.accMs += dtMs;
    let changed = false;
    while (this.accMs >= VgaStateModel.POLL_INTERVAL_MS) {
      this.accMs -= VgaStateModel.POLL_INTERVAL_MS;
      if (this.toggle()) changed = true;
    }
    return changed;
  }

  tickOnce(): boolean {
    return this.toggle();
  }

  reset(): void {
    this.accMs = 0;
    this.value = 0;
    this.toggleCount = 0;
  }
}

// ============================================================================
// DeviceManager
// ============================================================================

export class DeviceManager {
  readonly bus: PortBus;
  readonly ledDisplay: LedDisplayModel;
  readonly trafficLights: TrafficLightsModel;
  readonly stepperMotor: StepperMotorModel;
  readonly thermometer: ThermometerModel;
  readonly robot: RobotModel;
  readonly printer: PrinterModel;
  readonly simple: SimpleIoModel;
  readonly vgaState: VgaStateModel;

  private readonly models: Record<VirtualDeviceId, HeadlessDevice>;
  private readonly active = new Set<VirtualDeviceId>();
  private readonly listeners = new Set<() => void>();
  version = 0;

  constructor(bus = new PortBus()) {
    this.bus = bus;
    this.ledDisplay = new LedDisplayModel(bus);
    this.trafficLights = new TrafficLightsModel(bus);
    this.stepperMotor = new StepperMotorModel(bus);
    this.thermometer = new ThermometerModel(bus);
    this.robot = new RobotModel(bus);
    this.printer = new PrinterModel(bus);
    this.simple = new SimpleIoModel(bus);
    this.vgaState = new VgaStateModel(bus);

    this.models = {
      led_display: this.ledDisplay,
      traffic_lights: this.trafficLights,
      stepper_motor: this.stepperMotor,
      thermometer: this.thermometer,
      robot: this.robot,
      printer: this.printer,
      simple: this.simple,
      vga_state: this.vgaState,
    };
  }

  getDevice<T extends HeadlessDevice = HeadlessDevice>(id: VirtualDeviceId): T {
    return this.models[id] as T;
  }

  getActiveDevices(): VirtualDeviceId[] {
    return Array.from(this.active);
  }

  isActive(id: VirtualDeviceId): boolean {
    return this.active.has(id);
  }

  activate(id: VirtualDeviceId): void {
    if (!this.active.has(id)) {
      this.active.add(id);
      this.models[id].onActivate();
      this.emitChange();
    }
  }

  enable(id: VirtualDeviceId): void {
    this.activate(id);
  }

  deactivate(id: VirtualDeviceId): void {
    if (this.active.delete(id)) {
      this.emitChange();
    }
  }

  disable(id: VirtualDeviceId): void {
    this.deactivate(id);
  }

  setActiveDevices(ids: Iterable<VirtualDeviceId>): void {
    const next = new Set(ids);
    let changed = false;
    for (const id of Array.from(this.active)) {
      if (!next.has(id)) {
        this.active.delete(id);
        changed = true;
      }
    }
    for (const id of next) {
      if (!this.active.has(id)) {
        this.active.add(id);
        this.models[id].onActivate();
        changed = true;
      }
    }
    if (changed) this.emitChange();
  }

  activateFromSource(source: string): VirtualDeviceId[] {
    const ids = parseStartDirectives(source);
    for (const id of ids) {
      this.activate(id);
    }
    return ids;
  }

  tick(dtMs: number): boolean {
    let anyChanged = false;
    for (const id of this.active) {
      if (this.models[id].tick(dtMs)) {
        anyChanged = true;
      }
    }
    if (anyChanged) this.emitChange();
    return anyChanged;
  }

  tickAllOnce(includeInactive = false): boolean {
    let anyChanged = false;
    const targets: Iterable<VirtualDeviceId> = includeInactive
      ? (Object.keys(this.models) as VirtualDeviceId[])
      : this.active;
    for (const id of targets) {
      if (this.models[id].tickOnce()) {
        anyChanged = true;
      }
    }
    if (anyChanged) this.emitChange();
    return anyChanged;
  }

  reset(resetBus = true): void {
    if (resetBus) {
      this.bus.reset();
    }
    for (const model of Object.values(this.models)) {
      model.reset();
    }
    for (const id of this.active) {
      this.models[id].onActivate();
    }
    this.emitChange();
  }

  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }

  notify(): void {
    this.emitChange();
  }

  private emitChange(): void {
    this.version += 1;
    for (const listener of this.listeners) {
      listener();
    }
  }
}

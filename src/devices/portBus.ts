import type { IoPortBus } from '../core/types';

export type PortListener = (port: number, value: number, width: 1 | 2) => void;

export interface PortBusSnapshot {
  ports: Uint8Array;
  hwInterrupts: Uint8Array;
}

/**
 * 64K I/O port space (emu8086.io) + 256-byte hardware interrupt vector file (emu8086.hw).
 */
export class PortBus implements IoPortBus {
  readonly ports = new Uint8Array(65536);
  readonly hwInterrupts = new Uint8Array(256);
  private listeners = new Set<PortListener>();

  readByte(port: number): number {
    return this.ports[port & 0xffff];
  }

  writeByte(port: number, value: number): void {
    const p = port & 0xffff;
    const v = value & 0xff;
    this.ports[p] = v;
    this.notify(p, v, 1);
  }

  readWord(port: number): number {
    const p = port & 0xffff;
    const pHi = (p + 1) & 0xffff;
    return this.ports[p] | (this.ports[pHi] << 8);
  }

  writeWord(port: number, value: number): void {
    const p = port & 0xffff;
    const pHi = (p + 1) & 0xffff;
    const v = value & 0xffff;
    this.ports[p] = v & 0xff;
    this.ports[pHi] = (v >> 8) & 0xff;
    this.notify(p, v, 2);
  }

  triggerHwInterrupt(intNum: number): void {
    this.hwInterrupts[intNum & 0xff] = 0xff;
  }

  subscribe(listener: PortListener): () => void {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }

  reset(): void {
    this.ports.fill(0);
    this.hwInterrupts.fill(0);
  }

  cloneState(): PortBusSnapshot {
    return {
      ports: new Uint8Array(this.ports),
      hwInterrupts: new Uint8Array(this.hwInterrupts),
    };
  }

  restoreState(snapshot: PortBusSnapshot): void {
    this.ports.set(snapshot.ports);
    this.hwInterrupts.set(snapshot.hwInterrupts);
  }

  private notify(port: number, value: number, width: 1 | 2): void {
    for (const listener of this.listeners) {
      listener(port, value, width);
    }
  }
}

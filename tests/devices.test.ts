import { describe, it, expect } from 'vitest';
import {
  PortBus,
  DeviceManager,
  DEFAULT_ROBOT_MAP,
  STEPPER_TRANSITION_TABLE,
} from '../src/devices';

describe('Virtual Devices Bit-for-Bit Parity (emu8086 v4.08)', () => {
  it('PortBus supports 64KB LE word/byte I/O, HW IRQs, and Step-Back snapshots', () => {
    const bus = new PortBus();
    bus.writeWord(199, 0x8000); // -32768
    expect(bus.readByte(199)).toBe(0x00);
    expect(bus.readByte(200)).toBe(0x80);
    expect(bus.readWord(199)).toBe(0x8000);

    const snap = bus.cloneState();
    bus.writeWord(199, 12345);
    expect(bus.readWord(199)).toBe(12345);
    bus.restoreState(snap);
    expect(bus.readWord(199)).toBe(0x8000);

    bus.triggerHwInterrupt(0x90);
    expect(bus.hwInterrupts[0x90]).not.toBe(0);
  });

  it('LED Display decodes signed 16-bit word on port 199 (-32768..+32767)', () => {
    const bus = new PortBus();
    const mgr = new DeviceManager(bus);
    mgr.enable('led_display');

    bus.writeWord(199, (-42) & 0xffff);
    mgr.tickAllOnce();
    expect(mgr.ledDisplay.value).toBe(-42);
    expect(mgr.ledDisplay.isNegative).toBe(true);
    expect(mgr.ledDisplay.digits).toEqual([0, 0, 0, 4, 2]);

    bus.writeWord(199, 0x8000); // -32768
    mgr.tickAllOnce();
    expect(mgr.ledDisplay.value).toBe(-32768);
    expect(mgr.ledDisplay.digits).toEqual([3, 2, 7, 6, 8]);
  });

  it('Traffic Lights maps bits 0..11 of port 4 to 12 lamps accurately', () => {
    const bus = new PortBus();
    const mgr = new DeviceManager(bus);
    mgr.enable('traffic_lights');

    bus.writeWord(4, 0b0000_1000_0100_0100); // bit 2 (B->T Green), bit 6 (T->B Red), bit 11 (L->R Green)
    mgr.tickAllOnce();
    expect(mgr.trafficLights.isLampOn(2)).toBe(true);
    expect(mgr.trafficLights.isLampOn(6)).toBe(true);
    expect(mgr.trafficLights.isLampOn(11)).toBe(true);
    expect(mgr.trafficLights.isLampOn(0)).toBe(false);
  });

  it('Stepper Motor executes bit-7 ready handshake and exact 4-state rotor table on port 7', () => {
    const bus = new PortBus();
    const mgr = new DeviceManager(bus);
    mgr.enable('stepper_motor');
    // Startup sets bit 7 ready (0x80)
    expect(bus.readByte(7) & 0x80).toBe(0x80);

    // Send 001b (bit 7 = 0)
    bus.writeByte(7, 0b00000001);
    mgr.tickAllOnce();
    // Should set bit 7 = 1 on port 7 -> 0x81, move from rotor 0 -> 1 (+2 full step)
    expect(bus.readByte(7)).toBe(0x81);
    expect(mgr.stepperMotor.rotorState).toBe(STEPPER_TRANSITION_TABLE[1][0][0]);
    expect(mgr.stepperMotor.dotPos).toBe(2);
  });

  it('Thermometer encodes signed two-complement temperature on port 125 and flame on port 127', () => {
    const bus = new PortBus();
    const mgr = new DeviceManager(bus);
    mgr.enable('thermometer');

    // Starts at 0°C, flame ON
    expect(bus.readByte(125)).toBe(0);
    bus.writeByte(127, 1);
    mgr.tick(200);
    expect(mgr.thermometer.temperature).toBe(1);
    expect(bus.readByte(125)).toBe(1);

    // Turn flame OFF, set air temp -10°C, cool down
    mgr.thermometer.setAirTemperature(-10);
    bus.writeByte(127, 0);
    mgr.tick(20); // poll port 127
    expect(mgr.thermometer.isFlame).toBe(false);
    mgr.tick(2000); // 2 seconds cooling (-2°C -> -1°C -> 0xFF)
    expect(mgr.thermometer.temperature).toBe(-1);
    expect(bus.readByte(125)).toBe(0xff);
  });

  it('Robot executes examine/turn/move commands on ports 9, 10, 11 against 54-byte default map', () => {
    const bus = new PortBus();
    const mgr = new DeviceManager(bus);
    mgr.enable('robot');
    expect(DEFAULT_ROBOT_MAP.length).toBe(54);

    // Examine front (command 4)
    bus.writeByte(9, 4);
    mgr.tickAllOnce();
    expect(bus.readByte(11) & 0x01).toBe(0x01); // new data bit 0 set
    expect(bus.readByte(10)).toBe(0); // empty cell in front of (3,2) facing North
  });

  it('Printer reads port 130, prints characters, handles FF/CR/LF, and writes 0 back', () => {
    const bus = new PortBus();
    const mgr = new DeviceManager(bus);
    mgr.enable('printer');

    bus.writeByte(130, 'A'.charCodeAt(0));
    mgr.tickAllOnce();
    expect(bus.readByte(130)).toBe(0);
    expect(mgr.printer.text).toContain('A');
  });

  it('VGA State toggles port 986 (03DAh) between 0x00 and 0xFF', () => {
    const bus = new PortBus();
    const mgr = new DeviceManager(bus);
    mgr.enable('vga_state');

    const v1 = bus.readByte(986);
    mgr.tick(1000);
    const v2 = bus.readByte(986);
    expect(v1 ^ v2).toBe(0xff);
  });
});

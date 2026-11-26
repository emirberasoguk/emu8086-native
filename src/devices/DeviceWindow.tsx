import React, { useRef, useState, useSyncExternalStore } from 'react';
import {
  Bot,
  Cpu,
  Gauge,
  Hash,
  Monitor,
  Printer,
  Thermometer as ThermometerIcon,
  TrafficCone,
  X,
} from 'lucide-react';
import type { VirtualDeviceId } from '../core/types';
import { DEVICE_METADATA, type DeviceManager } from './deviceModels';
import { LedDisplay } from './LedDisplay';
import { TrafficLights } from './TrafficLights';
import { StepperMotor } from './StepperMotor';
import { Thermometer } from './Thermometer';
import { RobotDevice } from './RobotDevice';
import { PrinterDevice } from './PrinterDevice';
import { SimpleIo } from './SimpleIo';
import { VgaState } from './VgaState';

export interface DeviceWindowProps {
  deviceId: VirtualDeviceId;
  manager: DeviceManager;
  onClose?: () => void;
  floating?: boolean;
  defaultPosition?: { x: number; y: number };
  className?: string;
}

const DEVICE_ICONS: Record<VirtualDeviceId, React.ComponentType<{ className?: string }>> = {
  led_display: Hash,
  traffic_lights: TrafficCone,
  stepper_motor: Gauge,
  thermometer: ThermometerIcon,
  robot: Bot,
  printer: Printer,
  simple: Cpu,
  vga_state: Monitor,
};

export const DeviceWindow: React.FC<DeviceWindowProps> = ({
  deviceId,
  manager,
  onClose,
  floating = false,
  defaultPosition = { x: 24, y: 24 },
  className = '',
}) => {
  // Re-render whenever DeviceManager ticks or mutates state
  useSyncExternalStore(
    (cb) => manager.subscribe(cb),
    () => manager.version,
  );

  const [pos, setPos] = useState(defaultPosition);
  const dragRef = useRef<{ startX: number; startY: number; origX: number; origY: number } | null>(null);

  const meta = DEVICE_METADATA[deviceId];
  const Icon = DEVICE_ICONS[deviceId];
  const onMutate = () => manager.notify();

  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!floating) return;
    if ((e.target as HTMLElement).closest('button')) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    dragRef.current = {
      startX: e.clientX,
      startY: e.clientY,
      origX: pos.x,
      origY: pos.y,
    };
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!floating || !dragRef.current) return;
    setPos({
      x: dragRef.current.origX + (e.clientX - dragRef.current.startX),
      y: dragRef.current.origY + (e.clientY - dragRef.current.startY),
    });
  };

  const handlePointerUp = () => {
    dragRef.current = null;
  };

  const renderBody = () => {
    switch (deviceId) {
      case 'led_display':
        return <LedDisplay model={manager.ledDisplay} />;
      case 'traffic_lights':
        return <TrafficLights model={manager.trafficLights} />;
      case 'stepper_motor':
        return <StepperMotor model={manager.stepperMotor} />;
      case 'thermometer':
        return <Thermometer model={manager.thermometer} onMutate={onMutate} />;
      case 'robot':
        return <RobotDevice model={manager.robot} onMutate={onMutate} />;
      case 'printer':
        return <PrinterDevice model={manager.printer} onMutate={onMutate} />;
      case 'simple':
        return <SimpleIo model={manager.simple} onMutate={onMutate} />;
      case 'vga_state':
        return <VgaState model={manager.vgaState} onMutate={onMutate} />;
    }
  };

  return (
    <section
      style={floating ? { position: 'fixed', left: pos.x, top: pos.y, zIndex: 50 } : undefined}
      className={`rounded-xl bg-[#161a24] border border-[#2b3344] shadow-xl overflow-hidden flex flex-col w-full max-w-[340px] ${className}`}
      aria-label={meta.title}
    >
      {/* Window Title Bar */}
      <header
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerUp}
        className={`flex items-center justify-between gap-2 px-3 py-2 bg-[#1c212e] border-b border-[#2b3344] ${
          floating ? 'cursor-grab active:cursor-grabbing' : ''
        }`}
      >
        <div className="flex items-center gap-2 min-w-0">
          <Icon className="w-4 h-4 text-sky-400 shrink-0" />
          <div className="min-w-0">
            <div className="text-xs font-semibold text-slate-100 truncate">{meta.title}</div>
            <div className="text-[10px] font-mono text-slate-400 truncate">{meta.portsLabel}</div>
          </div>
        </div>

        {onClose && (
          <button
            type="button"
            onClick={onClose}
            aria-label={`Close ${meta.title}`}
            className="p-1 rounded text-slate-400 hover:text-slate-100 hover:bg-[#2a3245] transition-colors cursor-pointer shrink-0"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        )}
      </header>

      {/* Device Body */}
      <div className="p-3">{renderBody()}</div>
    </section>
  );
};

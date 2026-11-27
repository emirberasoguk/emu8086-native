# Smart Context-Aware Emulator UX Specification

## 1. Goal
Reduce manual window-juggling in `emu8086-replica` by inferring what the current 8086 program is doing (console I/O, VGA graphics, port-mapped hardware, or memory/stack algorithms) and surfacing the right panels, devices, and inline execution hints automatically.

## 2. Context Detection Engine (`src/core/contextAnalyzer.ts`)

### 2.1 Static Program Archetype (on Compile / Emulate)
Scan the assembled instructions and directives to classify the program into one primary archetype and a set of detected virtual devices:

| Archetype | Detection Signals | Auto-Surfaced Panels |
| :--- | :--- | :--- |
| `console-io` | `INT 21h` (AH=01,02,09,0A), `INT 16h`, `INT 10h` (teletype) | Screen Panel (80x25), Registers (`AX`, `DX`) |
| `graphics-vga` | `INT 10h` (AH=00h mode 13h, AH=0Ch), `0A000h` segment writes | Screen Panel (VGA), VGA State, Memory (`A000:0000`) |
| `hardware-device` | `IN` / `OUT` targeting known device ports (see 2.2) | Detected Virtual Device window(s), Port Activity strip |
| `algorithm-memory` | Heavy `PUSH`/`POP`/`CALL`, `REP MOVSB`/`STOSB`, array/data labels | Stack Panel, Variables Panel, Flags Panel |
| `general` | Default fallback | Standard Disassembly + Registers + Original Source |

### 2.2 Port-to-Device Mapping
- Port `199` (`0xC7`): LED Display (`LedDisplay`)
- Port `7`: Stepper Motor (`StepperMotor`)
- Port `4`: Traffic Lights (`TrafficLights`)
- Port `125` (`0x7D`): Thermometer (`Thermometer`)
- Port `9`: Robot (`RobotDevice`)
- Port `130` (`0x82`): Printer (`PrinterDevice`)
- Ports `110..112`: Simple I/O (`SimpleIo`)

## 3. Adaptive UX Behaviors

### 3.1 Smart Auto-Surfacing (Non-Intrusive)
- **When it triggers:** Only when transitioning from Editor -> Emulation (`handleCompile` / `Emulate`) or when the user clicks "Reset Smart Layout".
- **User override:** If the user manually closes or opens any panel/device during emulation, their manual state is preserved for the rest of the session.
- **Status indicator:** A compact badge in the emulation toolbar: `Context: <Archetype>` with a quick-toggle to pin or reset the layout.

### 3.2 Live Instruction Pill (Next-to-Execute)
Directly above or beside the Disassembly / Original Source active line, show a 1-line semantic preview of the instruction at `CS:IP`:
- `INT 21h` with `AH=09h` -> `DOS: Print string at DS:DX ($-terminated)`
- `OUT 199, AL` -> `Port 199 (LED Display) <- AL (0x42)`
- `JNZ label` -> `Jump if ZF=0 (currently ZF=1 -> will NOT jump)`

### 3.3 Register & Flag Diff Highlighting
- Track the previous step's `Registers` snapshot.
- Any register or flag that changed on the last `Step` / `Step Over` / `Step Back` gets a subtle highlight and a `prev -> next` tooltip.

### 3.4 Smart Breakpoint Actions
In the emulation toolbar, offer context-aware quick actions:
- **Run to `INT`** (pauses at the next software interrupt)
- **Step Out of Loop** (sets a temporary breakpoint after the current `LOOP` / backward jump)

## 4. Implementation Plan (Minimal Diff)
1. **`src/core/contextAnalyzer.ts`**: Pure function `analyzeProgramContext(lines, cpuState)` returning `{ archetype, devices, nextInstructionHint }`.
2. **`src/ui/App.tsx`**:
   - Compute `programContext` via `useMemo` on assembled source.
   - Apply initial panel/device visibility in `handleCompile` / `Emulate` transition unless user-pinned.
   - Render the `Context: <Archetype>` badge and `nextInstructionHint` pill in `renderFrmEmulation`.
3. **`src/ui/RegistersPanel.tsx`**:
   - Accept optional `prevRegisters` prop to highlight changed registers/flags.

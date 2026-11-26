export interface InstructionDoc {
  mnemonic: string;
  category: string;
  syntax: string;
  summary: string;
  flags: string;
}

export interface InterruptDoc {
  interrupt: string;
  ah: string;
  title: string;
  inputs: string;
  outputs: string;
}

export const INSTRUCTION_DOCS: InstructionDoc[] = [
  { mnemonic: 'MOV', category: 'Data Transfer', syntax: 'MOV dest, src', summary: 'Copy operand from src to dest (reg, mem, imm, segreg).', flags: 'None' },
  { mnemonic: 'PUSH', category: 'Stack', syntax: 'PUSH src', summary: 'Decrement SP by 2 and store 16-bit operand at SS:SP.', flags: 'None' },
  { mnemonic: 'POP', category: 'Stack', syntax: 'POP dest', summary: 'Load 16-bit value from SS:SP into dest and increment SP by 2.', flags: 'None' },
  { mnemonic: 'PUSHA', category: 'Stack (80186)', syntax: 'PUSHA', summary: 'Push AX, CX, DX, BX, original SP, BP, SI, DI onto stack.', flags: 'None' },
  { mnemonic: 'POPA', category: 'Stack (80186)', syntax: 'POPA', summary: 'Pop DI, SI, BP, skip SP, BX, DX, CX, AX from stack.', flags: 'None' },
  { mnemonic: 'XCHG', category: 'Data Transfer', syntax: 'XCHG op1, op2', summary: 'Exchange contents of two 8-bit or 16-bit operands.', flags: 'None' },
  { mnemonic: 'LEA', category: 'Data Transfer', syntax: 'LEA reg16, mem', summary: 'Load effective address (16-bit offset) of mem into reg16.', flags: 'None' },
  { mnemonic: 'LDS / LES', category: 'Data Transfer', syntax: 'LDS reg16, mem32', summary: 'Load 32-bit far pointer (offset to reg16, segment to DS/ES).', flags: 'None' },
  { mnemonic: 'XLATB', category: 'Data Transfer', syntax: 'XLATB', summary: 'Translate byte: AL = DS:[BX + AL].', flags: 'None' },
  { mnemonic: 'IN / OUT', category: 'I/O', syntax: 'IN AL/AX, imm8/DX | OUT imm8/DX, AL/AX', summary: 'Read from or write to 16-bit I/O port space (0..65535).', flags: 'None' },
  { mnemonic: 'ADD / ADC', category: 'Arithmetic', syntax: 'ADD dest, src', summary: 'Add src (plus CF for ADC) to dest.', flags: 'O S Z A P C' },
  { mnemonic: 'SUB / SBB', category: 'Arithmetic', syntax: 'SUB dest, src', summary: 'Subtract src (plus CF for SBB) from dest.', flags: 'O S Z A P C' },
  { mnemonic: 'INC / DEC', category: 'Arithmetic', syntax: 'INC dest | DEC dest', summary: 'Increment or decrement operand by 1 (preserves CF!).', flags: 'O S Z A P' },
  { mnemonic: 'NEG', category: 'Arithmetic', syntax: 'NEG dest', summary: 'Two\'s complement negation (0 - dest). CF=0 iff dest==0.', flags: 'O S Z A P C' },
  { mnemonic: 'CMP', category: 'Arithmetic', syntax: 'CMP op1, op2', summary: 'Compute op1 - op2 and update flags without storing result.', flags: 'O S Z A P C' },
  { mnemonic: 'MUL', category: 'Arithmetic', syntax: 'MUL src', summary: 'Unsigned multiply: 8-bit AX=AL*src; 16-bit DX:AX=AX*src.', flags: 'O C (upper!=0)' },
  { mnemonic: 'IMUL', category: 'Arithmetic', syntax: 'IMUL src', summary: 'Signed multiply: 8-bit AX=AL*src; 16-bit DX:AX=AX*src.', flags: 'O C' },
  { mnemonic: 'DIV', category: 'Arithmetic', syntax: 'DIV src', summary: 'Unsigned divide: 8-bit AL=AX/src, AH=rem; 16-bit AX=DX:AX/src, DX=rem. Triggers INT 0 on /0 or overflow.', flags: 'Undefined' },
  { mnemonic: 'IDIV', category: 'Arithmetic', syntax: 'IDIV src', summary: 'Signed divide (truncated toward 0). Always CBW / CWD before IDIV.', flags: 'Undefined' },
  { mnemonic: 'CBW / CWD', category: 'Arithmetic', syntax: 'CBW | CWD', summary: 'Sign-extend AL into AX (CBW) or AX into DX:AX (CWD).', flags: 'None' },
  { mnemonic: 'AAA / AAS / DAA / DAS', category: 'BCD', syntax: 'DAA', summary: 'Decimal / ASCII adjust AL after addition or subtraction.', flags: 'S Z A P C' },
  { mnemonic: 'AAM / AAD', category: 'BCD', syntax: 'AAM | AAD', summary: 'ASCII adjust after multiply (AH=AL/10, AL=AL%10) or before divide.', flags: 'S Z P' },
  { mnemonic: 'AND / OR / XOR', category: 'Logic', syntax: 'AND dest, src', summary: 'Bitwise AND, OR, XOR. Clears CF and OF.', flags: 'O=0 C=0 S Z P' },
  { mnemonic: 'NOT', category: 'Logic', syntax: 'NOT dest', summary: 'One\'s complement bitwise invert. Affects NO flags.', flags: 'None' },
  { mnemonic: 'TEST', category: 'Logic', syntax: 'TEST op1, op2', summary: 'Bitwise AND without storing result; updates flags.', flags: 'O=0 C=0 S Z P' },
  { mnemonic: 'SHL / SHR / SAR', category: 'Shift', syntax: 'SHL dest, 1/CL/imm', summary: 'Shift left (logical), right (logical), or right (arithmetic sign-preserving).', flags: 'O S Z P C' },
  { mnemonic: 'ROL / ROR / RCL / RCR', category: 'Rotate', syntax: 'ROL dest, 1/CL/imm', summary: 'Rotate bits left/right (or through Carry flag for RCL/RCR).', flags: 'O C' },
  { mnemonic: 'JMP', category: 'Control', syntax: 'JMP target', summary: 'Unconditional short, near, or far jump.', flags: 'None' },
  { mnemonic: 'Jcc', category: 'Control', syntax: 'JE/JNE/JB/JA/JL/JG/JC/JS/JO...', summary: 'Conditional jump based on CPU flags (auto-widened if >127 bytes in emu8086).', flags: 'None' },
  { mnemonic: 'LOOP / LOOPE / LOOPNE', category: 'Control', syntax: 'LOOP label', summary: 'Decrement CX and jump if CX != 0 (and ZF condition for LOOPE/LOOPNE).', flags: 'None' },
  { mnemonic: 'JCXZ', category: 'Control', syntax: 'JCXZ label', summary: 'Jump short if CX == 0.', flags: 'None' },
  { mnemonic: 'CALL / RET / RETF', category: 'Control', syntax: 'CALL proc | RET [n]', summary: 'Push return address and jump; pop return address (and optional n stack bytes).', flags: 'None' },
  { mnemonic: 'INT / IRET', category: 'Interrupt', syntax: 'INT n | IRET', summary: 'Invoke interrupt vector n via IVT (0000:n*4); return with flags.', flags: 'IF=0 TF=0' },
  { mnemonic: 'MOVSB / MOVSW', category: 'String', syntax: '[REP] MOVSB', summary: 'Copy DS:[SI] -> ES:[DI], advance SI/DI by +/-1 or +/-2 (per DF).', flags: 'None' },
  { mnemonic: 'STOSB / STOSW', category: 'String', syntax: '[REP] STOSB', summary: 'Store AL/AX -> ES:[DI], advance DI.', flags: 'None' },
  { mnemonic: 'LODSB / LODSW', category: 'String', syntax: 'LODSB', summary: 'Load DS:[SI] -> AL/AX, advance SI.', flags: 'None' },
  { mnemonic: 'SCASB / SCASW', category: 'String', syntax: '[REPE/REPNE] SCASB', summary: 'Compare AL/AX with ES:[DI], advance DI.', flags: 'O S Z A P C' },
  { mnemonic: 'CMPSB / CMPSW', category: 'String', syntax: '[REPE/REPNE] CMPSB', summary: 'Compare DS:[SI] with ES:[DI], advance SI and DI.', flags: 'O S Z A P C' },
  { mnemonic: 'CLC / STC / CMC / CLD / STD / CLI / STI', category: 'Flags', syntax: 'CLD', summary: 'Clear/Set/Complement Carry, Direction, or Interrupt Enable flag.', flags: 'CF / DF / IF' },
  { mnemonic: 'HLT / NOP', category: 'System', syntax: 'HLT', summary: 'Halt CPU execution / No operation (90h).', flags: 'None' },
];

export const INTERRUPT_DOCS: InterruptDoc[] = [
  { interrupt: 'INT 10h', ah: '00h', title: 'Set Video Mode', inputs: 'AL = 00h (40x25 text), 03h (80x25 text), 13h (320x200 256-color VGA)', outputs: 'Clears screen & updates BDA' },
  { interrupt: 'INT 10h', ah: '01h', title: 'Set Cursor Shape', inputs: 'CH = start scanline (bit 5 hides cursor), CL = end scanline', outputs: 'Updates cursor visibility' },
  { interrupt: 'INT 10h', ah: '02h', title: 'Set Cursor Position', inputs: 'BH = page (0..7), DH = row, DL = col', outputs: 'Updates BDA 0040:0050+2*BH' },
  { interrupt: 'INT 10h', ah: '03h', title: 'Get Cursor Position', inputs: 'BH = page', outputs: 'DH = row, DL = col, CH/CL = shape' },
  { interrupt: 'INT 10h', ah: '06h / 07h', title: 'Scroll Window Up / Down', inputs: 'AL = lines (0=clear), BH = attr, CH,CL = top-left, DH,DL = bottom-right', outputs: 'Scrolls text buffer' },
  { interrupt: 'INT 10h', ah: '09h / 0Ah', title: 'Write Char (+Attr) at Cursor', inputs: 'AL = char, BH = page, BL = attr (09h), CX = count', outputs: 'Writes CX times without advancing cursor' },
  { interrupt: 'INT 10h', ah: '0Ch / 0Dh', title: 'Put / Get Graphics Pixel (Mode 13h)', inputs: 'CX = X (0..319), DX = Y (0..199), AL = color (0Ch)', outputs: '0Dh returns AL = color' },
  { interrupt: 'INT 10h', ah: '0Eh', title: 'Teletype Character Output', inputs: 'AL = ASCII char (handles CR, LF, BS, BEL)', outputs: 'Prints & advances cursor' },
  { interrupt: 'INT 10h', ah: '13h', title: 'Write String', inputs: 'AL = mode (0..3), BH = page, BL = attr, CX = len, DH,DL = row,col, ES:BP = ptr', outputs: 'Draws string to video RAM' },
  { interrupt: 'INT 16h', ah: '00h', title: 'Wait for Keypress (No Echo)', inputs: 'None', outputs: 'AH = BIOS scan code, AL = ASCII char' },
  { interrupt: 'INT 16h', ah: '01h', title: 'Check Keystroke (Non-blocking)', inputs: 'None', outputs: 'ZF=1 if empty; ZF=0 with AH=scan, AL=ASCII' },
  { interrupt: 'INT 1Ah', ah: '00h', title: 'Get System Time Ticks', inputs: 'None', outputs: 'CX:DX = clock ticks since midnight (~18.2 Hz)' },
  { interrupt: 'INT 20h', ah: '--', title: 'Terminate Program', inputs: 'None', outputs: 'Halts execution cleanly' },
  { interrupt: 'INT 21h', ah: '01h', title: 'Read Character with Echo', inputs: 'None', outputs: 'AL = ASCII char (echoed to screen)' },
  { interrupt: 'INT 21h', ah: '02h', title: 'Write Character to Stdout', inputs: 'DL = ASCII char', outputs: 'AL = DL' },
  { interrupt: 'INT 21h', ah: '05h', title: 'Print Character to Printer', inputs: 'DL = ASCII char', outputs: 'Sends char to Virtual Printer (port 130)' },
  { interrupt: 'INT 21h', ah: '06h', title: 'Direct Console I/O', inputs: 'DL = 0FFh (input) or char (output)', outputs: 'Input: ZF=1 if none, else AL=char' },
  { interrupt: 'INT 21h', ah: '07h', title: 'Read Character without Echo', inputs: 'None', outputs: 'AL = ASCII char' },
  { interrupt: 'INT 21h', ah: '09h', title: 'Output $-Terminated String', inputs: 'DS:DX = pointer to string ending with "$"', outputs: 'AL = 24h' },
  { interrupt: 'INT 21h', ah: '0Ah', title: 'Buffered Keyboard Input', inputs: 'DS:DX = [maxLen, actualLen, chars...]', outputs: 'Fills buffer & actualLen (CR terminated)' },
  { interrupt: 'INT 21h', ah: '2Ah / 2Ch', title: 'Get System Date / Time', inputs: 'None', outputs: '2Ah: CX=yr, DH=mo, DL=day, AL=dow | 2Ch: CH=hr, CL=min, DH=sec, DL=1/100s' },
  { interrupt: 'INT 21h', ah: '3Ch..42h', title: 'Virtual Drive File I/O', inputs: 'Create/Open/Close/Read/Write/Delete/Seek on vdrive', outputs: 'CF=0 success, AX=handle/bytes; CF=1 error' },
  { interrupt: 'INT 21h', ah: '4Ch', title: 'Terminate with Return Code', inputs: 'AL = exit code', outputs: 'Halts program cleanly' },
  { interrupt: 'INT 33h', ah: '00..03h', title: 'Mouse Services', inputs: 'AX = 0 (init), 1 (show), 2 (hide), 3 (get pos/buttons)', outputs: 'AX=3 -> BX=buttons (1=L,2=R), CX=X, DX=Y' },
];

export const VIRTUAL_DEVICE_PORTS = [
  { id: 'led_display', name: 'LED Display', directive: '#start=led_display.exe#', ports: '199 (word)', desc: '5-digit signed 7-segment display (-32768..+32767).' },
  { id: 'traffic_lights', name: 'Traffic Lights', directive: '#start=traffic_lights.exe#', ports: '4 (word)', desc: '4-way intersection with 12 lamps (bits 0..11) and animated cars.' },
  { id: 'stepper_motor', name: 'Stepper Motor', directive: '#start=stepper_motor.exe#', ports: '7 (byte)', desc: '3 stator coils (bits 0..2) + ready handshake bit 7 (80h).' },
  { id: 'thermometer', name: 'Thermometer', directive: '#start=thermometer.exe#', ports: '125 (R), 127 (R/W)', desc: 'Signed °C temperature (-65..+120) on port 125; heater flame bit 0 on port 127.' },
  { id: 'robot', name: 'Robot', directive: '#start=robot.exe#', ports: '9 (cmd), 10 (data), 11 (status)', desc: '9x6 grid arena with walls, lamps, and autonomous robot commands 1..6.' },
  { id: 'printer', name: 'Printer', directive: '#start=printer.exe#', ports: '130 (byte)', desc: 'Dot-matrix printer; writes 0 back to port 130 when ready.' },
  { id: 'simple', name: 'Simple I/O', directive: '#start=simple.exe#', ports: '110 (byte), 112 (word)', desc: 'Bidirectional test bench for byte/word port inspection.' },
  { id: 'vga_state', name: 'VGA State', directive: '#start=vga_state.exe#', ports: '986 / 03DAh (byte)', desc: 'Toggles VGA vertical retrace status register (00h / FFh).' },
];

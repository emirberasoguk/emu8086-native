export interface AsmExample {
  id: string;
  name: string;
  category: 'Basics' | 'I/O & Screen' | 'Virtual Devices' | 'Graphics & Mouse' | 'BLM325 Labs';
  description: string;
  code: string;
}

export const ASM_EXAMPLES: AsmExample[] = [
  {
    id: 'hello_world',
    name: 'Hello World (INT 21h)',
    category: 'Basics',
    description: 'Classic .COM program printing a $-terminated string via INT 21h / AH=09h.',
    code: `; Classic Hello World (.COM)
org 100h

    mov dx, offset msg
    mov ah, 09h
    int 21h

    mov ax, 4c00h
    int 21h

msg db "Hello from emu8086 Replica!", 13, 10, "$"
`,
  },
  {
    id: 'exe_multi_segment',
    name: 'Multi-Segment EXE',
    category: 'Basics',
    description: 'DOS MZ .EXE with separate DATA, STACK, and CODE segments.',
    code: `; Multi-segment EXE example
data segment
    msg db "Multi-segment EXE running!", 13, 10, "$"
    nums dw 10, 20, 30, 40, 50
    total dw 0
ends

stack segment
    dw 128 dup(0)
ends

code segment
start:
    mov ax, data
    mov ds, ax
    mov es, ax

    lea dx, msg
    mov ah, 09h
    int 21h

    ; Sum 5 words in nums
    xor ax, ax
    lea si, nums
    mov cx, 5
sum_loop:
    add ax, [si]
    add si, 2
    loop sum_loop

    mov total, ax

    mov ax, 4c00h
    int 21h
ends

end start
`,
  },
  {
    id: 'emu8086_inc_demo',
    name: 'emu8086.inc Interactive Calculator',
    category: 'I/O & Screen',
    description: 'Uses INCLUDE "emu8086.inc" with PRINTN, SCAN_NUM, and PRINT_NUM.',
    code: `include 'emu8086.inc'
org 100h

    PRINTN "=== 8086 Adder ==="
    PRINT  "Enter first number: "
    CALL SCAN_NUM
    MOV BX, CX
    PRINTN ""

    PRINT  "Enter second number: "
    CALL SCAN_NUM
    PRINTN ""

    MOV AX, BX
    ADD AX, CX

    PRINT  "Sum = "
    CALL PRINT_NUM
    PRINTN ""

    RET

DEFINE_SCAN_NUM
DEFINE_PRINT_NUM
DEFINE_PRINT_NUM_UNS
END
`,
  },
  {
    id: 'cga_direct_vram',
    name: 'Direct CGA Video RAM (B800h)',
    category: 'I/O & Screen',
    description: 'Writes colorful characters directly into B800:0000 text video memory.',
    code: `; Direct write to CGA B800:0000 video memory
org 100h

    mov ax, 0b800h
    mov es, ax

    lea si, banner
    xor di, di
    mov ah, 1eh          ; yellow on blue attribute
    mov cx, 26
draw_loop:
    lodsb
    stosw
    inc ah               ; cycle colors
    loop draw_loop

    ret

banner db "DIRECT B800h COLOR OUTPUT!"
`,
  },
  {
    id: 'led_counter',
    name: 'LED Display Counter (Port 199)',
    category: 'Virtual Devices',
    description: 'Auto-starts Virtual LED Display and counts signed numbers on port 199.',
    code: `#start=led_display.exe#
org 100h

    mov ax, -5
count_loop:
    out 199, ax
    inc ax
    cmp ax, 25
    jle count_loop

    hlt
`,
  },
  {
    id: 'traffic_lights_ctrl',
    name: 'Traffic Lights Intersection (Port 4)',
    category: 'Virtual Devices',
    description: 'Auto-starts Traffic Lights and cycles 4-way intersection signals.',
    code: `#start=traffic_lights.exe#
org 100h

    mov ax, 0000001001001100b  ; B->T Green, R->L Red, T->B Green, L->R Red
    out 4, ax

    ; Wait ~1 second via BIOS wait or delay loop
    mov cx, 200
d1: nop
    loop d1

    mov ax, 0000001001001010b  ; Yellow transition
    out 4, ax

    mov cx, 100
d2: nop
    loop d2

    mov ax, 0000100001100001b  ; L->R Green, R->L Green, B->T Red, T->B Red
    out 4, ax

    hlt
`,
  },
  {
    id: 'stepper_motor_spin',
    name: 'Stepper Motor CW Rotation (Port 7)',
    category: 'Virtual Devices',
    description: 'Drives Virtual Stepper Motor using port 7 coil patterns and bit 7 ready polling.',
    code: `#start=stepper_motor.exe#
org 100h

    mov bx, offset steps
    mov si, 0
    mov cx, 16
next_step:
wait_ready:
    in al, 7
    test al, 80h
    jz wait_ready

    mov al, [bx + si]
    out 7, al
    inc si
    cmp si, 4
    jb ok_idx
    xor si, si
ok_idx:
    loop next_step

    hlt

steps db 00000001b, 00000011b, 00000110b, 00000010b
`,
  },
  {
    id: 'thermometer_thermostat',
    name: 'Thermometer Thermostat (Ports 125/127)',
    category: 'Virtual Devices',
    description: 'Reads signed temperature from port 125 and toggles heater on port 127 between 60°C and 80°C.',
    code: `#start=thermometer.exe#
org 100h

    mov al, 1
    out 127, al         ; turn heater ON

monitor:
    in al, 125          ; read signed temp
    cmp al, 60
    jl heat_on
    cmp al, 80
    jle monitor
    mov al, 0
    out 127, al         ; turn heater OFF
    jmp monitor

heat_on:
    mov al, 1
    out 127, al
    jmp monitor
`,
  },
  {
    id: 'robot_explorer',
    name: 'Robot Grid Explorer (Ports 9/10/11)',
    category: 'Virtual Devices',
    description: 'Commands the Virtual Robot to examine front cell, turn, and step forward.',
    code: `#start=robot.exe#
org 100h

    mov cx, 8
act:
    ; Wait until robot not busy (port 11 bit 1 == 0)
wait_free:
    in al, 11
    test al, 02h
    jnz wait_free

    mov al, 4           ; examine front
    out 9, al

wait_ex:
    in al, 11
    test al, 02h
    jnz wait_ex

    in al, 10           ; check object in front
    cmp al, 255         ; wall?
    je turn_right
    mov al, 1           ; move forward
    out 9, al
    jmp next_act

turn_right:
    mov al, 3           ; turn right
    out 9, al

next_act:
    loop act
    hlt
`,
  },
  {
    id: 'printer_demo',
    name: 'Virtual Printer Output (Port 130)',
    category: 'Virtual Devices',
    description: 'Sends text lines to Virtual Printer via port 130 with busy handshake.',
    code: `#start=printer.exe#
org 100h

    lea si, line
next_char:
    mov bl, [si]
    cmp bl, 0
    je done

wait_printer:
    in al, 130          ; wait until port 130 == 0
    or al, al
    jnz wait_printer

    mov al, bl
    out 130, al
    inc si
    jmp next_char

done:
    hlt

line db "EMU8086 VIRTUAL PRINTER TEST", 13, 10, "KOCAELI BLM325 LAB OK!", 13, 10, 0
`,
  },
  {
    id: 'vga_mode13h',
    name: 'VGA Mode 13h Rainbow Palette',
    category: 'Graphics & Mouse',
    description: 'Switches to 320x200 256-color VGA graphics and draws color gradient bars.',
    code: `; VGA Mode 13h (320x200x256) Direct Graphics Demo
org 100h

    mov ax, 0013h
    int 10h             ; enter 320x200 256-color graphics

    mov ax, 0a000h
    mov es, ax

    xor di, di
    mov dx, 200         ; rows
row_loop:
    mov cx, 320         ; cols
    mov bx, 0
col_loop:
    mov ax, bx
    add ax, dx
    shr ax, 2
    mov es:[di], al
    inc di
    inc bx
    loop col_loop
    dec dx
    jnz row_loop

    hlt
`,
  },
  {
    id: 'blm325_bubble_sort',
    name: 'BLM325 Lab: Signed Array Bubble Sort',
    category: 'BLM325 Labs',
    description: 'Sorts a signed byte array in ascending order using JL/JG and prints result.',
    code: `; Kocaeli BLM325 Style: Signed Byte Array Bubble Sort
data segment
    arr db 12, -5, 42, -18, 0, 7, -1, 25
    len dw 8
ends

stack segment
    dw 64 dup(0)
ends

code segment
start:
    mov ax, data
    mov ds, ax

    mov cx, len
    dec cx
outer_loop:
    push cx
    lea si, arr
inner_loop:
    mov al, [si]
    mov bl, [si+1]
    cmp al, bl
    jle no_swap
    mov [si], bl
    mov [si+1], al
no_swap:
    inc si
    loop inner_loop
    pop cx
    loop outer_loop

    mov ax, 4c00h
    int 21h
ends

end start
`,
  },
];

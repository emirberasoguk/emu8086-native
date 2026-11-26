export interface AsmTemplate {
  id: string;
  name: string;
  format: 'com' | 'exe' | 'bin' | 'boot';
  description: string;
  code: string;
}

export const ASM_TEMPLATES: AsmTemplate[] = [
  {
    id: 'com',
    name: 'COM template',
    format: 'com',
    description: 'Simple single-segment .COM executable loaded at CS:0100h.',
    code: `; You may customize this and other start-up templates;
; The location of this template is inc/0_com_template.txt

org 100h

; add your code here

ret
`,
  },
  {
    id: 'exe',
    name: 'EXE template',
    format: 'exe',
    description: 'Multi-segment DOS MZ .EXE with data, stack, and code segments.',
    code: `; multi-segment executable file template.

data segment
    ; add your data here!
    pkey db "press any key...$"
ends

stack segment
    dw   128  dup(0)
ends

code segment
start:
; set segment registers:
    mov ax, data
    mov ds, ax
    mov es, ax

    ; add your code here

    lea dx, pkey
    mov ah, 9
    int 21h        ; output string at ds:dx

    ; wait for any key....
    mov ah, 1
    int 21h

    mov ax, 4c00h ; exit to operating system.
    int 21h
ends

end start ; set entry point and stop the assembler.
`,
  },
  {
    id: 'bin',
    name: 'BIN template',
    format: 'bin',
    description: 'Raw binary image loaded at custom segment/offset via #make_bin#.',
    code: `#make_bin#

; BIN is plain binary format similar to .com format, but not limited to 1 segment;
; All values between # are directives, these values are saved into a separate .binf file.
; Before loading .bin file emulator reads .binf file with the same file name.

; All directives are optional, if you don't need them, delete them.

; set loading address, .bin file will be loaded to this address:
#LOAD_SEGMENT=0500h#
#LOAD_OFFSET=0000h#

; set entry point:
#CS=0500h#    ; same as loading segment
#IP=0000h#    ; same as loading offset

; set segment registers
#DS=0500h#    ; same as loading segment
#ES=0500h#    ; same as loading segment

; set stack
#SS=0500h#    ; same as loading segment
#SP=FFFEh#    ; set to top of loading segment

; set general registers (optional)
#AX=0000h#
#BX=0000h#
#CX=0000h#
#DX=0000h#
#SI=0000h#
#DI=0000h#
#BP=0000h#

; add your code here

HLT           ; halt!
`,
  },
  {
    id: 'boot',
    name: 'BOOT template',
    format: 'boot',
    description: '512-byte boot sector image loaded at 0000:7C00h.',
    code: `#make_boot#

; Boot record is loaded at 0000:7C00,
; so inform compiler to make required
; corrections:
org 7c00h

; add your code here...

; halt or reboot
int 19h
`,
  },
  {
    id: 'empty',
    name: 'Empty workspace',
    format: 'com',
    description: 'Blank assembly file.',
    code: '',
  },
];

/**
 * Bit-for-bit faithful initialization of emu8086 v4.08 IVT (00000h..003FFh),
 * BDA (00400h..004FFh), and BIOS_ROM (F4000h..FFFFAh) per specs/re_bios_devices_spec.md.
 */

export const BIOS_ROM_SEG = 0xf400;
export const BIOS_ROM_PHYS = 0xf4000;

interface VectorSpec {
  intNum: number;
  seg: number;
  off: number;
  stubInt?: number; // if present, writes FF FF CD <stubInt> CF at seg:off
}

export const EMU8086_IVT_SPECS: VectorSpec[] = [
  { intNum: 0x00, seg: 0xf400, off: 0x0170, stubInt: 0x00 },
  { intNum: 0x04, seg: 0xf400, off: 0x0180, stubInt: 0x04 },
  { intNum: 0x10, seg: 0xf400, off: 0x0190, stubInt: 0x10 },
  { intNum: 0x11, seg: 0xf400, off: 0x01d0, stubInt: 0x11 },
  { intNum: 0x12, seg: 0xf400, off: 0x01a0, stubInt: 0x12 },
  { intNum: 0x13, seg: 0xf400, off: 0x01b0, stubInt: 0x13 },
  { intNum: 0x15, seg: 0xf400, off: 0x01e0, stubInt: 0x15 },
  { intNum: 0x16, seg: 0xf400, off: 0x01c0, stubInt: 0x16 },
  { intNum: 0x17, seg: 0xf400, off: 0x0400, stubInt: 0x17 },
  { intNum: 0x19, seg: 0xffff, off: 0x0000, stubInt: 0x19 },
  { intNum: 0x1a, seg: 0xf400, off: 0x0160, stubInt: 0x1a },
  { intNum: 0x1e, seg: 0xf400, off: 0xafc7 }, // Diskette Parameter Table
  { intNum: 0x20, seg: 0xf400, off: 0x0150, stubInt: 0x20 },
  { intNum: 0x21, seg: 0xf400, off: 0x0200, stubInt: 0x21 },
  { intNum: 0x33, seg: 0xf400, off: 0x0300, stubInt: 0x33 },
];

export const DISKETTE_PARAM_TABLE = new Uint8Array([
  0xdf, 0x02, 0x25, 0x02, 0x12, 0x1b, 0xff, 0x54, 0xf6, 0x0f, 0x08,
]);

/**
 * Populate physical RAM (length >= 0x110000) with exact emu8086 v4.08
 * INT_VECT (00000h..00414h), dynamic BDA defaults, and BIOS_ROM (F4000h..FFFFAh).
 */
export function initializeBiosAndIvt(ram: Uint8Array, cols = 80, rows = 25): void {
  // 1. Default all 256 IVT entries to F400:0100 (LE: 00 01 00 F4)
  for (let i = 0; i < 256; i++) {
    const base = i * 4;
    ram[base] = 0x00;
    ram[base + 1] = 0x01;
    ram[base + 2] = 0x00;
    ram[base + 3] = 0xf4;
  }

  // 2. Write specific IVT vectors and their BIOS_ROM hypercall stubs (FF FF CD <int> CF)
  // Default unhandled stub at F400:0100 -> phys F4100h
  writeStub(ram, 0xf4100, 0xff);

  for (const v of EMU8086_IVT_SPECS) {
    const base = v.intNum * 4;
    ram[base] = v.off & 0xff;
    ram[base + 1] = (v.off >> 8) & 0xff;
    ram[base + 2] = v.seg & 0xff;
    ram[base + 3] = (v.seg >> 8) & 0xff;

    if (v.stubInt !== undefined) {
      const stubPhys = ((v.seg << 4) + v.off) & 0xfffff;
      writeStub(ram, stubPhys, v.stubInt);
    }
  }

  // 3. BIOS_ROM signature & metadata
  ram[0xf4000] = 0xaa;
  ram[0xf4001] = 0x55;

  // "-diskette controller\0\0\0\0" at F400:AFAF (phys FEFAFh)
  const diskLabel = '-diskette controller';
  for (let i = 0; i < diskLabel.length; i++) {
    ram[0xfefaf + i] = diskLabel.charCodeAt(i);
  }
  ram.set(DISKETTE_PARAM_TABLE, 0xfefc7);

  // "reboot" ASCII right after FFFF:0000 stub (phys FFFF5h..FFFFAh)
  const rebootStr = 'reboot';
  for (let i = 0; i < rebootStr.length; i++) {
    ram[0xffff5 + i] = rebootStr.charCodeAt(i);
  }

  // 4. Initial BDA (0040:0000..0084)
  // Equipment word 0040:0010 = 0023h
  ram[0x0410] = 0x23;
  ram[0x0411] = 0x00;
  ram[0x0412] = 0x00;
  // Base memory KB 0040:0013 = 0280h (640 KB)
  ram[0x0413] = 0x80;
  ram[0x0414] = 0x02;

  // Video BDA fields
  ram[0x0449] = 0x03; // current video mode 03h (80x25 text)
  ram[0x044a] = cols & 0xff;
  ram[0x044b] = (cols >> 8) & 0xff;
  ram[0x044e] = 0x00; // active page offset
  ram[0x044f] = 0x00;
  ram[0x0462] = 0x00; // active page 0
  ram[0x0484] = (rows - 1) & 0xff;
}

function writeStub(ram: Uint8Array, phys: number, intNum: number): void {
  ram[phys] = 0xff;
  ram[phys + 1] = 0xff;
  ram[phys + 2] = 0xcd;
  ram[phys + 3] = intNum & 0xff;
  ram[phys + 4] = 0xcf;
}

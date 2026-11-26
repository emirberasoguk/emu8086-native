/**
 * Authentic IBM CGA 16-color text palette, VGA Mode 13h 256-color default DAC palette,
 * and IBM Code Page 437 (CP437) Unicode mapping for 80x25 / 40x25 CRT rendering.
 */

export const CGA_16_HEX: readonly string[] = [
  '#000000', // 0 Black
  '#0000AA', // 1 Blue
  '#00AA00', // 2 Green
  '#00AAAA', // 3 Cyan
  '#AA0000', // 4 Red
  '#AA00AA', // 5 Magenta
  '#AA5500', // 6 Brown
  '#AAAAAA', // 7 Light Gray
  '#555555', // 8 Dark Gray
  '#5555FF', // 9 Light Blue
  '#55FF55', // 10 Light Green
  '#55FFFF', // 11 Light Cyan
  '#FF5555', // 12 Light Red
  '#FF55FF', // 13 Light Magenta
  '#FFFF55', // 14 Yellow
  '#FFFFFF', // 15 White
];

/**
 * Standard IBM VGA Mode 13h 256-color palette as packed 0xAABBGGRR (little-endian RGBA for ImageData).
 */
export const VGA_256_ABGR: Uint32Array = (() => {
  const pal = new Uint32Array(256);
  const rgb = (r: number, g: number, b: number) =>
    (0xff000000 | ((b & 0xff) << 16) | ((g & 0xff) << 8) | (r & 0xff)) >>> 0;

  // 0..15: Standard CGA 16 colors
  const cga: [number, number, number][] = [
    [0, 0, 0], [0, 0, 170], [0, 170, 0], [0, 170, 170],
    [170, 0, 0], [170, 0, 170], [170, 85, 0], [170, 170, 170],
    [85, 85, 85], [85, 85, 255], [85, 255, 85], [85, 255, 255],
    [255, 85, 85], [255, 85, 255], [255, 255, 85], [255, 255, 255],
  ];
  for (let i = 0; i < 16; i++) pal[i] = rgb(cga[i][0], cga[i][1], cga[i][2]);

  // 16..31: 16-step grayscale ramp (IBM BIOS default)
  const gray16 = [0, 20, 32, 44, 56, 68, 80, 97, 113, 130, 146, 162, 182, 203, 227, 255];
  for (let i = 0; i < 16; i++) pal[16 + i] = rgb(gray16[i], gray16[i], gray16[i]);

  // 32..247: Standard VGA HSV wheel (3 brightness levels x 3 saturations x 24 hues)
  const scale6 = (v: number) => Math.round((v * 255) / 63);
  const levels: [number, number][] = [
    [63, 0], [63, 31], [63, 45],
    [28, 0], [28, 14], [28, 20],
    [16, 0], [16, 8], [16, 11],
  ];
  let idx = 32;
  for (const [hi, lo] of levels) {
    for (let h = 0; h < 24; h++) {
      const seg = Math.floor(h / 4);
      const frac = (h % 4) / 4;
      const span = hi - lo;
      let r = lo, g = lo, b = lo;
      switch (seg) {
        case 0: r = lo + frac * span; g = lo; b = hi; break;
        case 1: r = hi; g = lo; b = hi - frac * span; break;
        case 2: r = hi; g = lo + frac * span; b = lo; break;
        case 3: r = hi - frac * span; g = hi; b = lo; break;
        case 4: r = lo; g = hi; b = lo + frac * span; break;
        case 5: r = lo; g = hi - frac * span; b = hi; break;
      }
      pal[idx++] = rgb(scale6(r), scale6(g), scale6(b));
    }
  }
  for (let i = 248; i < 256; i++) pal[i] = rgb(0, 0, 0);
  return pal;
})();

const CP437_LOW = [
  ' ', '☺', '☻', '♥', '♦', '♣', '♠', '•', '◘', '○', '◙', '♂', '♀', '♪', '♫', '☼',
  '►', '◄', '↕', '‼', '¶', '§', '▬', '↨', '↑', '↓', '→', '←', '∟', '↔', '▲', '▼',
];

const CP437_HIGH =
  'ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»' +
  '░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀' +
  'αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■ ';

export function cp437ToChar(code: number): string {
  const b = code & 0xff;
  if (b < 32) return CP437_LOW[b];
  if (b < 127) return String.fromCharCode(b);
  if (b === 127) return '⌂';
  return CP437_HIGH[b - 128] ?? ' ';
}

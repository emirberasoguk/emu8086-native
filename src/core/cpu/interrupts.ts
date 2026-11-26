import type { Cpu8086 } from './cpu';
import { FLAG_MASKS, VideoMode, physAddr, VDriveFile } from '../types';

export const DOS_ERR = {
  INVALID_FUNCTION: 0x01,
  FILE_NOT_FOUND: 0x02,
  PATH_NOT_FOUND: 0x03,
  TOO_MANY_HANDLES: 0x04,
  ACCESS_DENIED: 0x05,
  INVALID_HANDLE: 0x06,
  NO_MORE_FILES: 0x12,
} as const;

export const DOS_ATTR = {
  READONLY: 0x01,
  HIDDEN: 0x02,
  SYSTEM: 0x04,
  VOLUME_ID: 0x08,
  DIRECTORY: 0x10,
  ARCHIVE: 0x20,
} as const;

interface OpenHandle {
  drive: number;
  path: string; // normalized full path within drive, e.g. 'DIR\\FILE.TXT'
  pos: number;
  mode: number; // 0=R, 1=W, 2=RW
}

interface SearchState {
  drive: number;
  dirPath: string;
  pattern: string;
  attrMask: number;
  matches: Array<{ name: string; attrs: number; size: number; mtime: number }>;
  index: number;
}

export interface VDriveSnapshot {
  currentDrive: number;
  cwds: string[];
  dirs: string[][];
  files: Array<{ drive: number; path: string; data: Uint8Array; attrs: number; mtime: number }>;
  handles: Array<{ fd: number; handle: OpenHandle }>;
  searchStates: Array<{ key: number; state: SearchState }>;
}

const MAX_HANDLES = 64;
const FIRST_USER_HANDLE = 5;

export class VirtualDrive {
  currentDrive = 2; // 'C'
  cwds: string[] = ['', '', '', '', '', '']; // A..F (0..5)
  private dirs: Set<string>[] = Array.from({ length: 6 }, () => new Set<string>(['']));
  private files: Map<string, VDriveFile>[] = Array.from({ length: 6 }, () => new Map());
  private handles = new Map<number, OpenHandle>();
  private searchStates = new Map<number, SearchState>();
  private nextSearchId = 1;

  reset(): void {
    this.currentDrive = 2;
    this.cwds = ['', '', '', '', '', ''];
    this.dirs = Array.from({ length: 6 }, () => new Set<string>(['']));
    this.files = Array.from({ length: 6 }, () => new Map());
    this.handles.clear();
    this.searchStates.clear();
    this.nextSearchId = 1;
  }

  seedFile(drive: number, path: string, data: Uint8Array | string, attrs = DOS_ATTR.ARCHIVE): void {
    const d = Math.max(0, Math.min(5, drive));
    const norm = this.resolvePath(d, path).relPath;
    const parts = norm.split('\\');
    for (let i = 1; i < parts.length; i++) {
      this.dirs[d].add(parts.slice(0, i).join('\\'));
    }
    const bytes = typeof data === 'string' ? new TextEncoder().encode(data) : new Uint8Array(data);
    this.files[d].set(norm, {
      path: norm,
      data: bytes,
      attrs,
      mtime: Date.now(),
    });
  }

  listFiles(drive = this.currentDrive): VDriveFile[] {
    const d = Math.max(0, Math.min(5, drive));
    return Array.from(this.files[d].values()).map((f) => ({
      ...f,
      data: new Uint8Array(f.data),
    }));
  }

  getFile(drive: number, path: string): VDriveFile | undefined {
    const { drive: d, relPath } = this.resolvePath(drive, path);
    return this.files[d].get(relPath);
  }

  cloneState(): VDriveSnapshot {
    const files: VDriveSnapshot['files'] = [];
    for (let d = 0; d < 6; d++) {
      for (const f of this.files[d].values()) {
        files.push({
          drive: d,
          path: f.path,
          data: new Uint8Array(f.data),
          attrs: f.attrs,
          mtime: f.mtime,
        });
      }
    }
    return {
      currentDrive: this.currentDrive,
      cwds: [...this.cwds],
      dirs: this.dirs.map((s) => Array.from(s)),
      files,
      handles: Array.from(this.handles.entries()).map(([fd, h]) => ({ fd, handle: { ...h } })),
      searchStates: Array.from(this.searchStates.entries()).map(([key, s]) => ({
        key,
        state: { ...s, matches: s.matches.map((m) => ({ ...m })) },
      })),
    };
  }

  restoreState(snap: VDriveSnapshot): void {
    this.currentDrive = snap.currentDrive;
    this.cwds = [...snap.cwds];
    this.dirs = snap.dirs.map((arr) => new Set(arr));
    this.files = Array.from({ length: 6 }, () => new Map());
    for (const f of snap.files) {
      this.files[f.drive].set(f.path, {
        path: f.path,
        data: new Uint8Array(f.data),
        attrs: f.attrs,
        mtime: f.mtime,
      });
    }
    this.handles.clear();
    for (const { fd, handle } of snap.handles) {
      this.handles.set(fd, { ...handle });
    }
    this.searchStates.clear();
    for (const { key, state } of snap.searchStates) {
      this.searchStates.set(key, {
        ...state,
        matches: state.matches.map((m) => ({ ...m })),
      });
    }
  }

  private resolvePath(defaultDrive: number, rawPath: string): { drive: number; relPath: string; validDrive: boolean } {
    let p = rawPath.trim().replace(/\//g, '\\');
    let drive = defaultDrive;
    if (p.length >= 2 && p[1] === ':') {
      const code = p.charCodeAt(0) & ~0x20;
      const d = code - 65; // 'A' = 65
      if (d < 0 || d > 5) {
        return { drive: 0, relPath: '', validDrive: false };
      }
      drive = d;
      p = p.slice(2);
    }

    const isAbs = p.startsWith('\\');
    const baseParts = isAbs || !this.cwds[drive] ? [] : this.cwds[drive].split('\\').filter(Boolean);
    const segs = p.split('\\').filter(Boolean);
    const out = [...baseParts];

    for (const seg of segs) {
      if (seg === '.') continue;
      if (seg === '..') {
        if (out.length > 0) out.pop();
      } else {
        out.push(seg.toUpperCase());
      }
    }

    return { drive, relPath: out.join('\\'), validDrive: true };
  }

  private parentDir(relPath: string): string {
    const idx = relPath.lastIndexOf('\\');
    return idx < 0 ? '' : relPath.slice(0, idx);
  }

  private baseName(relPath: string): string {
    const idx = relPath.lastIndexOf('\\');
    return idx < 0 ? relPath : relPath.slice(idx + 1);
  }

  private allocHandle(): number | null {
    for (let fd = FIRST_USER_HANDLE; fd < MAX_HANDLES; fd++) {
      if (!this.handles.has(fd)) return fd;
    }
    return null;
  }

  selectDrive(drive: number): number {
    if (drive >= 0 && drive <= 5) {
      this.currentDrive = drive;
    }
    return 6; // A..F logical drives
  }

  getCurrentDrive(): number {
    return this.currentDrive;
  }

  getCwd(driveArg: number): { ok: boolean; path?: string; err?: number } {
    const d = driveArg === 0 ? this.currentDrive : driveArg - 1;
    if (d < 0 || d > 5) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    return { ok: true, path: this.cwds[d] };
  }

  mkdir(rawPath: string): { ok: boolean; err?: number } {
    const r = this.resolvePath(this.currentDrive, rawPath);
    if (!r.validDrive || !r.relPath) return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    const parent = this.parentDir(r.relPath);
    if (!this.dirs[r.drive].has(parent)) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    if (this.dirs[r.drive].has(r.relPath) || this.files[r.drive].has(r.relPath)) {
      return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    }
    this.dirs[r.drive].add(r.relPath);
    return { ok: true };
  }

  rmdir(rawPath: string): { ok: boolean; err?: number } {
    const r = this.resolvePath(this.currentDrive, rawPath);
    if (!r.validDrive || !r.relPath) return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    if (!this.dirs[r.drive].has(r.relPath)) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    if (this.cwds[r.drive] === r.relPath || this.cwds[r.drive].startsWith(r.relPath + '\\')) {
      return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    }
    const prefix = r.relPath + '\\';
    for (const d of this.dirs[r.drive]) {
      if (d.startsWith(prefix)) return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    }
    for (const f of this.files[r.drive].keys()) {
      if (f.startsWith(prefix)) return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    }
    this.dirs[r.drive].delete(r.relPath);
    return { ok: true };
  }

  chdir(rawPath: string): { ok: boolean; err?: number } {
    const r = this.resolvePath(this.currentDrive, rawPath);
    if (!r.validDrive) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    if (!this.dirs[r.drive].has(r.relPath)) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    this.cwds[r.drive] = r.relPath;
    return { ok: true };
  }

  createFile(rawPath: string, attrs: number): { ok: boolean; handle?: number; err?: number } {
    const r = this.resolvePath(this.currentDrive, rawPath);
    if (!r.validDrive || !r.relPath) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    const parent = this.parentDir(r.relPath);
    if (!this.dirs[r.drive].has(parent)) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    if (this.dirs[r.drive].has(r.relPath)) return { ok: false, err: DOS_ERR.ACCESS_DENIED };

    const fd = this.allocHandle();
    if (fd === null) return { ok: false, err: DOS_ERR.TOO_MANY_HANDLES };

    this.files[r.drive].set(r.relPath, {
      path: r.relPath,
      data: new Uint8Array(0),
      attrs: attrs & 0x3f,
      mtime: Date.now(),
    });
    this.handles.set(fd, { drive: r.drive, path: r.relPath, pos: 0, mode: 2 });
    return { ok: true, handle: fd };
  }

  openFile(rawPath: string, accessMode: number): { ok: boolean; handle?: number; err?: number } {
    const r = this.resolvePath(this.currentDrive, rawPath);
    if (!r.validDrive || !r.relPath) return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };
    const parent = this.parentDir(r.relPath);
    if (!this.dirs[r.drive].has(parent)) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    const file = this.files[r.drive].get(r.relPath);
    if (!file) return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };

    const mode = accessMode & 3;
    if ((mode === 1 || mode === 2) && (file.attrs & DOS_ATTR.READONLY)) {
      return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    }
    const fd = this.allocHandle();
    if (fd === null) return { ok: false, err: DOS_ERR.TOO_MANY_HANDLES };
    this.handles.set(fd, { drive: r.drive, path: r.relPath, pos: 0, mode });
    return { ok: true, handle: fd };
  }

  closeFile(fd: number): { ok: boolean; err?: number } {
    if (!this.handles.has(fd)) return { ok: false, err: DOS_ERR.INVALID_HANDLE };
    this.handles.delete(fd);
    return { ok: true };
  }

  readFile(fd: number, count: number): { ok: boolean; bytes?: Uint8Array; err?: number } {
    const h = this.handles.get(fd);
    if (!h) return { ok: false, err: DOS_ERR.INVALID_HANDLE };
    if (h.mode === 1) return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    const f = this.files[h.drive].get(h.path);
    if (!f) return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };
    const avail = Math.max(0, f.data.length - h.pos);
    const n = Math.min(count, avail);
    const slice = f.data.slice(h.pos, h.pos + n);
    h.pos += n;
    return { ok: true, bytes: slice };
  }

  writeFile(fd: number, bytes: Uint8Array): { ok: boolean; written?: number; err?: number } {
    const h = this.handles.get(fd);
    if (!h) return { ok: false, err: DOS_ERR.INVALID_HANDLE };
    if (h.mode === 0) return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    const f = this.files[h.drive].get(h.path);
    if (!f) return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };
    if (f.attrs & DOS_ATTR.READONLY) return { ok: false, err: DOS_ERR.ACCESS_DENIED };

    const endPos = h.pos + bytes.length;
    if (endPos > f.data.length) {
      const next = new Uint8Array(endPos);
      next.set(f.data);
      next.set(bytes, h.pos);
      f.data = next;
    } else {
      f.data.set(bytes, h.pos);
    }
    h.pos = endPos;
    f.mtime = Date.now();
    return { ok: true, written: bytes.length };
  }

  unlink(rawPath: string): { ok: boolean; err?: number } {
    const r = this.resolvePath(this.currentDrive, rawPath);
    if (!r.validDrive || !r.relPath) return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };
    const f = this.files[r.drive].get(r.relPath);
    if (!f) return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };
    if (f.attrs & DOS_ATTR.READONLY) return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    this.files[r.drive].delete(r.relPath);
    return { ok: true };
  }

  seek(fd: number, origin: number, offsetSigned: number): { ok: boolean; pos?: number; err?: number } {
    const h = this.handles.get(fd);
    if (!h) return { ok: false, err: DOS_ERR.INVALID_HANDLE };
    const f = this.files[h.drive].get(h.path);
    if (!f) return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };

    let nextPos = h.pos;
    if (origin === 0) nextPos = offsetSigned;
    else if (origin === 1) nextPos = h.pos + offsetSigned;
    else if (origin === 2) nextPos = f.data.length + offsetSigned;
    else return { ok: false, err: DOS_ERR.INVALID_FUNCTION };

    if (nextPos < 0) nextPos = 0;
    h.pos = nextPos >>> 0;
    return { ok: true, pos: h.pos };
  }

  chmod(rawPath: string, set: boolean, newAttrs: number): { ok: boolean; attrs?: number; err?: number } {
    const r = this.resolvePath(this.currentDrive, rawPath);
    if (!r.validDrive || !r.relPath) return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };
    const f = this.files[r.drive].get(r.relPath);
    if (!f) {
      if (this.dirs[r.drive].has(r.relPath)) {
        return { ok: true, attrs: DOS_ATTR.DIRECTORY };
      }
      return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };
    }
    if (set) {
      f.attrs = newAttrs & 0x3f;
    }
    return { ok: true, attrs: f.attrs };
  }

  rename(oldRaw: string, newRaw: string): { ok: boolean; err?: number } {
    const src = this.resolvePath(this.currentDrive, oldRaw);
    const dst = this.resolvePath(this.currentDrive, newRaw);
    if (!src.validDrive || !dst.validDrive || src.drive !== dst.drive) {
      return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    }
    const f = this.files[src.drive].get(src.relPath);
    if (!f) return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };
    const dstParent = this.parentDir(dst.relPath);
    if (!this.dirs[dst.drive].has(dstParent)) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    if (this.files[dst.drive].has(dst.relPath)) return { ok: false, err: DOS_ERR.ACCESS_DENIED };
    this.files[src.drive].delete(src.relPath);
    f.path = dst.relPath;
    this.files[dst.drive].set(dst.relPath, f);
    for (const h of this.handles.values()) {
      if (h.drive === src.drive && h.path === src.relPath) h.path = dst.relPath;
    }
    return { ok: true };
  }

  getSetFileTime(
    fd: number,
    set: boolean,
    dosTime: number,
    dosDate: number,
  ): { ok: boolean; time?: number; date?: number; err?: number } {
    const h = this.handles.get(fd);
    if (!h) return { ok: false, err: DOS_ERR.INVALID_HANDLE };
    const f = this.files[h.drive].get(h.path);
    if (!f) return { ok: false, err: DOS_ERR.FILE_NOT_FOUND };

    if (set) {
      const sec = (dosTime & 0x1f) * 2;
      const min = (dosTime >> 5) & 0x3f;
      const hr = (dosTime >> 11) & 0x1f;
      const day = Math.max(1, dosDate & 0x1f);
      const mon = Math.max(1, (dosDate >> 5) & 0x0f);
      const yr = ((dosDate >> 9) & 0x7f) + 1980;
      f.mtime = new Date(yr, mon - 1, day, hr, min, sec).getTime();
      return { ok: true };
    }

    const d = new Date(f.mtime);
    const time =
      ((d.getHours() & 0x1f) << 11) |
      ((d.getMinutes() & 0x3f) << 5) |
      ((Math.floor(d.getSeconds() / 2)) & 0x1f);
    const date =
      (((Math.max(1980, d.getFullYear()) - 1980) & 0x7f) << 9) |
      (((d.getMonth() + 1) & 0x0f) << 5) |
      (d.getDate() & 0x1f);
    return { ok: true, time, date };
  }

  findFirst(
    rawPattern: string,
    attrMask: number,
  ): { ok: boolean; searchKey?: number; entry?: { name: string; attrs: number; size: number; mtime: number }; err?: number } {
    const r = this.resolvePath(this.currentDrive, rawPattern);
    if (!r.validDrive) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };
    const dirPath = this.parentDir(r.relPath);
    if (!this.dirs[r.drive].has(dirPath)) return { ok: false, err: DOS_ERR.PATH_NOT_FOUND };

    const pattern = this.baseName(r.relPath) || '*.*';
    const regex = wildcardToRegex(pattern);
    const matches: SearchState['matches'] = [];

    if (attrMask & DOS_ATTR.DIRECTORY) {
      for (const d of this.dirs[r.drive]) {
        if (!d) continue;
        if (this.parentDir(d) !== dirPath) continue;
        const name = this.baseName(d);
        if (regex.test(name)) {
          matches.push({ name, attrs: DOS_ATTR.DIRECTORY, size: 0, mtime: Date.now() });
        }
      }
    }

    for (const f of this.files[r.drive].values()) {
      if (this.parentDir(f.path) !== dirPath) continue;
      const reqHidden = (f.attrs & (DOS_ATTR.HIDDEN | DOS_ATTR.SYSTEM)) !== 0;
      if (reqHidden && !(attrMask & (DOS_ATTR.HIDDEN | DOS_ATTR.SYSTEM))) continue;
      const name = this.baseName(f.path);
      if (regex.test(name)) {
        matches.push({ name, attrs: f.attrs, size: f.data.length, mtime: f.mtime });
      }
    }

    if (matches.length === 0) {
      return { ok: false, err: DOS_ERR.NO_MORE_FILES };
    }

    const searchKey = this.nextSearchId++;
    this.searchStates.set(searchKey, {
      drive: r.drive,
      dirPath,
      pattern,
      attrMask,
      matches,
      index: 1,
    });
    return { ok: true, searchKey, entry: matches[0] };
  }

  findNext(searchKey: number): { ok: boolean; entry?: { name: string; attrs: number; size: number; mtime: number }; err?: number } {
    const s = this.searchStates.get(searchKey);
    if (!s || s.index >= s.matches.length) {
      return { ok: false, err: DOS_ERR.NO_MORE_FILES };
    }
    const entry = s.matches[s.index++];
    return { ok: true, entry };
  }
}

function wildcardToRegex(pattern: string): RegExp {
  const esc = pattern.toUpperCase().replace(/[.+^${}()|[\]\\]/g, '\\$&');
  const reg = esc.replace(/\*/g, '.*').replace(/\?/g, '.');
  return new RegExp(`^${reg}$`, 'i');
}

export class VirtualFloppy {
  static readonly CYLS = 80;
  static readonly HEADS = 2;
  static readonly SECTORS = 18;
  static readonly SECTOR_SIZE = 512;
  static readonly TOTAL_BYTES = 80 * 2 * 18 * 512; // 1,474,560 bytes

  readonly data = new Uint8Array(VirtualFloppy.TOTAL_BYTES);

  reset(): void {
    this.data.fill(0);
  }

  chsToLba(cyl: number, head: number, sector: number): number | null {
    if (
      cyl < 0 ||
      cyl >= VirtualFloppy.CYLS ||
      head < 0 ||
      head >= VirtualFloppy.HEADS ||
      sector < 1 ||
      sector > VirtualFloppy.SECTORS
    ) {
      return null;
    }
    return ((cyl * VirtualFloppy.HEADS + head) * VirtualFloppy.SECTORS) + (sector - 1);
  }

  readSectors(cyl: number, head: number, sector: number, count: number): Uint8Array | null {
    const lba = this.chsToLba(cyl, head, sector);
    if (lba === null) return null;
    const start = lba * VirtualFloppy.SECTOR_SIZE;
    const len = count * VirtualFloppy.SECTOR_SIZE;
    if (start + len > this.data.length) return null;
    return this.data.slice(start, start + len);
  }

  writeSectors(cyl: number, head: number, sector: number, count: number, src: Uint8Array): boolean {
    const lba = this.chsToLba(cyl, head, sector);
    if (lba === null) return false;
    const start = lba * VirtualFloppy.SECTOR_SIZE;
    const len = count * VirtualFloppy.SECTOR_SIZE;
    if (start + len > this.data.length || src.length < len) return false;
    this.data.set(src.subarray(0, len), start);
    return true;
  }
}

function setCf(cpu: Cpu8086, cf: boolean): void {
  if (cf) cpu.regs.flags |= FLAG_MASKS.CF;
  else cpu.regs.flags &= ~FLAG_MASKS.CF;
}

function setZf(cpu: Cpu8086, zf: boolean): void {
  if (zf) cpu.regs.flags |= FLAG_MASKS.ZF;
  else cpu.regs.flags &= ~FLAG_MASKS.ZF;
}

function readAsciiZ(cpu: Cpu8086, seg: number, off: number, maxLen = 260): string {
  let out = '';
  for (let i = 0; i < maxLen; i++) {
    const b = cpu.readMem8(seg, (off + i) & 0xffff);
    if (b === 0) break;
    out += String.fromCharCode(b);
  }
  return out;
}

function writeAsciiZ(cpu: Cpu8086, seg: number, off: number, str: string): void {
  for (let i = 0; i < str.length; i++) {
    cpu.writeMem8(seg, (off + i) & 0xffff, str.charCodeAt(i) & 0xff);
  }
  cpu.writeMem8(seg, (off + str.length) & 0xffff, 0);
}

function syncBdaVideo(cpu: Cpu8086): void {
  const s = cpu.screen;
  cpu.writePhys8(0x0449, s.mode & 0xff);
  cpu.writePhys16(0x044a, s.cols);
  cpu.writePhys16(0x044e, (s.activePage & 7) * 0x1000);
  for (let p = 0; p < 8; p++) {
    const c = s.cursors[p] ?? { row: 0, col: 0 };
    cpu.writePhys8(0x0450 + p * 2, c.col & 0xff);
    cpu.writePhys8(0x0450 + p * 2 + 1, c.row & 0xff);
  }
  cpu.writePhys8(0x0462, s.activePage & 7);
  cpu.writePhys8(0x0484, Math.max(0, s.rows - 1) & 0xff);
}

function clearTextPage(cpu: Cpu8086, page: number, attr = 0x07): void {
  const cols = cpu.screen.cols;
  const rows = cpu.screen.rows;
  const base = 0xb8000 + (page & 7) * 0x1000;
  for (let i = 0; i < cols * rows; i++) {
    cpu.writePhys8(base + i * 2, 0x20);
    cpu.writePhys8(base + i * 2 + 1, attr & 0xff);
  }
  cpu.screen.textVersion++;
}

function clearAllTextVram(cpu: Cpu8086, attr = 0x07): void {
  for (let addr = 0xb8000; addr < 0xc0000; addr += 2) {
    cpu.writePhys8(addr, 0x20);
    cpu.writePhys8(addr + 1, attr & 0xff);
  }
  cpu.screen.textVersion++;
}

function scrollWindow(
  cpu: Cpu8086,
  page: number,
  direction: 'up' | 'down',
  lines: number,
  fillAttr: number,
  top: number,
  left: number,
  bottom: number,
  right: number,
): void {
  const cols = cpu.screen.cols;
  const rows = cpu.screen.rows;
  const r0 = Math.max(0, Math.min(rows - 1, top));
  const r1 = Math.max(r0, Math.min(rows - 1, bottom));
  const c0 = Math.max(0, Math.min(cols - 1, left));
  const c1 = Math.max(c0, Math.min(cols - 1, right));
  const base = 0xb8000 + (page & 7) * 0x1000;
  const height = r1 - r0 + 1;

  if (lines === 0 || lines >= height) {
    for (let r = r0; r <= r1; r++) {
      for (let c = c0; c <= c1; c++) {
        const p = base + (r * cols + c) * 2;
        cpu.writePhys8(p, 0x20);
        cpu.writePhys8(p + 1, fillAttr & 0xff);
      }
    }
  } else if (direction === 'up') {
    for (let r = r0; r <= r1 - lines; r++) {
      for (let c = c0; c <= c1; c++) {
        const dst = base + (r * cols + c) * 2;
        const src = base + ((r + lines) * cols + c) * 2;
        cpu.writePhys8(dst, cpu.ram[src]);
        cpu.writePhys8(dst + 1, cpu.ram[src + 1]);
      }
    }
    for (let r = r1 - lines + 1; r <= r1; r++) {
      for (let c = c0; c <= c1; c++) {
        const dst = base + (r * cols + c) * 2;
        cpu.writePhys8(dst, 0x20);
        cpu.writePhys8(dst + 1, fillAttr & 0xff);
      }
    }
  } else {
    for (let r = r1; r >= r0 + lines; r--) {
      for (let c = c0; c <= c1; c++) {
        const dst = base + (r * cols + c) * 2;
        const src = base + ((r - lines) * cols + c) * 2;
        cpu.writePhys8(dst, cpu.ram[src]);
        cpu.writePhys8(dst + 1, cpu.ram[src + 1]);
      }
    }
    for (let r = r0; r < r0 + lines; r++) {
      for (let c = c0; c <= c1; c++) {
        const dst = base + (r * cols + c) * 2;
        cpu.writePhys8(dst, 0x20);
        cpu.writePhys8(dst + 1, fillAttr & 0xff);
      }
    }
  }
  cpu.screen.textVersion++;
}

export function teletypeChar(cpu: Cpu8086, ch: number, page = cpu.screen.activePage): void {
  const b = ch & 0xff;
  const p = page & 7;
  const s = cpu.screen;
  const cur = s.cursors[p] ?? (s.cursors[p] = { row: 0, col: 0 });
  const cols = s.cols;
  const rows = s.rows;
  const base = 0xb8000 + p * 0x1000;

  if (b === 0x07) {
    cpu.onBeep?.();
  } else if (b === 0x08) {
    if (cur.col > 0) cur.col--;
  } else if (b === 0x0a) {
    cur.row++;
    if (cur.row >= rows) {
      scrollWindow(cpu, p, 'up', 1, 0x07, 0, 0, rows - 1, cols - 1);
      cur.row = rows - 1;
    }
    s.stdoutLog += '\n';
  } else if (b === 0x0d) {
    cur.col = 0;
  } else {
    const addr = base + (cur.row * cols + cur.col) * 2;
    cpu.writePhys8(addr, b);
    if (cpu.ram[addr + 1] === 0) {
      cpu.writePhys8(addr + 1, 0x07);
    }
    s.stdoutLog += String.fromCharCode(b);
    cur.col++;
    if (cur.col >= cols) {
      cur.col = 0;
      cur.row++;
      if (cur.row >= rows) {
        scrollWindow(cpu, p, 'up', 1, 0x07, 0, 0, rows - 1, cols - 1);
        cur.row = rows - 1;
      }
    }
    s.textVersion++;
  }
  syncBdaVideo(cpu);
}

function writeDtaEntry(
  cpu: Cpu8086,
  searchKey: number,
  entry: { name: string; attrs: number; size: number; mtime: number },
): void {
  const seg = cpu.dtaSegment;
  const off = cpu.dtaOffset;
  for (let i = 0; i < 43; i++) {
    cpu.writeMem8(seg, (off + i) & 0xffff, 0);
  }
  cpu.writeMem16(seg, off & 0xffff, searchKey & 0xffff);
  cpu.writeMem8(seg, (off + 21) & 0xffff, entry.attrs & 0xff);

  const d = new Date(entry.mtime);
  const time =
    ((d.getHours() & 0x1f) << 11) |
    ((d.getMinutes() & 0x3f) << 5) |
    ((Math.floor(d.getSeconds() / 2)) & 0x1f);
  const date =
    (((Math.max(1980, d.getFullYear()) - 1980) & 0x7f) << 9) |
    (((d.getMonth() + 1) & 0x0f) << 5) |
    (d.getDate() & 0x1f);

  cpu.writeMem16(seg, (off + 22) & 0xffff, time);
  cpu.writeMem16(seg, (off + 24) & 0xffff, date);
  cpu.writeMem32(seg, (off + 26) & 0xffff, entry.size >>> 0);

  const name = entry.name.slice(0, 12);
  writeAsciiZ(cpu, seg, (off + 30) & 0xffff, name);
}

export function dispatchBiosDosInterrupt(
  cpu: Cpu8086,
  intNum: number,
): 'continue' | 'halt' | 'waiting_key' {
  const vec = intNum & 0xff;
  const ah = (cpu.regs.ax >> 8) & 0xff;
  const al = cpu.regs.ax & 0xff;

  switch (vec) {
    case 0x00:
      cpu.errorMessage = 'Divide error (INT 00h)';
      return 'halt';

    case 0x04:
      return 'continue';

    case 0x10:
      return handleInt10(cpu, ah, al);

    case 0x11:
      cpu.regs.ax = cpu.ram[0x0410] | (cpu.ram[0x0411] << 8);
      return 'continue';

    case 0x12:
      cpu.regs.ax = cpu.ram[0x0413] | (cpu.ram[0x0414] << 8);
      return 'continue';

    case 0x13:
      return handleInt13(cpu, ah, al);

    case 0x15:
      if (ah === 0x86) {
        setCf(cpu, false);
      }
      return 'continue';

    case 0x16:
      if (ah === 0x00 || ah === 0x10) {
        const key = cpu.popKey();
        if (!key) return 'waiting_key';
        cpu.regs.ax = ((key.scancode & 0xff) << 8) | (key.ascii & 0xff);
      } else if (ah === 0x01 || ah === 0x11) {
        const key = cpu.peekKey();
        if (!key) {
          setZf(cpu, true);
        } else {
          setZf(cpu, false);
          cpu.regs.ax = ((key.scancode & 0xff) << 8) | (key.ascii & 0xff);
        }
      }
      return 'continue';

    case 0x17:
      if (ah === 0x00) {
        cpu.portBus.writeByte(130, al);
      }
      cpu.regs.ax = (0x90 << 8) | al;
      return 'continue';

    case 0x19:
      return 'halt';

    case 0x1a:
      if (ah === 0x00) {
        const now = new Date();
        const msMidnight =
          ((now.getHours() * 3600 + now.getMinutes() * 60 + now.getSeconds()) * 1000) +
          now.getMilliseconds();
        const ticks = Math.floor((msMidnight / 1000) * 18.20648) >>> 0;
        cpu.regs.cx = (ticks >>> 16) & 0xffff;
        cpu.regs.dx = ticks & 0xffff;
        cpu.regs.ax = cpu.regs.ax & 0xff00; // AL = 0
      }
      return 'continue';

    case 0x20:
      return 'halt';

    case 0x21:
      return handleInt21(cpu, ah, al);

    case 0x33:
      return handleInt33(cpu);

    default:
      return 'continue';
  }
}

function handleInt10(cpu: Cpu8086, ah: number, al: number): 'continue' {
  const s = cpu.screen;
  switch (ah) {
    case 0x00: {
      const mode: VideoMode = al === 0x00 ? 0x00 : al === 0x13 ? 0x13 : 0x03;
      s.mode = mode;
      s.cols = mode === 0x03 ? 80 : 40;
      s.rows = 25;
      s.activePage = 0;
      s.cursors = Array.from({ length: 8 }, () => ({ row: 0, col: 0 }));
      if (mode === 0x13) {
        for (let i = 0xa0000; i < 0xafa00; i++) {
          cpu.writePhys8(i, 0);
        }
        s.vgaVersion++;
      } else {
        clearAllTextVram(cpu, 0x07);
      }
      syncBdaVideo(cpu);
      break;
    }

    case 0x01: {
      const ch = (cpu.regs.cx >> 8) & 0xff;
      const cl = cpu.regs.cx & 0xff;
      s.cursorStart = ch & 0x1f;
      s.cursorEnd = cl & 0x1f;
      s.cursorVisible = (ch & 0x20) === 0;
      break;
    }

    case 0x02: {
      const page = ((cpu.regs.bx >> 8) & 0xff) & 7;
      const row = Math.min(s.rows - 1, (cpu.regs.dx >> 8) & 0xff);
      const col = Math.min(s.cols - 1, cpu.regs.dx & 0xff);
      s.cursors[page] = { row, col };
      syncBdaVideo(cpu);
      break;
    }

    case 0x03: {
      const page = ((cpu.regs.bx >> 8) & 0xff) & 7;
      const cur = s.cursors[page] ?? { row: 0, col: 0 };
      cpu.regs.dx = ((cur.row & 0xff) << 8) | (cur.col & 0xff);
      cpu.regs.cx = ((s.cursorStart & 0xff) << 8) | (s.cursorEnd & 0xff);
      break;
    }

    case 0x05: {
      s.activePage = al & 7;
      syncBdaVideo(cpu);
      break;
    }

    case 0x06:
    case 0x07: {
      const bh = (cpu.regs.bx >> 8) & 0xff;
      const ch = (cpu.regs.cx >> 8) & 0xff;
      const cl = cpu.regs.cx & 0xff;
      const dh = (cpu.regs.dx >> 8) & 0xff;
      const dl = cpu.regs.dx & 0xff;
      scrollWindow(cpu, s.activePage, ah === 0x06 ? 'up' : 'down', al, bh, ch, cl, dh, dl);
      break;
    }

    case 0x08: {
      const page = ((cpu.regs.bx >> 8) & 0xff) & 7;
      const cur = s.cursors[page] ?? { row: 0, col: 0 };
      const addr = 0xb8000 + page * 0x1000 + (cur.row * s.cols + cur.col) * 2;
      cpu.regs.ax = (cpu.ram[addr + 1] << 8) | cpu.ram[addr];
      break;
    }

    case 0x09:
    case 0x0a: {
      const page = ((cpu.regs.bx >> 8) & 0xff) & 7;
      const attr = cpu.regs.bx & 0xff;
      const count = cpu.regs.cx;
      const cur = s.cursors[page] ?? { row: 0, col: 0 };
      const pageBase = 0xb8000 + page * 0x1000;
      const totalCells = s.cols * s.rows;
      let cell = cur.row * s.cols + cur.col;
      for (let i = 0; i < count && cell < totalCells; i++, cell++) {
        const addr = pageBase + cell * 2;
        cpu.writePhys8(addr, al);
        if (ah === 0x09) {
          cpu.writePhys8(addr + 1, attr);
        }
      }
      s.textVersion++;
      break;
    }

    case 0x0c: {
      if (s.mode === 0x13) {
        const x = cpu.regs.cx;
        const y = cpu.regs.dx;
        if (x >= 0 && x < 320 && y >= 0 && y < 200) {
          cpu.writePhys8(0xa0000 + y * 320 + x, al);
          s.vgaVersion++;
        }
      }
      break;
    }

    case 0x0d: {
      if (s.mode === 0x13) {
        const x = cpu.regs.cx;
        const y = cpu.regs.dx;
        const px = x >= 0 && x < 320 && y >= 0 && y < 200 ? cpu.ram[0xa0000 + y * 320 + x] : 0;
        cpu.regs.ax = (cpu.regs.ax & 0xff00) | px;
      }
      break;
    }

    case 0x0e: {
      teletypeChar(cpu, al, s.activePage);
      break;
    }

    case 0x0f: {
      cpu.regs.ax = ((s.cols & 0xff) << 8) | (s.mode & 0xff);
      cpu.regs.bx = (cpu.regs.bx & 0x00ff) | ((s.activePage & 7) << 8);
      break;
    }

    case 0x10: {
      if (al === 0x03) {
        // Toggle blink/intensity bit in BDA 0040:0065 (bit 5)
        const bl = cpu.regs.bx & 1;
        const cur = cpu.ram[0x0465];
        cpu.writePhys8(0x0465, bl ? cur | 0x20 : cur & ~0x20);
      }
      break;
    }

    case 0x13: {
      const page = ((cpu.regs.bx >> 8) & 0xff) & 7;
      const attr = cpu.regs.bx & 0xff;
      const count = cpu.regs.cx;
      const startRow = Math.min(s.rows - 1, (cpu.regs.dx >> 8) & 0xff);
      const startCol = Math.min(s.cols - 1, cpu.regs.dx & 0xff);
      const saved = { ...(s.cursors[page] ?? { row: 0, col: 0 }) };
      s.cursors[page] = { row: startRow, col: startCol };
      const bp = cpu.regs.bp;

      for (let i = 0; i < count; i++) {
        const off = (bp + i * (al >= 2 ? 2 : 1)) & 0xffff;
        const ch = cpu.readMem8(cpu.regs.es, off);
        const charAttr = al >= 2 ? cpu.readMem8(cpu.regs.es, (off + 1) & 0xffff) : attr;
        if (ch === 0x07 || ch === 0x08 || ch === 0x0a || ch === 0x0d) {
          teletypeChar(cpu, ch, page);
        } else {
          const cur = s.cursors[page];
          const addr = 0xb8000 + page * 0x1000 + (cur.row * s.cols + cur.col) * 2;
          cpu.writePhys8(addr, ch);
          cpu.writePhys8(addr + 1, charAttr);
          cur.col++;
          if (cur.col >= s.cols) {
            cur.col = 0;
            cur.row++;
            if (cur.row >= s.rows) {
              scrollWindow(cpu, page, 'up', 1, 0x07, 0, 0, s.rows - 1, s.cols - 1);
              cur.row = s.rows - 1;
            }
          }
          s.textVersion++;
        }
      }
      if ((al & 1) === 0) {
        s.cursors[page] = saved;
      }
      syncBdaVideo(cpu);
      break;
    }
  }
  return 'continue';
}

function handleInt13(cpu: Cpu8086, ah: number, al: number): 'continue' {
  const drive = cpu.regs.dx & 0xff;
  const head = (cpu.regs.dx >> 8) & 0xff;
  const ch = (cpu.regs.cx >> 8) & 0xff;
  const cl = cpu.regs.cx & 0xff;
  const cyl = ch | ((cl & 0xc0) << 2);
  const sector = cl & 0x3f;

  switch (ah) {
    case 0x00:
      setCf(cpu, false);
      cpu.regs.ax = cpu.regs.ax & 0x00ff; // AH = 0
      break;

    case 0x02: {
      if (drive !== 0) {
        setCf(cpu, true);
        cpu.regs.ax = (0x01 << 8) | 0;
        break;
      }
      const data = cpu.floppy.readSectors(cyl, head, sector, al);
      if (!data) {
        setCf(cpu, true);
        cpu.regs.ax = (0x04 << 8) | 0;
        break;
      }
      const baseOff = cpu.regs.bx;
      for (let i = 0; i < data.length; i++) {
        cpu.writeMem8(cpu.regs.es, (baseOff + i) & 0xffff, data[i]);
      }
      setCf(cpu, false);
      cpu.regs.ax = al & 0xff; // AH = 0, AL = count
      break;
    }

    case 0x03: {
      if (drive !== 0) {
        setCf(cpu, true);
        cpu.regs.ax = (0x01 << 8) | 0;
        break;
      }
      const len = al * VirtualFloppy.SECTOR_SIZE;
      const buf = new Uint8Array(len);
      const baseOff = cpu.regs.bx;
      for (let i = 0; i < len; i++) {
        buf[i] = cpu.readMem8(cpu.regs.es, (baseOff + i) & 0xffff);
      }
      const ok = cpu.floppy.writeSectors(cyl, head, sector, al, buf);
      if (!ok) {
        setCf(cpu, true);
        cpu.regs.ax = (0x04 << 8) | 0;
        break;
      }
      setCf(cpu, false);
      cpu.regs.ax = al & 0xff;
      break;
    }

    case 0x08: {
      if (drive !== 0) {
        setCf(cpu, true);
        cpu.regs.ax = (0x07 << 8) | (cpu.regs.ax & 0xff);
        break;
      }
      setCf(cpu, false);
      cpu.regs.ax = cpu.regs.ax & 0x00ff;
      cpu.regs.bx = (cpu.regs.bx & 0xff00) | 0x04;
      cpu.regs.cx = ((79 & 0xff) << 8) | 18;
      cpu.regs.dx = (1 << 8) | 1;
      cpu.regs.es = 0xf400;
      cpu.regs.di = 0xafc7;
      break;
    }

    default:
      setCf(cpu, true);
      cpu.regs.ax = (0x01 << 8) | al;
      break;
  }
  return 'continue';
}

function handleInt21(cpu: Cpu8086, ah: number, al: number): 'continue' | 'halt' | 'waiting_key' {
  switch (ah) {
    case 0x01: {
      const key = cpu.popKey();
      if (!key) return 'waiting_key';
      if (key.ascii !== 0) {
        teletypeChar(cpu, key.ascii);
      }
      cpu.regs.ax = (cpu.regs.ax & 0xff00) | (key.ascii & 0xff);
      return 'continue';
    }

    case 0x02: {
      const dl = cpu.regs.dx & 0xff;
      teletypeChar(cpu, dl);
      cpu.regs.ax = (cpu.regs.ax & 0xff00) | dl;
      return 'continue';
    }

    case 0x05: {
      const dl = cpu.regs.dx & 0xff;
      cpu.portBus.writeByte(130, dl);
      return 'continue';
    }

    case 0x06: {
      const dl = cpu.regs.dx & 0xff;
      if (dl === 0xff) {
        const key = cpu.popKey();
        if (!key) {
          setZf(cpu, true);
          cpu.regs.ax = cpu.regs.ax & 0xff00;
        } else {
          setZf(cpu, false);
          cpu.regs.ax = (cpu.regs.ax & 0xff00) | (key.ascii & 0xff);
        }
      } else {
        teletypeChar(cpu, dl);
        cpu.regs.ax = (cpu.regs.ax & 0xff00) | dl;
      }
      return 'continue';
    }

    case 0x07:
    case 0x08: {
      const key = cpu.popKey();
      if (!key) return 'waiting_key';
      cpu.regs.ax = (cpu.regs.ax & 0xff00) | (key.ascii & 0xff);
      return 'continue';
    }

    case 0x09: {
      const ds = cpu.regs.ds;
      const dx = cpu.regs.dx;
      for (let i = 0; i < 65536; i++) {
        const b = cpu.readMem8(ds, (dx + i) & 0xffff);
        if (b === 0x24) break; // '$'
        teletypeChar(cpu, b);
      }
      cpu.regs.ax = (cpu.regs.ax & 0xff00) | 0x24;
      return 'continue';
    }

    case 0x0a: {
      const ds = cpu.regs.ds;
      const dx = cpu.regs.dx;
      const maxLen = cpu.readMem8(ds, dx);
      if (maxLen === 0) return 'continue';

      while (true) {
        const key = cpu.popKey();
        if (!key) return 'waiting_key';
        const ch = key.ascii & 0xff;
        if (ch === 0) continue; // ignore extended non-ASCII keys during line input

        if (ch === 0x0d) {
          teletypeChar(cpu, 0x0d);
          const count = cpu.dosLineBuffer.length;
          cpu.writeMem8(ds, (dx + 1) & 0xffff, count & 0xff);
          for (let i = 0; i < count; i++) {
            cpu.writeMem8(ds, (dx + 2 + i) & 0xffff, cpu.dosLineBuffer[i]);
          }
          cpu.writeMem8(ds, (dx + 2 + count) & 0xffff, 0x0d);
          cpu.dosLineBuffer = [];
          return 'continue';
        } else if (ch === 0x08) {
          if (cpu.dosLineBuffer.length > 0) {
            cpu.dosLineBuffer.pop();
            teletypeChar(cpu, 0x08);
            teletypeChar(cpu, 0x20);
            teletypeChar(cpu, 0x08);
          }
        } else if (cpu.dosLineBuffer.length < maxLen - 1) {
          cpu.dosLineBuffer.push(ch);
          teletypeChar(cpu, ch);
        } else {
          cpu.onBeep?.();
        }
      }
    }

    case 0x0b: {
      const has = cpu.peekKey() !== undefined;
      cpu.regs.ax = (cpu.regs.ax & 0xff00) | (has ? 0xff : 0x00);
      return 'continue';
    }

    case 0x0c: {
      cpu.clearKeys();
      if (al === 0x01 || al === 0x06 || al === 0x07 || al === 0x08 || al === 0x0a) {
        return handleInt21(cpu, al, 0);
      }
      return 'continue';
    }

    case 0x0e: {
      const drives = cpu.vdrive.selectDrive(cpu.regs.dx & 0xff);
      cpu.regs.ax = (cpu.regs.ax & 0xff00) | (drives & 0xff);
      return 'continue';
    }

    case 0x19: {
      cpu.regs.ax = (cpu.regs.ax & 0xff00) | (cpu.vdrive.getCurrentDrive() & 0xff);
      return 'continue';
    }

    case 0x1a: {
      cpu.dtaSegment = cpu.regs.ds;
      cpu.dtaOffset = cpu.regs.dx;
      return 'continue';
    }

    case 0x25: {
      const base = (al & 0xff) * 4;
      cpu.writePhys16(base, cpu.regs.dx);
      cpu.writePhys16(base + 2, cpu.regs.ds);
      return 'continue';
    }

    case 0x2a: {
      const now = new Date();
      cpu.regs.cx = now.getFullYear() & 0xffff;
      cpu.regs.dx = (((now.getMonth() + 1) & 0xff) << 8) | (now.getDate() & 0xff);
      cpu.regs.ax = (cpu.regs.ax & 0xff00) | (now.getDay() & 0xff);
      return 'continue';
    }

    case 0x2c: {
      const now = new Date();
      cpu.regs.cx = ((now.getHours() & 0xff) << 8) | (now.getMinutes() & 0xff);
      const hundredths = Math.floor(now.getMilliseconds() / 10);
      cpu.regs.dx = ((now.getSeconds() & 0xff) << 8) | (hundredths & 0xff);
      return 'continue';
    }

    case 0x2f: {
      cpu.regs.es = cpu.dtaSegment;
      cpu.regs.bx = cpu.dtaOffset;
      return 'continue';
    }

    case 0x35: {
      const base = (al & 0xff) * 4;
      cpu.regs.bx = cpu.ram[base] | (cpu.ram[base + 1] << 8);
      cpu.regs.es = cpu.ram[base + 2] | (cpu.ram[base + 3] << 8);
      return 'continue';
    }

    case 0x39: {
      const path = readAsciiZ(cpu, cpu.regs.ds, cpu.regs.dx);
      const r = cpu.vdrive.mkdir(path);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.ACCESS_DENIED;
      } else {
        setCf(cpu, false);
      }
      return 'continue';
    }

    case 0x3a: {
      const path = readAsciiZ(cpu, cpu.regs.ds, cpu.regs.dx);
      const r = cpu.vdrive.rmdir(path);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.ACCESS_DENIED;
      } else {
        setCf(cpu, false);
      }
      return 'continue';
    }

    case 0x3b: {
      const path = readAsciiZ(cpu, cpu.regs.ds, cpu.regs.dx);
      const r = cpu.vdrive.chdir(path);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.PATH_NOT_FOUND;
      } else {
        setCf(cpu, false);
      }
      return 'continue';
    }

    case 0x3c: {
      const path = readAsciiZ(cpu, cpu.regs.ds, cpu.regs.dx);
      const r = cpu.vdrive.createFile(path, cpu.regs.cx);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.ACCESS_DENIED;
      } else {
        setCf(cpu, false);
        cpu.regs.ax = r.handle!;
      }
      return 'continue';
    }

    case 0x3d: {
      const path = readAsciiZ(cpu, cpu.regs.ds, cpu.regs.dx);
      const r = cpu.vdrive.openFile(path, al);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.FILE_NOT_FOUND;
      } else {
        setCf(cpu, false);
        cpu.regs.ax = r.handle!;
      }
      return 'continue';
    }

    case 0x3e: {
      const r = cpu.vdrive.closeFile(cpu.regs.bx);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.INVALID_HANDLE;
      } else {
        setCf(cpu, false);
      }
      return 'continue';
    }

    case 0x3f: {
      const fd = cpu.regs.bx;
      const count = cpu.regs.cx;
      if (fd === 0) {
        // STDIN read
        const out: number[] = [];
        while (out.length < count) {
          const k = cpu.popKey();
          if (!k) {
            if (out.length === 0) return 'waiting_key';
            break;
          }
          out.push(k.ascii & 0xff);
          if (k.ascii === 0x0d) break;
        }
        for (let i = 0; i < out.length; i++) {
          cpu.writeMem8(cpu.regs.ds, (cpu.regs.dx + i) & 0xffff, out[i]);
        }
        setCf(cpu, false);
        cpu.regs.ax = out.length;
        return 'continue';
      }
      const r = cpu.vdrive.readFile(fd, count);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.INVALID_HANDLE;
      } else {
        const bytes = r.bytes!;
        for (let i = 0; i < bytes.length; i++) {
          cpu.writeMem8(cpu.regs.ds, (cpu.regs.dx + i) & 0xffff, bytes[i]);
        }
        setCf(cpu, false);
        cpu.regs.ax = bytes.length;
      }
      return 'continue';
    }

    case 0x40: {
      const fd = cpu.regs.bx;
      const count = cpu.regs.cx;
      if (fd === 1 || fd === 2) {
        for (let i = 0; i < count; i++) {
          teletypeChar(cpu, cpu.readMem8(cpu.regs.ds, (cpu.regs.dx + i) & 0xffff));
        }
        setCf(cpu, false);
        cpu.regs.ax = count;
        return 'continue';
      }
      const buf = new Uint8Array(count);
      for (let i = 0; i < count; i++) {
        buf[i] = cpu.readMem8(cpu.regs.ds, (cpu.regs.dx + i) & 0xffff);
      }
      const r = cpu.vdrive.writeFile(fd, buf);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.INVALID_HANDLE;
      } else {
        setCf(cpu, false);
        cpu.regs.ax = r.written!;
      }
      return 'continue';
    }

    case 0x41: {
      const path = readAsciiZ(cpu, cpu.regs.ds, cpu.regs.dx);
      const r = cpu.vdrive.unlink(path);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.FILE_NOT_FOUND;
      } else {
        setCf(cpu, false);
      }
      return 'continue';
    }

    case 0x42: {
      const combined = ((cpu.regs.cx << 16) | cpu.regs.dx) | 0;
      const r = cpu.vdrive.seek(cpu.regs.bx, al, combined);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.INVALID_HANDLE;
      } else {
        setCf(cpu, false);
        cpu.regs.dx = (r.pos! >>> 16) & 0xffff;
        cpu.regs.ax = r.pos! & 0xffff;
      }
      return 'continue';
    }

    case 0x43: {
      const path = readAsciiZ(cpu, cpu.regs.ds, cpu.regs.dx);
      const r = cpu.vdrive.chmod(path, al === 1, cpu.regs.cx);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.FILE_NOT_FOUND;
      } else {
        setCf(cpu, false);
        if (al === 0) cpu.regs.cx = r.attrs!;
      }
      return 'continue';
    }

    case 0x47: {
      const r = cpu.vdrive.getCwd(cpu.regs.dx & 0xff);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.PATH_NOT_FOUND;
      } else {
        writeAsciiZ(cpu, cpu.regs.ds, cpu.regs.si, r.path!);
        setCf(cpu, false);
        cpu.regs.ax = 0x0100;
      }
      return 'continue';
    }

    case 0x48:
    case 0x49:
    case 0x4a: {
      setCf(cpu, false);
      return 'continue';
    }

    case 0x4c: {
      cpu.exitCode = al;
      return 'halt';
    }

    case 0x4e: {
      const pattern = readAsciiZ(cpu, cpu.regs.ds, cpu.regs.dx);
      const r = cpu.vdrive.findFirst(pattern, cpu.regs.cx);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.NO_MORE_FILES;
      } else {
        writeDtaEntry(cpu, r.searchKey!, r.entry!);
        setCf(cpu, false);
        cpu.regs.ax = 0;
      }
      return 'continue';
    }

    case 0x4f: {
      const searchKey = cpu.readMem16(cpu.dtaSegment, cpu.dtaOffset);
      const r = cpu.vdrive.findNext(searchKey);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.NO_MORE_FILES;
      } else {
        writeDtaEntry(cpu, searchKey, r.entry!);
        setCf(cpu, false);
        cpu.regs.ax = 0;
      }
      return 'continue';
    }

    case 0x56: {
      const oldPath = readAsciiZ(cpu, cpu.regs.ds, cpu.regs.dx);
      const newPath = readAsciiZ(cpu, cpu.regs.es, cpu.regs.di);
      const r = cpu.vdrive.rename(oldPath, newPath);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.FILE_NOT_FOUND;
      } else {
        setCf(cpu, false);
      }
      return 'continue';
    }

    case 0x57: {
      const r = cpu.vdrive.getSetFileTime(cpu.regs.bx, al === 1, cpu.regs.cx, cpu.regs.dx);
      if (!r.ok) {
        setCf(cpu, true);
        cpu.regs.ax = r.err ?? DOS_ERR.INVALID_HANDLE;
      } else {
        setCf(cpu, false);
        if (al === 0) {
          cpu.regs.cx = r.time!;
          cpu.regs.dx = r.date!;
        }
      }
      return 'continue';
    }

    default:
      setCf(cpu, true);
      cpu.regs.ax = DOS_ERR.INVALID_FUNCTION;
      return 'continue';
  }
}

function handleInt33(cpu: Cpu8086): 'continue' {
  switch (cpu.regs.ax) {
    case 0x0000:
      cpu.mouse.installed = true;
      cpu.mouse.visible = false;
      cpu.regs.ax = 0xffff;
      cpu.regs.bx = 2;
      break;
    case 0x0001:
      cpu.mouse.visible = true;
      break;
    case 0x0002:
      cpu.mouse.visible = false;
      break;
    case 0x0003:
      cpu.regs.bx = cpu.mouse.buttons & 0x07;
      cpu.regs.cx = (cpu.mouse.x * (cpu.screen.mode === 0x13 ? 2 : 1)) & 0xffff;
      cpu.regs.dx = cpu.mouse.y & 0xffff;
      break;
    case 0x0004:
      cpu.mouse.x = Math.floor(cpu.regs.cx / (cpu.screen.mode === 0x13 ? 2 : 1));
      cpu.mouse.y = cpu.regs.dx;
      break;
  }
  return 'continue';
}

export function physToSegOff(phys: number): { seg: number; off: number } {
  const p = phys & 0xfffff;
  return { seg: (p >>> 4) & 0xffff, off: p & 0xf };
}
export { physAddr };

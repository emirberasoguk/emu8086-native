export interface RustHealthStatus {
  online: boolean;
  engine: string;
  version?: string;
  latencyMs?: number;
}

export interface RustAssembleVerification {
  ok: boolean;
  byteCount?: number;
  format?: string;
  matchedJs?: boolean;
  error?: string;
  durationMs?: number;
}

/**
 * Probes the native Rust backend (`emu8086-native`) at `/api/health`.
 * Fails gracefully when running purely in standalone Vite/browser mode.
 */
export async function checkRustHealth(): Promise<RustHealthStatus> {
  const start = performance.now();
  const controller = new AbortController();
  const timer = window.setTimeout(() => controller.abort(), 1800);
  try {
    const res = await fetch('/api/health', {
      method: 'GET',
      headers: { Accept: 'application/json' },
      signal: controller.signal,
    });
    window.clearTimeout(timer);
    if (!res.ok) {
      return { online: false, engine: 'Standalone JS Engine' };
    }
    const latencyMs = Math.max(1, Math.round(performance.now() - start));
    let data: Record<string, unknown> = {};
    try {
      data = (await res.json()) as Record<string, unknown>;
    } catch {
      // Non-JSON 200 OK still indicates backend is live
    }
    const version =
      typeof data.version === 'string'
        ? data.version
        : typeof data.emu_version === 'string'
        ? data.emu_version
        : '4.08';
    const engine =
      typeof data.engine === 'string'
        ? data.engine
        : 'Native Rust Engine';
    return {
      online: true,
      engine,
      version,
      latencyMs,
    };
  } catch {
    window.clearTimeout(timer);
    return { online: false, engine: 'Standalone JS Engine' };
  }
}

/**
 * Optionally verifies/syncs assembly output with the Native Rust backend (`/api/assemble`).
 * Never blocks or breaks synchronous 60fps UI stepping.
 */
export async function verifyAssembleWithRust(
  source: string,
  jsBytes: Uint8Array | number[] | null,
): Promise<RustAssembleVerification | null> {
  const start = performance.now();
  const controller = new AbortController();
  const timer = window.setTimeout(() => controller.abort(), 3000);
  try {
    const res = await fetch('/api/assemble', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Accept: 'application/json',
      },
      body: JSON.stringify({ source, code: source }),
      signal: controller.signal,
    });
    window.clearTimeout(timer);
    if (!res.ok) {
      return null;
    }
    const data = (await res.json()) as Record<string, unknown>;
    const durationMs = Math.max(1, Math.round(performance.now() - start));

    const ok = data.ok !== false && !data.error;
    const rawBytes = Array.isArray(data.binary)
      ? (data.binary as number[])
      : Array.isArray(data.bytes)
      ? (data.bytes as number[])
      : null;

    let matchedJs: boolean | undefined;
    if (rawBytes && jsBytes) {
      if (rawBytes.length === jsBytes.length) {
        matchedJs = rawBytes.every((b, i) => (b & 0xff) === (jsBytes[i] & 0xff));
      } else {
        matchedJs = false;
      }
    }

    return {
      ok,
      byteCount: rawBytes?.length,
      format: typeof data.format === 'string' ? data.format : undefined,
      matchedJs,
      error: typeof data.error === 'string' ? data.error : undefined,
      durationMs,
    };
  } catch {
    window.clearTimeout(timer);
    return null;
  }
}

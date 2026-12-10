export interface BitLabResult {
  u32: number;
  i32: number;
  hexBE: string;
  hexLE: string;
  float32: string;
  bits: number[]; // 32 bits from MSB (31) to LSB (0)
}

export function parseUint32Input(raw: string): number {
  const s = raw.trim().replace(/\s+/g, '');
  if (!s) return 0;
  if (/^0x[0-9a-f]+$/i.test(s)) {
    return (Number.parseInt(s.slice(2), 16) >>> 0);
  }
  if (/^0b[01]+$/i.test(s)) {
    return (Number.parseInt(s.slice(2), 2) >>> 0);
  }
  if (/^-?\d+$/.test(s)) {
    return (Number.parseInt(s, 10) >>> 0);
  }
  if (/^[0-9a-f]+$/i.test(s)) {
    return (Number.parseInt(s, 16) >>> 0);
  }
  return 0;
}

export function swapEndian32(val: number): number {
  const u = val >>> 0;
  return (
    ((u & 0xff) << 24) |
    ((u & 0xff00) << 8) |
    ((u >>> 8) & 0xff00) |
    ((u >>> 24) & 0xff)
  ) >>> 0;
}

export function inspectUint32(val: number): BitLabResult {
  const u = val >>> 0;
  const buf = new ArrayBuffer(4);
  const view = new DataView(buf);
  view.setUint32(0, u, false);
  const i32 = view.getInt32(0, false);
  const f32 = view.getFloat32(0, false);
  const le = swapEndian32(u);

  const bits: number[] = [];
  for (let b = 31; b >= 0; b -= 1) {
    bits.push((u >>> b) & 1);
  }

  return {
    u32: u,
    i32,
    hexBE: `0x${u.toString(16).toUpperCase().padStart(8, '0')}`,
    hexLE: `0x${le.toString(16).toUpperCase().padStart(8, '0')}`,
    float32: Number.isFinite(f32) ? String(Number(f32.toPrecision(6))) : String(f32),
    bits,
  };
}

export function toggleBit32(val: number, bitIndex: number): number {
  if (bitIndex < 0 || bitIndex > 31) return val >>> 0;
  return ((val >>> 0) ^ (1 << bitIndex)) >>> 0;
}

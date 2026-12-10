// Compact offline QR Code (Byte mode, ECC Level L, Version 1..6) SVG generator

const GF_EXP = new Uint8Array(512);
const GF_LOG = new Uint8Array(256);
(() => {
  let x = 1;
  for (let i = 0; i < 255; i += 1) {
    GF_EXP[i] = x;
    GF_LOG[x] = i;
    x <<= 1;
    if (x & 0x100) x ^= 0x11d;
  }
  for (let i = 255; i < 512; i += 1) {
    GF_EXP[i] = GF_EXP[i - 255];
  }
})();

function gfMul(a: number, b: number): number {
  if (a === 0 || b === 0) return 0;
  return GF_EXP[GF_LOG[a] + GF_LOG[b]];
}

function rsPoly(ecLen: number): Uint8Array {
  let poly = new Uint8Array([1]);
  for (let i = 0; i < ecLen; i += 1) {
    const next = new Uint8Array(poly.length + 1);
    const factor = GF_EXP[i];
    for (let j = 0; j < poly.length; j += 1) {
      next[j] ^= poly[j];
      next[j + 1] ^= gfMul(poly[j], factor);
    }
    poly = next;
  }
  return poly;
}

function rsEncode(data: Uint8Array, ecLen: number): Uint8Array {
  const gen = rsPoly(ecLen);
  const res = new Uint8Array(data.length + ecLen);
  res.set(data, 0);
  for (let i = 0; i < data.length; i += 1) {
    const coef = res[i];
    if (coef !== 0) {
      for (let j = 0; j < gen.length; j += 1) {
        res[i + j] ^= gfMul(gen[j], coef);
      }
    }
  }
  return res.slice(data.length);
}

// Version 1..6 (ECC-L): [totalDataBytes, ecBytesPerBlock, alignPos]
const VERSIONS: Array<{ cap: number; ec: number; align: number[] }> = [
  { cap: 19, ec: 7, align: [] },
  { cap: 34, ec: 10, align: [6, 18] },
  { cap: 55, ec: 15, align: [6, 22] },
  { cap: 80, ec: 20, align: [6, 26] },
  { cap: 108, ec: 26, align: [6, 30] },
  { cap: 136, ec: 36, align: [6, 34] },
];

export function buildQrMatrix(text: string): boolean[][] {
  const bytes = new TextEncoder().encode(text);
  let ver = 1;
  for (let v = 0; v < VERSIONS.length; v += 1) {
    if (bytes.length + 2 <= VERSIONS[v].cap) {
      ver = v + 1;
      break;
    }
    ver = v + 1;
  }
  const spec = VERSIONS[ver - 1];
  const size = ver * 4 + 17;

  // Encode bits: Mode 0100 (4b) + len (8b) + payload + terminator + pad
  const bits: number[] = [];
  const pushBits = (val: number, len: number) => {
    for (let i = len - 1; i >= 0; i -= 1) {
      bits.push((val >>> i) & 1);
    }
  };
  pushBits(0b0100, 4);
  pushBits(Math.min(bytes.length, spec.cap - 2), 8);
  for (let i = 0; i < Math.min(bytes.length, spec.cap - 2); i += 1) {
    pushBits(bytes[i], 8);
  }
  const maxBits = spec.cap * 8;
  for (let i = 0; i < 4 && bits.length < maxBits; i += 1) bits.push(0);
  while (bits.length % 8 !== 0) bits.push(0);
  const padBytes = [0xec, 0x11];
  let pi = 0;
  while (bits.length < maxBits) {
    pushBits(padBytes[pi % 2], 8);
    pi += 1;
  }

  const dataCw = new Uint8Array(spec.cap);
  for (let i = 0; i < spec.cap; i += 1) {
    let b = 0;
    for (let j = 0; j < 8; j += 1) b = (b << 1) | bits[i * 8 + j];
    dataCw[i] = b;
  }
  const ecCw = rsEncode(dataCw, spec.ec);
  const allCw = new Uint8Array(dataCw.length + ecCw.length);
  allCw.set(dataCw, 0);
  allCw.set(ecCw, dataCw.length);

  const mat: Array<Array<boolean | null>> = Array.from({ length: size }, () =>
    Array<boolean | null>(size).fill(null),
  );
  const reserved: boolean[][] = Array.from({ length: size }, () =>
    Array<boolean>(size).fill(false),
  );

  const setMod = (r: number, c: number, dark: boolean, res = true) => {
    if (r >= 0 && r < size && c >= 0 && c < size) {
      mat[r][c] = dark;
      if (res) reserved[r][c] = true;
    }
  };

  const placeFinder = (r0: number, c0: number) => {
    for (let dr = -1; dr <= 7; dr += 1) {
      for (let dc = -1; dc <= 7; dc += 1) {
        const r = r0 + dr;
        const c = c0 + dc;
        if (r < 0 || r >= size || c < 0 || c >= size) continue;
        const inOuter = dr >= 0 && dr <= 6 && dc >= 0 && dc <= 6;
        const onBorder = dr === 0 || dr === 6 || dc === 0 || dc === 6;
        const inCore = dr >= 2 && dr <= 4 && dc >= 2 && dc <= 4;
        setMod(r, c, inOuter && (onBorder || inCore), true);
      }
    }
  };

  placeFinder(0, 0);
  placeFinder(0, size - 7);
  placeFinder(size - 7, 0);

  for (let i = 8; i < size - 8; i += 1) {
    setMod(6, i, i % 2 === 0, true);
    setMod(i, 6, i % 2 === 0, true);
  }
  setMod(size - 8, 8, true, true);

  if (spec.align.length >= 2) {
    const pos = spec.align[1];
    for (let dr = -2; dr <= 2; dr += 1) {
      for (let dc = -2; dc <= 2; dc += 1) {
        const dark = Math.abs(dr) === 2 || Math.abs(dc) === 2 || (dr === 0 && dc === 0);
        setMod(pos + dr, pos + dc, dark, true);
      }
    }
  }

  // Reserve format info
  for (let i = 0; i < 9; i += 1) {
    if (i !== 6) {
      reserved[8][i] = true;
      reserved[i][8] = true;
    }
  }
  for (let i = 0; i < 8; i += 1) {
    reserved[8][size - 1 - i] = true;
    reserved[size - 1 - i][8] = true;
  }

  // Place data bits (Mask 0: (r + c) % 2 === 0)
  let bitIdx = 0;
  const totalBits = allCw.length * 8;
  let up = true;
  for (let col = size - 1; col >= 1; col -= 2) {
    if (col === 6) col -= 1;
    for (let step = 0; step < size; step += 1) {
      const r = up ? size - 1 - step : step;
      for (const c of [col, col - 1]) {
        if (!reserved[r][c]) {
          let dark = false;
          if (bitIdx < totalBits) {
            const byte = allCw[bitIdx >> 3];
            dark = ((byte >>> (7 - (bitIdx & 7))) & 1) === 1;
            bitIdx += 1;
          }
          if ((r + c) % 2 === 0) dark = !dark;
          mat[r][c] = dark;
        }
      }
    }
    up = !up;
  }

  // Format info for ECC-L (01) + Mask 0 (000) -> 111011111000100
  const fmtBits = '111011111000100';
  for (let i = 0; i < 6; i += 1) {
    const b = fmtBits[i] === '1';
    mat[8][i] = b;
    mat[size - 1 - i][8] = b;
  }
  mat[8][7] = fmtBits[6] === '1';
  mat[size - 7][8] = fmtBits[6] === '1';
  mat[8][8] = fmtBits[7] === '1';
  mat[7][8] = fmtBits[8] === '1';
  for (let i = 0; i < 6; i += 1) {
    const b = fmtBits[9 + i] === '1';
    mat[5 - i][8] = b;
    mat[8][size - 6 + i] = b;
  }
  mat[8][size - 8] = fmtBits[7] === '1';
  mat[8][size - 7] = fmtBits[8] === '1';

  return mat.map((row) => row.map((v) => Boolean(v)));
}

export function renderQrSvg(text: string, pxSize = 180): string {
  const mat = buildQrMatrix(text);
  const n = mat.length;
  const quiet = 2;
  const total = n + quiet * 2;
  let paths = '';
  for (let r = 0; r < n; r += 1) {
    for (let c = 0; c < n; c += 1) {
      if (mat[r][c]) {
        paths += `M${c + quiet},${r + quiet}h1v1h-1z`;
      }
    }
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${pxSize}" height="${pxSize}" viewBox="0 0 ${total} ${total}" shape-rendering="crispEdges"><rect width="${total}" height="${total}" fill="#ffffff"/><path d="${paths}" fill="#0b1020"/></svg>`;
}

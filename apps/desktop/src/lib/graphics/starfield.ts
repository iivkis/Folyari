/** Deterministic decorative background; not a world-space simulation. */
export const SPACE_BACKGROUND = '#030615';
export interface Star { x: number; y: number; phase: number; bright: boolean; }
export function stars(count: number, seed = 0x464f4c59): Star[] {
  let state = seed >>> 0;
  const next = () => { state = (Math.imul(state, 1664525) + 1013904223) >>> 0; return state / 4294967296; };
  return Array.from({ length: count }, (_, i) => ({ x: next(), y: next(), phase: next(), bright: i % 9 === 0 }));
}

/** Backing store bounded to 4096 per side and 8 Mi pixels. */
export function rasterSize(width: number, height: number, dpr: number): [number, number] {
  if (![width, height, dpr].every(Number.isFinite) || width <= 0 || height <= 0 || dpr <= 0) return [0, 0];
  const scale = Math.min(dpr, 4096 / width, 4096 / height, Math.sqrt(8388608 / width / height));
  return [Math.max(1, Math.floor(width * scale)), Math.max(1, Math.floor(height * scale))];
}

export function paint(ctx: Pick<CanvasRenderingContext2D, 'fillStyle' | 'fillRect' | 'imageSmoothingEnabled'>, width: number, height: number, field: Star[], seconds: number): void {
  ctx.fillStyle = SPACE_BACKGROUND;
  ctx.fillRect(0, 0, width, height);
  ctx.imageSmoothingEnabled = false;
  for (const star of field) {
    const x = Math.floor(star.x * width);
    const y = Math.floor(star.y * height);
    const intensity = Math.round(65 + (star.bright ? 105 : 28) * (0.65 + 0.35 * Math.cos(seconds * 0.65 + star.phase * Math.PI * 2)));
    ctx.fillStyle = 'rgb(' + intensity + ',' + (intensity + 12) + ',' + (intensity + 26) + ')';
    const size = star.bright ? 2 : 1;
    ctx.fillRect(x, y, size, size);
  }
}

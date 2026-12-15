import test from 'node:test';
import assert from 'node:assert/strict';
import { stars, rasterSize, paint } from '../src/lib/graphics/starfield.ts';

test('seeded points remain normalized and deterministic', () => {
  const a = stars(900);
  assert.deepEqual(a, stars(900));
  assert.notDeepEqual(a, stars(900, 2));
  assert.equal(a.length, 900);
  assert.ok(a.every(p => p.x >= 0 && p.x < 1 && p.y >= 0 && p.y < 1));
  assert.equal(a.filter(p => p.bright).length, 100);
});

test('DPI scaling and backing-store limits', () => {
  for (const dpr of [1, 1.25, 1.5, 2]) {
    assert.deepEqual(rasterSize(1280,720,dpr), [1280*dpr,720*dpr]);
  }
  const [w,h] = rasterSize(10000,10000,3);
  assert.ok(w*h <= 8388608 && w <= 4096 && h <= 4096);
  assert.deepEqual(rasterSize(0,720,1), [0,0]);
  assert.deepEqual(rasterSize(1280,720,NaN), [0,0]);
});

test('fixed-time point raster uses integer 1/2-pixel primitives', () => {
  /** @type {[string, number, number, number, number][]} */
  const calls = [];
  const ctx = { fillStyle: '', imageSmoothingEnabled: true, fillRect(/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ w, /** @type {number} */ h) { calls.push([this.fillStyle, x, y, w, h]); } };
  const field = stars(10);
  paint(ctx, 64,64,field,0);
  assert.equal(calls.length, 11);
  assert.equal(ctx.imageSmoothingEnabled, false);
  assert.deepEqual(calls[0], ['#030615',0,0,64,64]);
  assert.ok(calls.slice(1).every(([,x,y,w,h]) => Number.isInteger(x) && Number.isInteger(y) && w === h && (w === 1 || w === 2)));
  const snapshot = structuredClone(calls);
  calls.length = 0;
  paint(ctx,64,64,field,0);
  assert.deepEqual(calls,snapshot);
  calls.length = 0;
  paint(ctx,64,64,field,4);
  assert.notDeepEqual(calls,snapshot);
});

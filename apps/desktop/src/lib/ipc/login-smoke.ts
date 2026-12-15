import { tick } from 'svelte';
import { confirmSmoke } from './foundation';
import { sessionActive } from './session';
import { stars, paint } from '$lib/graphics/starfield';

function assert(condition: unknown, message: string): asserts condition {
  if (!condition) throw new Error(message);
}
async function until(check: () => boolean) {
  for (let i = 0; i < 100; i++) {
    await tick();
    if (check()) return;
    await new Promise(resolve => setTimeout(resolve, 30));
  }
  throw new Error('Login smoke condition not reached');
}
function element<T extends HTMLElement>(id: string): T {
  const result = document.getElementById(id);
  assert(result, 'Missing control ' + id);
  return result as T;
}
function enter(id: string, value: string) {
  const input = element<HTMLInputElement>(id);
  input.value = value;
  input.dispatchEvent(new Event('input', { bubbles: true }));
}

export async function smokeLogin(version: string, showFixture: () => void): Promise<void> {
  await until(() => !element<HTMLButtonElement>('login-submit').disabled);
  assert(!await sessionActive(), 'Initial session must be empty');
  const operator = element<HTMLInputElement>('operator');
  const key = element<HTMLInputElement>('access-key');
  assert(key.type === 'password', 'Key must be masked');
  assert(operator.labels?.[0]?.textContent === 'Operator ID', 'Operator label');
  assert(key.labels?.[0]?.textContent === 'Access Key', 'Key label');
  operator.focus();
  assert(document.activeElement === operator, 'Operator focus');
  key.focus();
  assert(document.activeElement === key, 'Key focus');
  enter('operator', 'operator');
  enter('access-key', 'wrong');
  element<HTMLButtonElement>('login-submit').click();
  await until(() => document.getElementById('login-message')?.textContent?.includes('Access Denied') === true && !element<HTMLButtonElement>('login-submit').disabled);
  assert(key.value === '' && !await sessionActive(), 'Rejected login must clear key and session');
  enter('access-key', 'demo');
  element<HTMLFormElement>('login-form').requestSubmit();
  await until(() => !!document.getElementById('atlas-stub') && !element<HTMLButtonElement>('end-session').disabled);
  assert(await sessionActive(), 'Successful native session');
  element<HTMLButtonElement>('end-session').click();
  await until(() => !!document.getElementById('login-form') && !element<HTMLButtonElement>('login-submit').disabled);
  assert(!await sessionActive(), 'Session ended in Rust');
  assert(element<HTMLInputElement>('operator').value === '' && element<HTMLInputElement>('access-key').value === '', 'Fresh login fields');

  showFixture();
  await tick();
  const fixture = document.querySelector('[data-kit-fixture]');
  assert(fixture, 'Component fixture');
  const snapshot = Array.from(fixture.querySelectorAll('button,input,[role=status]')).map(el =>
    el instanceof HTMLButtonElement ? 'button:' + el.textContent?.trim() + ':' + el.disabled :
    el instanceof HTMLInputElement ? 'input:' + el.type + ':' + el.getAttribute('aria-invalid') + ':' + el.disabled :
    'status:' + el.textContent?.trim()
  ).join('|');
  assert(snapshot === 'button:Primary:false|button:Secondary:false|button:Disabled:true|input:text:false:false|input:text:true:false|input:password:false:true|status:Neutral|status:Success|status:Error', 'UI Kit semantic snapshot mismatch');
  const canvas = document.createElement('canvas');
  canvas.width = 64; canvas.height = 64;
  const ctx = canvas.getContext('2d', { alpha: false });
  assert(ctx, 'Canvas 2D available');
  const field = stars(10);
  paint(ctx, 64, 64, field, 0);
  const a = ctx.getImageData(0, 0, 64, 64).data;
  paint(ctx, 64, 64, field, 0);
  const b = ctx.getImageData(0, 0, 64, 64).data;
  assert(a.every((v, i) => v === b[i]), 'Fixed-time pixel snapshot reproducibility');
  let occupied = 0;
  for (let i = 0; i < a.length; i += 4) if (a[i] !== 8 || a[i+1] !== 13 || a[i+2] !== 21) occupied++;
  assert(occupied >= 10 && occupied <= 16, 'Fine pixel raster footprint');
  assert(ctx.imageSmoothingEnabled === false, 'Pixel smoothing disabled');
  let rejected = false;
  try { await confirmSmoke('invalid'); } catch { rejected = true; }
  assert(rejected, 'Invalid native receipt must be rejected');
  await confirmSmoke(version);
}

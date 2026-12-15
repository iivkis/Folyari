import test from 'node:test';
import assert from 'node:assert/strict';
import { bodyPixels, spriteSpec, lightSector, visualPhase, MAX_SPRITE } from '../src/lib/graphics/body-art.ts';

test('sprites are bounded, deterministic and use native pixel detail at ordinary zoom',()=>{
  const spec=spriteSpec(24,'fol');
  assert.equal(spec.size,87);
  assert.equal(spriteSpec(100000,'hano').size,MAX_SPRITE);
  assert.equal(spriteSpec(NaN,'yari').size,3);
  const a=bodyPixels('fol',spec,0,0);
  assert.deepEqual(a,bodyPixels('fol',spec,0,0));
  assert.equal(a.length,spec.size*spec.size*4);
  assert.equal(a[3],0,'transparent corner');
  const c=(Math.floor(spec.size/2)*spec.size+Math.floor(spec.size/2))*4;
  assert.equal(a[c+3],255,'opaque sphere core');
  assert.ok(a[c+2]>a[c],'Fol has a cool blue-white core');
});
test('each body has a distinct texture and bounded time animation',()=>{
  const fol=spriteSpec(32,'fol'),yari=spriteSpec(32,'yari'),hano=spriteSpec(32,'hano');
  const a=bodyPixels('fol',fol,0,0),b=bodyPixels('yari',yari,0,0),p=bodyPixels('hano',hano,0,0);
  const i=(Math.floor(yari.size/2)*yari.size+Math.floor(yari.size/2))*4;
  assert.ok(b[i]>b[i+2],'Yari is warm red-orange');
  assert.notDeepEqual(a,bodyPixels('fol',fol,28,0));
  assert.notDeepEqual(b,bodyPixels('yari',yari,28,0));
  assert.notDeepEqual(p,bodyPixels('hano',hano,28,0));
  assert.notDeepEqual(p,bodyPixels('hano',hano,0,16),'planet responds to projected light direction');
  assert.equal(visualPhase(0),0);
  assert.equal(visualPhase(.24),0);
  assert.equal(visualPhase(.25),1);
  assert.equal(lightSector(1,0),0);
  assert.equal(lightSector(-1,0),16);
  assert.equal(lightSector(0,1),8);
});
test('large sprite and invalid-input boundaries',()=>{
  const spec=spriteSpec(900,'hano');
  assert.equal(bodyPixels('hano',spec,0,0).byteLength,MAX_SPRITE**2*4);
  assert.throws(()=>bodyPixels('fol',{size:MAX_SPRITE+1,radius:30,extent:2},0,0));
});

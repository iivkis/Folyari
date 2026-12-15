import test from 'node:test';
import assert from 'node:assert/strict';
import { clip,line,pick } from '../src/lib/graphics/atlas.ts';
test('frontmost visible silhouette wins',()=>{
  const back={id:0,screen:[20,20],screenRadius:8,depth:-3};
  const front={id:1,screen:[23,20],screenRadius:5,depth:3};
  assert.equal(pick([back,front],23,20),1);
  assert.equal(pick([back,front],13,20),0);
  assert.equal(pick([back,front],50,20),undefined);
});
test('clipping bounds pixel work and excludes outside paths',()=>{
  const c=clip([-1000,3],[1000,3],16,16);
  assert.ok(c&&Math.abs(c[0][0])<1e-9&&Math.abs(c[1][0]-15)<1e-9);
  assert.equal(clip([-100,20],[100,20],16,16),undefined);
  const calls=[];line({fillRect(...args){calls.push(args);}},[-1000,3],[1000,3],16,16);
  assert.equal(calls.length,16);
  assert.ok(calls.every(([x,y,w,h])=>x>=0&&x<16&&y===3&&w===1&&h===1));
});

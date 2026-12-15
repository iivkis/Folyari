import test from 'node:test';
import assert from 'node:assert/strict';
import { Samples,summarize } from '../src/lib/graphics/metrics.ts';
test('rolling metrics reject invalid input and preserve genuine zero',()=>{
  const s=new Samples(3);
  assert.equal(s.stats(),null);
  for(const n of [1,2,3,4,NaN,-1,Infinity])s.add(n);
  assert.deepEqual(s.stats(),{count:3,mean:3,p95:4});
  s.clear();s.add(0);assert.deepEqual(s.stats(),{count:1,mean:0,p95:0});
  assert.equal(summarize(Array.from({length:20},(_,i)=>i+1))?.p95,19);
});

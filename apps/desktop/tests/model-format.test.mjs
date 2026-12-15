import test from 'node:test';
import assert from 'node:assert/strict';
import { modelFixtureGlb } from '../src/lib/graphics/model-fixture.ts';
test('GLB fixture is deterministic, embedded and version 2',()=>{
  const data=modelFixtureGlb(),v=new DataView(data);
  assert.deepEqual(new Uint8Array(data),new Uint8Array(modelFixtureGlb()));
  assert.equal(v.getUint32(0,true),0x46546c67);assert.equal(v.getUint32(4,true),2);assert.equal(v.getUint32(8,true),data.byteLength);
  const length=v.getUint32(12,true),offset=20+length;
  assert.equal(v.getUint32(16,true),0x4e4f534a);
  const json=JSON.parse(new TextDecoder().decode(new Uint8Array(data,20,length)));
  assert.equal(json.asset.version,'2.0');assert.equal(json.buffers[0].uri,undefined);
  assert.equal(v.getUint32(offset+4,true),0x004e4942);assert.equal(v.getUint32(offset,true),36);
});

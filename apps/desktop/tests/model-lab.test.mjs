import test from 'node:test';
import assert from 'node:assert/strict';
import { IndustrialLab,detailForPixels,panelPixels,cameraPosition } from '../src/lib/graphics/model-lab.ts';
test('projected-size LOD thresholds have hysteresis and tolerate invalid values',()=>{
  assert.equal(detailForPixels(79,0),0);assert.equal(detailForPixels(80,0),1);
  assert.equal(detailForPixels(70,1),1);assert.equal(detailForPixels(63,1),0);
  assert.equal(detailForPixels(220,1),2);assert.equal(detailForPixels(190,2),2);
  assert.equal(detailForPixels(179,2),1);assert.equal(detailForPixels(30,2),0);
  assert.equal(detailForPixels(NaN,2),0);
});
test('original pixel material is deterministic and bounded',()=>{
  const a=panelPixels();assert.equal(a.length,128*128*4);
  assert.deepEqual(a,panelPixels());assert.notEqual(a[0],a[(128+1)*4]); // seam versus inner panel edge
  assert.throws(()=>panelPixels(1024));assert.throws(()=>panelPixels(15));
  assert.ok(a.every((v,i)=>i%4!==3||v===255));
});
test('industrial levels retain a shared platform and reduce mesh budget',()=>{
  const lab=new IndustrialLab();
  try{
    assert.ok(lab.counts[0]<lab.counts[1]&&lab.counts[1]<lab.counts[2]);
    assert.ok(lab.counts[2]<5000);
    lab.configure(800,600,.125,35,50);assert.equal(lab.detail,0);
    lab.configure(800,600,1,35,50);assert.equal(lab.detail,2);
    assert.equal(lab.levels.filter(g=>g.visible).length,1);
    const [x,y,z]=cameraPosition(35,50);assert.ok(x>0&&y>0&&z>0);
    assert.ok(Math.abs(Math.hypot(x,y,z)-10)<1e-10);
  }finally{lab.dispose();}
});

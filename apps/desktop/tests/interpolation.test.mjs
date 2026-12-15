import test from 'node:test';
import assert from 'node:assert/strict';
import { SnapshotBuffer,interpolate,viewKey,PRESENTATION_DELAY_MS } from '../src/lib/graphics/interpolation.ts';
/** @param {number} t @param {number} speed @param {boolean} [paused] @returns {import('../src/lib/ipc/atlas').Frame} */
function frame(t,speed,paused=false){
  return {width:800,height:600,seconds:t*speed/1000,speed,paused,rustUpdateMs:0,rustProjectionMs:0,orbits:[],grid:[],
    bodies:[{id:2,name:'Hano',kind:'Planet',position:[t*speed/100,0,0],screen:[t*speed/100,20],depth:0,radius:1,screenRadius:10,orbit:7,period:75}]};
}
test('interpolates subpixel movement independent of FPS and speed',()=>{
  for(const fps of [30,60,120,144])for(const speed of [.125,1,16])for(const dpr of [1,1.25,1.5,2]){
    const buffer=new SnapshotBuffer();
    let next=0,previous=-Infinity;
    for(let now=0;now<1000;now+=1000/fps){
      while(next<=now){buffer.push(frame(next,speed),next,'view');next+=33;}
      const displayed=buffer.at(now);
      assert.ok(displayed);
      const x=displayed.bodies[0].screen[0]*dpr;
      assert.ok(x>=previous-1e-10);
      if(now>=PRESENTATION_DELAY_MS+33){
        assert.ok(Math.abs(x-(now-PRESENTATION_DELAY_MS)*speed*dpr/100)<1e-9);
        assert.ok(x>previous);
      }
      previous=x;
    }
  }
});
test('irregular delivery, hold endpoints and reset discontinuities',()=>{
  const b=new SnapshotBuffer();
  b.push(frame(0,1),0,'A');b.push(frame(30,1),30,'A');b.push(frame(76,1),76,'A');
  assert.equal(b.at(130)?.bodies[0].screen[0],.5);
  assert.equal(b.at(200)?.seconds,.076);
  b.push(frame(100,1,true),100,'A');assert.equal(b.at(101)?.seconds,.1);
  b.push(frame(120,1),120,'B');assert.equal(b.at(121)?.seconds,.12);
  b.push(frame(110,1),110,'B');assert.equal(b.at(500)?.seconds,.12);
  b.push(frame(500,1),500,'B');assert.equal(b.at(501)?.seconds,.5);
  b.clear();assert.equal(b.at(510),null);
});
test('interpolation matches IDs, sorts depth and keeps snapshots immutable',()=>{
  const a=frame(0,1),b=frame(100,1);
  a.bodies.push({...a.bodies[0],id:1,depth:2});
  b.bodies.unshift({...b.bodies[0],id:1,depth:-2});
  const mid=interpolate(a,b,.75);
  assert.deepEqual(mid.bodies.map(x=>x.id),[1,2]);
  assert.equal(mid.bodies[1].screen[0],.75);
  assert.equal(a.bodies[0].screen[0],0);
  const v={width:800,height:600,x:0,y:0,zoom:1,azimuth:35,elevation:50};
  assert.notEqual(viewKey(v),viewKey({...v,zoom:2}));
});

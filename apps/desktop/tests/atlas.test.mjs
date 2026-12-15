import test from 'node:test';
import assert from 'node:assert/strict';
import { atlasLabels,pick } from '../src/lib/graphics/atlas.ts';
test('frontmost visible silhouette wins',()=>{
  /** @type {Pick<import('../src/lib/ipc/atlas').Body,'id'|'screen'|'screenRadius'>} */
  const back={id:0,screen:[20,20],screenRadius:8};
  /** @type {Pick<import('../src/lib/ipc/atlas').Body,'id'|'screen'|'screenRadius'>} */
  const front={id:1,screen:[23,20],screenRadius:5};
  assert.equal(pick([back,front],23,20),1);
  assert.equal(pick([back,front],13,20),0);
  assert.equal(pick([back,front],50,20),undefined);
});
test('labels follow presentation positions and stay inside viewport',()=>{
  /** @type {import('../src/lib/ipc/atlas').Frame} */
  const frame={width:800,height:600,seconds:0,paused:false,speed:1,rustUpdateMs:0,rustProjectionMs:0,grid:[],orbits:[],bodies:[{id:2,name:'Hano',kind:'Planet',screen:[100,100],screenRadius:10,position:[0,0,0],depth:0,radius:1,orbit:7,period:75}]};
  const a=atlasLabels(frame)[0];
  frame.bodies[0].screen=[100.25,100.5];
  const b=atlasLabels(frame)[0];
  assert.equal(b.left-a.left,.25);assert.equal(b.top-a.top,.5);
  frame.bodies[0].screen=[799,599];
  const c=atlasLabels(frame)[0];
  assert.ok(c.left+c.width<=800&&c.top+16<=600);
});

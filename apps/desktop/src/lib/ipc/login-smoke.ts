import { tick } from 'svelte';
import { confirmSmoke } from './foundation';
import { sessionActive } from './session';
import { readAtlas, controlAtlas } from './atlas';
import { stars, SPACE_BACKGROUND } from '../graphics/starfield';
import { renderExperiments } from '../graphics/benchmark';
import { GpuRenderer,mountGpu } from '../graphics/gpu';
import { modelFixtureGlb } from '../graphics/model-fixture';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { Mesh } from 'three';
import { bodyPixels,spriteSpec } from '../graphics/body-art';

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
  const theme=getComputedStyle(document.documentElement);
  assert(theme.getPropertyValue('--accent').trim()==='#ffc34d','Warm UI accent');
  assert(theme.getPropertyValue('--surface-panel').trim()==='#0f1930','Deep night-blue UI panel');
  assert(getComputedStyle(element<HTMLButtonElement>('login-submit')).backgroundColor==='rgb(255, 195, 77)','Primary button uses theme');
  assert(theme.getPropertyValue('--accent-light').trim()==='#ffda63','Solar selection accent');
  assert(theme.getPropertyValue('--border-focus').trim()==='#ffe875','Solar keyboard focus');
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
  await until(() => !!document.getElementById('atlas-view') && !element<HTMLButtonElement>('end-session').disabled);
  assert(await sessionActive(), 'Successful native session');
  await until(() => !!document.getElementById('body-2'));
  assert(element<HTMLCanvasElement>('atlas-canvas').width > 0, 'Atlas raster');
  const inspector=element<HTMLElement>('atlas-inspector');
  assert(inspector.scrollWidth<=inspector.clientWidth+1,'Inspector horizontal overflow');
  assert(document.querySelector('#body-properties table th[scope=row]'),'Semantic object table');
  element<HTMLButtonElement>('body-2').click();
  await until(() => document.getElementById('selected-body')?.textContent === 'Hano-Folyari');
  const view={width:800,height:600,x:0,y:0,zoom:1,azimuth:35,elevation:50};
  const liveIntervals:number[]=[];
  await new Promise<void>(resolve=>{let previous:number|null=null;function sample(now:number){if(previous!==null)liveIntervals.push(now-previous);previous=now;if(liveIntervals.length>=60)resolve();else requestAnimationFrame(sample);}requestAnimationFrame(sample);});
  await controlAtlas('pause');
  const aFrame=await readAtlas(view);
  const bFrame=await readAtlas({...view,azimuth:65,zoom:2});
  assert(aFrame.paused && aFrame.seconds===bFrame.seconds,'Paused native snapshots');
  assert(aFrame.bodies.length===3 && aFrame.orbits.length===3,'Three native bodies');
  assert(aFrame.bodies.every(a=>bFrame.bodies.some(b=>a.id===b.id&&a.position.every((v,i)=>v===b.position[i]))),'Camera does not change model');
  assert(aFrame.bodies.some(a=>bFrame.bodies.some(b=>a.id===b.id&&a.screen[0]!==b.screen[0])),'Camera changes projection');
  let invalid=false;try{await readAtlas({...view,width:0});}catch{invalid=true;}
  assert(invalid,'Invalid viewport rejected');
  window.dispatchEvent(new KeyboardEvent('keydown',{key:'F3',bubbles:true}));
  await until(()=>!!document.getElementById('engine-diagnostics'));
  assert(document.getElementById('engine-diagnostics')?.textContent?.includes('WebGL submit'),'Diagnostic metrics visible');
  window.dispatchEvent(new KeyboardEvent('keydown',{key:'F3',bubbles:true}));
  await until(()=>!document.getElementById('engine-diagnostics'));
  // Pixel-level contract for the new procedural sphere textures.
  const sprite=spriteSpec(24,'fol');
  const cool=bodyPixels('fol',sprite,0,0);
  const warm=bodyPixels('yari',sprite,0,0);
  assert(cool.some((v,i)=>v!==warm[i]),'Different star appearances');
  const planet=spriteSpec(24,'hano');
  const day=bodyPixels('hano',planet,0,0);
  const night=bodyPixels('hano',planet,0,16);
  assert(day.some((v,i)=>v!==night[i]),'Directional planet lighting');
  // A real raster must distinguish fractional placement while preserving an opaque core.
  const motionCanvas=document.createElement('canvas');motionCanvas.width=128;motionCanvas.height=128;
  const motionRenderer=new GpuRenderer(motionCanvas);
  function centroid(x:number,dpr:number){
    motionRenderer.clear();motionRenderer.sprite('fol',x*dpr,24*dpr,8*dpr,0,0);
    const pixels=motionRenderer.readPixels();
    let mass=0,weighted=0;
    for(let i=0;i<pixels.length;i+=4){const weight=Math.max(0,pixels[i]-3);mass+=weight;weighted+=weight*(i/4%128+.5);}
    return weighted/mass;
  }
  for(const dpr of [1,1.25,1.5,2]){
    const a=centroid(24,dpr),b=centroid(24+.25/dpr,dpr),c=centroid(24+.5/dpr,dpr);
    assert(b>a&&c>b,'Subpixel sprite centroid moves at DPR '+dpr);
  }
  motionRenderer.dispose();
  const rasterCanvas=document.createElement('canvas');rasterCanvas.width=320;rasterCanvas.height=240;
  const rasterRenderer=new GpuRenderer(rasterCanvas);
  const fixed=stars(10);
  rasterRenderer.atlas(aFrame,fixed,0,2,true,true,false);
  const uncached=rasterRenderer.readPixels();
  rasterRenderer.atlas(aFrame,fixed,0,2,true,true,true);
  const cached=rasterRenderer.readPixels();
  assert(uncached.every((v,i)=>v===cached[i]),'Cached geometry is pixel-equivalent');
  rasterRenderer.dispose();
  await until(()=>element<HTMLCanvasElement>('atlas-canvas').dataset.renderer==='webgl2');
  // The actual user-visible Model Lab shares the renderer, not the world simulation.
  element<HTMLButtonElement>('model-lab-toggle').click();
  await until(()=>!!document.getElementById('model-lab-status')&&element<HTMLCanvasElement>('atlas-canvas').dataset.renderer==='webgl2');
  element<HTMLButtonElement>('model-lab-toggle').click();
  await until(()=>!!document.getElementById('body-2')&&element<HTMLCanvasElement>('atlas-canvas').dataset.renderer==='webgl2');
  const labCanvas=document.createElement('canvas');labCanvas.width=320;labCanvas.height=240;
  const lab=new GpuRenderer(labCanvas);
  try{
    const low=lab.industrial(.125,35,50),small=lab.readPixels();
    const high=lab.industrial(2,35,50),large=lab.readPixels();
    assert(low.detail==='LOW'&&high.detail==='HIGH'&&high.triangles>low.triangles,'Industrial LOD triangle reduction');
    assert(small.some((v,i)=>v!==large[i]),'Industrial model zoom changes visible raster');
    lab.industrial(2,80,30);const turned=lab.readPixels();
    assert(large.some((v,i)=>v!==turned[i]),'Inclined model camera changes visible raster');
    assert(lab.drawCalls>0&&lab.triangles===high.triangles,'Model rendered with Three.js');
  }finally{lab.dispose();}
  const report=await renderExperiments(liveIntervals);
  assert(report.rows.length===12,'Complete performance matrix');
  element<HTMLButtonElement>('grid-toggle').click();
  await until(()=>element<HTMLButtonElement>('grid-toggle').getAttribute('aria-pressed')==='true');
  element<HTMLButtonElement>('end-session').click();
  await until(() => !!document.getElementById('login-form') && !element<HTMLButtonElement>('login-submit').disabled);
  assert(!await sessionActive(), 'Session ended in Rust');
  let unauthorized=false;try{await readAtlas(view);}catch{unauthorized=true;}
  assert(unauthorized,'Atlas requires an active demo session');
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
  assert([...fixture.querySelectorAll('button,input')].every(el=>getComputedStyle(el).borderRadius==='0px'),'Square UI controls');
  const warning=[...fixture.querySelectorAll('[role=status]')].find(el=>el.textContent?.trim()==='Warning');
  assert(warning&&getComputedStyle(warning).color==='rgb(255, 195, 77)','Warm gold warning status');
  const panel=fixture.closest('section');
  assert(panel&&getComputedStyle(panel).borderRadius==='0px'&&getComputedStyle(panel).boxShadow==='none','Flat panel');
  assert(snapshot === 'button:Primary:false|button:Secondary:false|button:Disabled:true|input:text:false:false|input:text:true:false|input:password:false:true|status:Neutral|status:Success|status:Warning|status:Error', 'UI Kit semantic snapshot mismatch');
  const canvas = document.createElement('canvas');
  canvas.width = 64; canvas.height = 64;
  const renderer=new GpuRenderer(canvas);
  const field = stars(10);
  renderer.background(field,0);
  const a=renderer.readPixels();
  renderer.background(field,0);
  const b=renderer.readPixels();
  assert(a.every((v, i) => v === b[i]), 'Fixed-time pixel snapshot reproducibility');
  let occupied = 0;
  const [red,green,blue]=[1,3,5].map(i=>parseInt(SPACE_BACKGROUND.slice(i,i+2),16));
  for (let i = 0; i < a.length; i += 4) if (a[i] !== red || a[i+1] !== green || a[i+2] !== blue) occupied++;
  assert(occupied >= 10 && occupied <= 16, 'Fine pixel raster footprint');
  assert(renderer.gl.getContextAttributes()?.antialias===false,'Fine point raster without MSAA');
  const model=await new GLTFLoader().parseAsync(modelFixtureGlb(),'');
  let meshCount=0;
  model.scene.traverse(object=>{if(object instanceof Mesh)meshCount++;});
  assert(meshCount===1,'GLB mesh import');
  renderer.renderModelProbe(model.scene);
  const modelPixel=renderer.readPixels(32,32,1,1);
  assert(modelPixel[0]>100&&modelPixel[0]>modelPixel[2],'GLB mesh rendered through Three.js');
  model.scene.traverse(object=>{if(object instanceof Mesh){object.geometry.dispose();for(const material of Array.isArray(object.material)?object.material:[object.material])material.dispose();}});
  renderer.dispose();
  // Restore resources through the same lifecycle used by the live scene.
  const lifecycleCanvas=document.createElement('canvas');
  lifecycleCanvas.width=64;lifecycleCanvas.height=64;
  let lifecycleError:string|null=null;
  const lifecycle=mountGpu(lifecycleCanvas,message=>{lifecycleError=message;});
  try{
    assert(lifecycle.renderer,'WebGL lifecycle initialization');
    const extension=lifecycle.renderer.gl.getExtension('WEBGL_lose_context');
    if(extension){
      let lost=false,restored=false;
      lifecycleCanvas.addEventListener('webglcontextlost',()=>{lost=true;},{once:true});
      lifecycleCanvas.addEventListener('webglcontextrestored',()=>{restored=true;},{once:true});
      extension.loseContext();
      await until(()=>lost&&lifecycle.renderer===null&&lifecycleError!==null);
      extension.restoreContext();
      await until(()=>restored&&lifecycle.renderer!==null&&lifecycleError===null);
      lifecycle.renderer!.background(field,0);
      assert(lifecycle.renderer!.readPixels().every((v,i)=>v===a[i]),'WebGL context restore recreates deterministic resources');
    }
  }finally{lifecycle.dispose();}
  let rejected = false;
  try { await confirmSmoke('invalid'); } catch { rejected = true; }
  assert(rejected, 'Invalid native receipt must be rejected');
  await confirmSmoke(version,JSON.stringify(report));
}

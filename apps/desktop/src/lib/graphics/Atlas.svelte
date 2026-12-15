<script lang="ts">
  import { onMount } from 'svelte';
  import { readAtlas,controlAtlas,type Frame,type Control } from '$lib/ipc/atlas';
  import { stars,rasterSize } from './starfield';
  import { paintAtlas,pick } from './atlas';
  import Button from '$lib/ui/Button.svelte';
  import Status from '$lib/ui/Status.svelte';
  import Diagnostics from '$lib/ui/Diagnostics.svelte';
  import { Samples } from './metrics';
  let { leave,busy }:{leave:()=>void|Promise<void>;busy:boolean}=$props();
  let canvas:HTMLCanvasElement;
  let frame=$state.raw<Frame|null>(null);
  let displayed:Frame|null=null;
  let diagnostics=$state(false);
  const intervals=new Samples(),preparation=new Samples(),renders=new Samples(),roundTrips=new Samples(),updates=new Samples(),projections=new Samples();
  let stats=$state({interval:intervals.stats(),prepare:preparation.stats(),render:renders.stats(),ipc:roundTrips.stats(),update:updates.stats(),projection:projections.stats(),width:0,height:0,bufferWidth:0,bufferHeight:0,dpr:1});
  function publishMetrics(){
    stats={interval:intervals.stats(),prepare:preparation.stats(),render:renders.stats(),ipc:roundTrips.stats(),update:updates.stats(),projection:projections.stats(),width:canvas.clientWidth,height:canvas.clientHeight,bufferWidth:canvas.width,bufferHeight:canvas.height,dpr:devicePixelRatio};
  }
  let selected=$state(0),grid=$state(false),orbits=$state(true);
  let zoom=$state(1),azimuth=$state(35),elevation=$state(50);
  let x=0,y=0;
  let error=$state(false),controlling=$state(false);
  let body=$derived(frame?.bodies.find(b=>b.id===selected));
  function clamp(v:number,min:number,max:number){return Math.max(min,Math.min(max,v));}
  function zoomBy(factor:number){zoom=clamp(zoom*factor,.125,64);}
  function pan(dx:number,dy:number){
    const a=azimuth*Math.PI/180;
    x=clamp(x+(dx*Math.cos(a)-dy*Math.sin(a))*.8/zoom,-1000,1000);
    y=clamp(y+(dx*Math.sin(a)+dy*Math.cos(a))*.8/zoom,-1000,1000);
  }
  function rotate(delta:number){azimuth=(azimuth+delta+360)%360;}
  async function control(action:Control){
    if(controlling)return;controlling=true;
    try{await controlAtlas(action);}catch{error=true;}finally{controlling=false;}
  }
  function keyboard(event:KeyboardEvent){
    if(event.key==='F3'&&!event.repeat){event.preventDefault();diagnostics=!diagnostics;return;}
    if(event.defaultPrevented||event.ctrlKey||event.metaKey||event.altKey||event.target instanceof HTMLInputElement||event.target instanceof HTMLButtonElement)return;
    const key=event.key.toLowerCase();
    if(['w','arrowup'].includes(key))pan(0,1);
    else if(['s','arrowdown'].includes(key))pan(0,-1);
    else if(['a','arrowleft'].includes(key))pan(-1,0);
    else if(['d','arrowright'].includes(key))pan(1,0);
    else if(key==='+'||key==='=')zoomBy(1.25);
    else if(key==='-')zoomBy(.8);
    else if(key==='q')rotate(-10);
    else if(key==='e')rotate(10);
    else if(key===' '&&!event.repeat)void control('pause');
    else if(key==='['&&!event.repeat)void control('slower');
    else if(key===']'&&!event.repeat)void control('faster');
    else if(key==='g'&&!event.repeat)grid=!grid;
    else if(key==='o'&&!event.repeat)orbits=!orbits;
    else return;
    event.preventDefault();
  }
  function select(event:PointerEvent){
    if(!displayed||event.button!==0)return;const rect=canvas.getBoundingClientRect();
    if(!rect.width||!rect.height)return;
    const id=pick(displayed.bodies,(event.clientX-rect.left)*displayed.width/rect.width,(event.clientY-rect.top)*displayed.height/rect.height);
    if(id!==undefined)selected=id;
    if(document.activeElement instanceof HTMLElement)document.activeElement.blur();
  }
  onMount(()=>{
    const ctx=canvas.getContext('2d',{alpha:false});
    if(!ctx){error=true;return;}
    const field=stars(900),motion=matchMedia('(prefers-reduced-motion: reduce)');
    let alive=true,raf=0,timer:ReturnType<typeof setTimeout>|undefined;
    const start=performance.now();
    let lastFrame:number|null=null,lastPublish=0;
    async function sample(){
      if(!alive)return;
      if(!document.hidden&&canvas.clientWidth>=2&&canvas.clientHeight>=2){
        try{
          const begin=performance.now();
          const next=await readAtlas({width:Math.min(8192,canvas.clientWidth),height:Math.min(8192,canvas.clientHeight),x,y,zoom,azimuth,elevation});
          if(alive){roundTrips.add(performance.now()-begin);updates.add(next.rustUpdateMs);projections.add(next.rustProjectionMs);frame=next;error=false;}
        }catch{if(alive)error=true;}
      }
      if(alive)timer=setTimeout(sample,33);
    }
    function draw(now:number){
      if(!alive)return;
      if(!document.hidden&&frame&&ctx){
        if(lastFrame!==null)intervals.add(now-lastFrame);
        lastFrame=now;
        const begin=performance.now();
        const [w,h]=rasterSize(canvas.clientWidth,canvas.clientHeight,devicePixelRatio);
        if(w&&h){
          if(canvas.width!==w)canvas.width=w;if(canvas.height!==h)canvas.height=h;
          const drawStart=performance.now();
          preparation.add(drawStart-begin);
          paintAtlas(ctx,w,h,frame,field,motion.matches?0:(now-start)/1000,selected,grid,orbits);
          renders.add(performance.now()-drawStart);
          displayed=frame;
          if(diagnostics&&now-lastPublish>=250){publishMetrics();lastPublish=now;}
        }
      }
      else {lastFrame=null;}
      if(!document.hidden)raf=requestAnimationFrame(draw);
    }
    function wheel(event:WheelEvent){event.preventDefault();zoomBy(event.deltaY<0?1.12:1/1.12);}
    canvas.addEventListener('wheel',wheel,{passive:false});
    function visibility(){cancelAnimationFrame(raf);lastFrame=null;intervals.clear();if(!document.hidden)raf=requestAnimationFrame(draw);}
    document.addEventListener('visibilitychange',visibility);
    void sample();if(!document.hidden)raf=requestAnimationFrame(draw);
    return()=>{alive=false;cancelAnimationFrame(raf);if(timer!==undefined)clearTimeout(timer);canvas.removeEventListener('wheel',wheel);document.removeEventListener('visibilitychange',visibility);};
  });
</script>
<svelte:window onkeydown={keyboard}/>
<section class="atlas" id="atlas-view" aria-labelledby="atlas-heading">
  <div class="top">
    <div><p class="eyebrow">02 / SYSTEM CARTOGRAPHY</p><h1 id="atlas-heading">Stellar Atlas</h1></div>
    <Status tone={error?'error':'success'}>{error?'Native link unavailable':'Access Granted'}</Status>
    <Button id="end-session" variant="secondary" onclick={leave} disabled={busy}>End session</Button>
  </div>
  <div class="workspace">
    <div class="map">
      <canvas id="atlas-canvas" bind:this={canvas} onpointerdown={select} aria-label="Projected stellar system"></canvas>
      <div class="map-tag">ORTHOGRAPHIC / XYZ · {azimuth}° / {elevation}°</div>
      {#if !frame}<div class="loading" role="status">{error?'Atlas unavailable':'Acquiring spatial data…'}</div>{/if}
      {#if diagnostics}<Diagnostics scene="Stellar Atlas" {...stats} objects={frame?.bodies.length??null} {zoom} close={()=>diagnostics=false}/>{/if}
      <div class="tools">
        <Button variant="secondary" onclick={()=>zoomBy(.8)} aria-label="Zoom out">−</Button>
        <Button variant="secondary" onclick={()=>zoomBy(1.25)} aria-label="Zoom in">+</Button>
        <Button variant="secondary" onclick={()=>rotate(-15)} aria-label="Rotate left">↶</Button>
        <Button variant="secondary" onclick={()=>rotate(15)} aria-label="Rotate right">↷</Button>
        <Button variant="secondary" onclick={()=>{x=0;y=0;zoom=1;azimuth=35;elevation=50;}}>Reset view</Button>
      </div>
    </div>
    <aside aria-label="Atlas object and simulation controls">
      <p class="eyebrow">SYSTEM OBJECTS</p>
      <div class="objects">
        {#each (frame?.bodies??[]).slice().sort((a,b)=>a.id-b.id) as item (item.id)}
          <Button id={'body-'+item.id} variant={item.id===selected?'primary':'secondary'} aria-pressed={item.id===selected} onclick={()=>selected=item.id} onfocus={()=>selected=item.id}>{item.name}</Button>
        {/each}
      </div>
      {#if body}
        <h2 id="selected-body">{body.name}</h2><p class="muted">{body.kind} / illustrative model</p>
        <dl><div><dt>X</dt><dd>{body.position[0].toFixed(3)}</dd></div><div><dt>Y</dt><dd>{body.position[1].toFixed(3)}</dd></div><div><dt>Z</dt><dd>{body.position[2].toFixed(3)}</dd></div><div><dt>Radius</dt><dd>{body.radius.toFixed(2)}</dd></div><div><dt>Orbit</dt><dd>{body.orbit.toFixed(2)}</dd></div><div><dt>Period</dt><dd>{body.period.toFixed(0)} s</dd></div></dl>
      {/if}
      <p class="eyebrow">VIEW</p>
      <div class="pair"><Button id="grid-toggle" variant="secondary" aria-pressed={grid} onclick={()=>grid=!grid}>Grid {grid?'on':'off'}</Button><Button id="orbit-toggle" variant="secondary" aria-pressed={orbits} onclick={()=>orbits=!orbits}>Orbits {orbits?'on':'off'}</Button></div>
      <label for="inclination" class="muted">Elevation {elevation}°</label>
      <input id="inclination" type="range" min="15" max="80" step="1" bind:value={elevation}/>
      <p class="eyebrow">LOCAL SIMULATION</p>
      <Status>{frame?.paused?'Paused':'Running'} · {frame?.speed??1}×</Status>
      <div id="sim-seconds" class="telemetry">{frame?.seconds.toFixed(2)??'—'} s</div>
      <div class="pair"><Button variant="secondary" onclick={()=>control('slower')} disabled={controlling}>Slower</Button><Button variant="secondary" onclick={()=>control('faster')} disabled={controlling}>Faster</Button></div>
      <Button id="pause-toggle" variant="secondary" onclick={()=>control('pause')} disabled={controlling||!frame}>{frame?.paused?'Resume':'Pause'}</Button>
      <p class="muted">WASD / arrows · +/- / wheel · Q/E · G/O · Space · [ ] · F3 · Esc</p>
      <p class="muted">LOCAL MODEL · NOT CANON</p>
    </aside>
  </div>
</section>
<style>
  .atlas{width:100%;height:100%;min-height:0;display:grid;grid-template-rows:auto minmax(0,1fr);gap:var(--space-3);}
  .top{display:flex;align-items:center;gap:var(--space-4);justify-content:space-between;flex-wrap:wrap;}
  h1{font-size:clamp(22px,3vw,30px);margin:0;font-weight:600;letter-spacing:-.03em;}
  h2{font-size:19px;margin:var(--space-3) 0 0;}
  .eyebrow{font-family:var(--font-data);font-size:10px;letter-spacing:.13em;color:var(--accent);margin:0 0 var(--space-2);}
  .workspace{min-height:0;display:grid;grid-template-columns:minmax(0,1fr) 280px;gap:var(--space-3);}
  .map{min-width:0;min-height:300px;position:relative;overflow:hidden;border:1px solid var(--border-subtle);border-radius:var(--radius-panel);background:var(--surface-canvas);}
  canvas{position:absolute;inset:0;width:100%;height:100%;display:block;image-rendering:pixelated;}
  .map-tag,.tools,.loading{position:absolute;z-index:1;}
  .map-tag{top:12px;left:12px;font:10px var(--font-data);color:var(--text-secondary);pointer-events:none;}
  .loading{top:50%;left:50%;transform:translate(-50%,-50%);color:var(--text-secondary);}
  .tools{bottom:12px;left:12px;display:flex;flex-wrap:wrap;gap:6px;}
  aside{min-height:0;overflow:auto;display:flex;flex-direction:column;gap:var(--space-2);background:var(--surface-panel);border:1px solid var(--border-subtle);border-radius:var(--radius-panel);padding:var(--space-4);}
  .objects{display:grid;gap:6px;}
  .pair{display:grid;grid-template-columns:1fr 1fr;gap:6px;}
  dl{margin:0 0 var(--space-3);font-size:12px;}dl div{display:flex;justify-content:space-between;padding:5px 0;border-bottom:1px solid var(--border-subtle);}
  dt,.muted{color:var(--text-secondary);}dd{font-family:var(--font-data);margin:0;}
  .muted{font-size:11px;line-height:1.5;margin:0;}
  .telemetry{font:13px var(--font-data);}
  input{width:100%;accent-color:var(--accent);}
  @media(max-width:850px){.workspace{grid-template-columns:minmax(0,1fr) 220px;}.top{gap:8px;}}
  @media(max-width:680px){.workspace{grid-template-columns:1fr;grid-template-rows:340px auto;}aside{overflow:visible;}.atlas{height:auto;}.map{min-height:340px;}}
</style>

<script lang="ts">
  import { onMount } from 'svelte';
  import { readAtlas,controlAtlas,type Frame,type Control,type View } from '../ipc/atlas';
  import { stars,rasterSize } from './starfield';
  import { atlasLabels,pick,type AtlasLabel } from './atlas';
  import { mountGpu } from './gpu';
  import Button from '../ui/Button.svelte';
  import Status from '../ui/Status.svelte';
  import Diagnostics from '../ui/Diagnostics.svelte';
  import DataTable from '../ui/DataTable.svelte';
  import { Samples } from './metrics';
  import { SnapshotBuffer,viewKey,PRESENTATION_DELAY_MS } from './interpolation';
  let { leave,busy }:{leave:()=>void|Promise<void>;busy:boolean}=$props();
  let canvas:HTMLCanvasElement;
  let frame=$state.raw<Frame|null>(null);
  let displayed:Frame|null=null;
  let labels=$state.raw<AtlasLabel[]>([]),labelViewport=$state({width:1,height:1}),graphicsError=$state<string|null>(null),adapter=$state('N/A'),drawCalls=$state(0),triangles=$state(0),textureCount=$state(0);
  const snapshots=new SnapshotBuffer();
  let diagnostics=$state(false);
  const intervals=new Samples(),preparation=new Samples(),renders=new Samples(),roundTrips=new Samples(),updates=new Samples(),projections=new Samples(),snapshotIntervals=new Samples(),snapshotAges=new Samples(),longFrames=new Samples();
  let stats=$state({interval:intervals.stats(),prepare:preparation.stats(),render:renders.stats(),ipc:roundTrips.stats(),update:updates.stats(),projection:projections.stats(),snapshotInterval:snapshotIntervals.stats(),snapshotAge:snapshotAges.stats(),longFrame:longFrames.stats(),presentationDelay:PRESENTATION_DELAY_MS,width:0,height:0,bufferWidth:0,bufferHeight:0,dpr:1});
  function publishMetrics(){
    stats={interval:intervals.stats(),prepare:preparation.stats(),render:renders.stats(),ipc:roundTrips.stats(),update:updates.stats(),projection:projections.stats(),snapshotInterval:snapshotIntervals.stats(),snapshotAge:snapshotAges.stats(),longFrame:longFrames.stats(),presentationDelay:PRESENTATION_DELAY_MS,width:canvas.clientWidth,height:canvas.clientHeight,bufferWidth:canvas.width,bufferHeight:canvas.height,dpr:devicePixelRatio};
  }
  let selected=$state(0),grid=$state(false),orbits=$state(true);
  let zoom=$state(1),azimuth=$state(35),elevation=$state(50);
  let modelLab=$state(false),labZoom=$state(1),labAzimuth=$state(35),labElevation=$state(50),labDetail=$state('—'),labTriangles=$state(0);
  let x=0,y=0;
  let error=$state(false),controlling=$state(false);
  let body=$derived(frame?.bodies.find(b=>b.id===selected));
  function clamp(v:number,min:number,max:number){return Math.max(min,Math.min(max,v));}
  function zoomBy(factor:number){if(modelLab)labZoom=clamp(labZoom*factor,.125,4);else zoom=clamp(zoom*factor,.125,64);}
  function pan(dx:number,dy:number){
    const a=azimuth*Math.PI/180;
    x=clamp(x+(dx*Math.cos(a)-dy*Math.sin(a))*.8/zoom,-1000,1000);
    y=clamp(y+(dx*Math.sin(a)+dy*Math.cos(a))*.8/zoom,-1000,1000);
  }
  function rotate(delta:number){if(modelLab)labAzimuth=(labAzimuth+delta+360)%360;else azimuth=(azimuth+delta+360)%360;}
  function resetView(){if(modelLab){labZoom=1;labAzimuth=35;labElevation=50;}else{x=0;y=0;zoom=1;azimuth=35;elevation=50;}}
  function toggleLab(){modelLab=!modelLab;displayed=null;labels=[];canvas.dataset.renderer='pending';}
  async function control(action:Control){
    if(controlling)return;controlling=true;
    try{await controlAtlas(action);}catch{error=true;}finally{controlling=false;}
  }
  function keyboard(event:KeyboardEvent){
    if(event.key==='F3'&&!event.repeat){event.preventDefault();diagnostics=!diagnostics;return;}
    if(event.defaultPrevented||event.ctrlKey||event.metaKey||event.altKey||event.target instanceof HTMLInputElement||event.target instanceof HTMLButtonElement)return;
    const key=event.key.toLowerCase();
    if(modelLab&&!['+','=','-','q','e'].includes(key))return;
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
    if(modelLab||!displayed||event.button!==0)return;const rect=canvas.getBoundingClientRect();
    if(!rect.width||!rect.height)return;
    const id=pick(displayed.bodies,(event.clientX-rect.left)*displayed.width/rect.width,(event.clientY-rect.top)*displayed.height/rect.height);
    if(id!==undefined)selected=id;
    if(document.activeElement instanceof HTMLElement)document.activeElement.blur();
  }
  onMount(()=>{
    const surface=mountGpu(canvas,message=>{graphicsError=message;if(message){displayed=null;labels=[];canvas.dataset.renderer='unavailable';adapter='N/A';}});
    const field=stars(900),motion=matchMedia('(prefers-reduced-motion: reduce)');
    let alive=true,raf=0,timer:ReturnType<typeof setTimeout>|undefined;
    const start=performance.now();
    let lastFrame:number|null=null,lastPublish=0,lastReceived:number|null=null,visibilityEpoch=0;
    function currentView():View{return {width:Math.min(8192,canvas.clientWidth),height:Math.min(8192,canvas.clientHeight),x,y,zoom,azimuth,elevation};}
    async function sample(){
      if(!alive)return;
      if(!document.hidden&&canvas.clientWidth>=2&&canvas.clientHeight>=2){
        try{
          const begin=performance.now();
          const view=currentView(),key=viewKey(view),epoch=visibilityEpoch;
          const next=await readAtlas(view);
          if(alive&&!document.hidden&&epoch===visibilityEpoch){
            const received=performance.now();
            roundTrips.add(received-begin);updates.add(next.rustUpdateMs);projections.add(next.rustProjectionMs);
            if(lastReceived!==null)snapshotIntervals.add(received-lastReceived);
            lastReceived=received;
            snapshots.push(next,received,key);frame=next;error=false;
          }
        }catch{if(alive)error=true;}
      }
      if(alive)timer=setTimeout(sample,33);
    }
    function draw(now:number){
      if(!alive)return;
      const begin=performance.now();
      const presentation=snapshots.at(now);
      const renderer=surface.renderer;
      if(!document.hidden&&(presentation||modelLab)&&renderer){
        if(lastFrame!==null){const dt=now-lastFrame;intervals.add(dt);longFrames.add(dt>25?1:0);}
        lastFrame=now;
        const [w,h]=rasterSize(canvas.clientWidth,canvas.clientHeight,devicePixelRatio);
        if(w&&h){
          if(canvas.width!==w)canvas.width=w;if(canvas.height!==h)canvas.height=h;
          const drawStart=performance.now();
          preparation.add(drawStart-begin);
          const received=snapshots.latestReceived;
          if(received!==null)snapshotAges.add(Math.max(0,now-received));
          if(modelLab){const result=renderer.industrial(labZoom,labAzimuth,labElevation);labDetail=result.detail;labTriangles=result.triangles;displayed=null;}
          else if(presentation){renderer.atlas(presentation,field,motion.matches?0:(now-start)/1000,selected,grid,orbits);labels=atlasLabels(presentation);labelViewport={width:presentation.width,height:presentation.height};displayed=presentation;}
          renders.add(performance.now()-drawStart);
          canvas.dataset.renderer='webgl2';adapter=renderer.adapter;
          // Actual completed presentation state, consumed by diagnostics and screenshot evidence.
          Object.assign(canvas.dataset,{scene:modelLab?'Model Lab':'Stellar Atlas',
            lod:modelLab?labDetail:'',triangles:String(renderer.triangles),drawCalls:String(renderer.drawCalls),
            textureCount:String(renderer.textureCount),adapter:renderer.adapter,
            zoom:String(modelLab?labZoom:zoom),azimuth:String(modelLab?labAzimuth:azimuth),
            elevation:String(modelLab?labElevation:elevation)});
          if(diagnostics&&now-lastPublish>=250){publishMetrics();drawCalls=renderer.drawCalls;triangles=renderer.triangles;textureCount=renderer.textureCount;lastPublish=now;}
        }
      }
      else {lastFrame=null;}
      if(!document.hidden)raf=requestAnimationFrame(draw);
    }
    function wheel(event:WheelEvent){event.preventDefault();zoomBy(event.deltaY<0?1.12:1/1.12);}
    canvas.addEventListener('wheel',wheel,{passive:false});
    function visibility(){cancelAnimationFrame(raf);visibilityEpoch++;snapshots.clear();displayed=null;labels=[];lastReceived=null;lastFrame=null;intervals.clear();snapshotIntervals.clear();snapshotAges.clear();longFrames.clear();if(!document.hidden)raf=requestAnimationFrame(draw);}
    document.addEventListener('visibilitychange',visibility);
    void sample();if(!document.hidden)raf=requestAnimationFrame(draw);
    return()=>{alive=false;cancelAnimationFrame(raf);if(timer!==undefined)clearTimeout(timer);canvas.removeEventListener('wheel',wheel);document.removeEventListener('visibilitychange',visibility);surface.dispose();};
  });
</script>
<svelte:window onkeydown={keyboard}/>
<section class="atlas" id="atlas-view" aria-labelledby="atlas-heading">
  <div class="top">
    <h1 id="atlas-heading">Stellar Atlas</h1>
    <div class="link"><Status tone={error?'error':'success'}>{error?'Native link unavailable':'Access Granted'}</Status></div>
    <Button id="end-session" variant="secondary" onclick={leave} disabled={busy}>End session</Button>
  </div>
  <div class="workspace">
    <section class="viewport" aria-label="Spatial viewport">
      <div class="viewport-bar">
        <span class="section-label">{modelLab?'MODEL LAB':'SYSTEM VIEW'}</span>
        <span class="map-tag">XYZ · {modelLab?labAzimuth:azimuth}° / {modelLab?labElevation:elevation}°</span>
        <span class="zoom-readout">{(modelLab?labZoom:zoom).toFixed(2)}×</span>
      </div>
      <div class="map">
        <canvas id="atlas-canvas" bind:this={canvas} onpointerdown={select} aria-label={modelLab?"Industrial model preview":"Projected stellar system"}></canvas>
        {#if graphicsError}<div class="loading" role="status">{graphicsError}</div>
        {:else if modelLab}<span class="lab-note" id="model-lab-status">3D PIXEL ART / {labDetail} LOD</span>
        {:else if !frame}<div class="loading" role="status">{error?'Atlas unavailable':'Acquiring spatial data…'}</div>
        {:else}
          {#each labels as label (label.id)}
            <span class="map-label" style:left={label.left/labelViewport.width*100+'%'} style:top={label.top/labelViewport.height*100+'%'} style:width={label.width+'px'}>{label.name}</span>
          {/each}
        {/if}
        {#if diagnostics}<Diagnostics scene={modelLab?"Model Lab":"Stellar Atlas"} {adapter} {drawCalls} {triangles} {textureCount} {...stats} objects={modelLab?null:frame?.bodies.length??null} zoom={modelLab?labZoom:zoom} close={()=>diagnostics=false}/>{/if}
      </div>
      <div class="tools">
        <Button variant="secondary" onclick={()=>zoomBy(.8)} aria-label="Zoom out">−</Button>
        <Button variant="secondary" onclick={()=>zoomBy(1.25)} aria-label="Zoom in">+</Button>
        <Button variant="secondary" onclick={()=>rotate(-15)} aria-label="Rotate left">↶</Button>
        <Button variant="secondary" onclick={()=>rotate(15)} aria-label="Rotate right">↷</Button>
        <Button variant="secondary" onclick={resetView}>Reset view</Button>
        <Button id="model-lab-toggle" variant="secondary" aria-pressed={modelLab} onclick={toggleLab}>{modelLab?"Atlas":"Model Lab"}</Button>
        <span class="toolbar-spacer"></span>
        <Button variant="secondary" aria-pressed={diagnostics} onclick={()=>diagnostics=!diagnostics}>F3</Button>
      </div>
    </section>
    <aside id="atlas-inspector" aria-label="Atlas object and simulation controls">
      {#if modelLab}
      <section class="block" aria-labelledby="lab-heading">
        <h2 class="section-label" id="lab-heading">INDUSTRIAL MODULE / STUDY 01</h2>
        <DataTable label="Model experiment" rows={[{key:"Geometry",value:"Procedural mesh"},{key:"Material",value:"Pixel steel / emission"},{key:"Texture",value:"128 × 128"},{key:"Camera",value:"Orthographic"},{key:"LOD",value:labDetail},{key:"Triangles",value:labTriangles.toString()}]}/>
        <div class="range-row"><label for="lab-inclination">Elevation</label><span>{labElevation}°</span><input id="lab-inclination" type="range" min="15" max="80" step="1" bind:value={labElevation}/></div>
        <p class="model-note">VISUAL STUDY · NOT CANON · ZOOM TO CHANGE LOD</p>
      </section>
      {:else}
      <section class="block" aria-labelledby="objects-heading">
        <h2 class="section-label" id="objects-heading">SYSTEM OBJECTS</h2>
        <div class="objects">
          {#each (frame?.bodies??[]).slice().sort((a,b)=>a.id-b.id) as item (item.id)}
            <Button id={'body-'+item.id} variant="secondary" aria-pressed={item.id===selected} onclick={()=>selected=item.id} onfocus={()=>selected=item.id}><span class="object-symbol" class:planet={item.id===2} class:dwarf={item.id===1} aria-hidden="true"></span><span class="object-name">{item.name}</span><span class="object-type">{item.kind}</span></Button>
          {/each}
        </div>
      </section>
      {#if body}
        <section class="block" aria-labelledby="selected-body">
          <h2 class="section-label" id="selected-body">{body.name}</h2>
          <div class="table-wrap" id="body-properties">
            <DataTable label="Object properties" rows={[
              {key:'X',value:body.position[0].toFixed(3)},
              {key:'Y',value:body.position[1].toFixed(3)},
              {key:'Z',value:body.position[2].toFixed(3)},
              {key:'Radius',value:body.radius.toFixed(2)},
              {key:'Orbit',value:body.orbit.toFixed(2)},
              {key:'Period',value:body.period.toFixed(0)+' s'},
              {key:'Type',value:body.kind}
            ]}/>
          </div>
        </section>
      {/if}
      <section class="block" aria-labelledby="view-heading">
        <h2 class="section-label" id="view-heading">VIEW / LAYERS</h2>
        <div class="pair"><Button id="grid-toggle" variant="secondary" aria-pressed={grid} onclick={()=>grid=!grid}>Grid {grid?'on':'off'}</Button><Button id="orbit-toggle" variant="secondary" aria-pressed={orbits} onclick={()=>orbits=!orbits}>Orbits {orbits?'on':'off'}</Button></div>
        <div class="range-row"><label for="inclination">Elevation</label><span>{elevation}°</span><input id="inclination" type="range" min="15" max="80" step="1" bind:value={elevation}/></div>
      </section>
      <section class="block" aria-labelledby="simulation-heading">
        <h2 class="section-label" id="simulation-heading">LOCAL SIMULATION</h2>
        <div class="sim-state"><Status tone={frame?.paused?'warning':frame?'success':'neutral'}>{frame?.paused?'Paused':frame?'Running':'Waiting'} · {frame?.speed??1}×</Status><span id="sim-seconds">{frame?.seconds.toFixed(2)??'—'} s</span></div>
        <div class="pair"><Button variant="secondary" onclick={()=>control('slower')} disabled={controlling}>Slower</Button><Button variant="secondary" onclick={()=>control('faster')} disabled={controlling}>Faster</Button></div>
        <div class="pause"><Button id="pause-toggle" variant="secondary" onclick={()=>control('pause')} disabled={controlling||!frame}>{frame?.paused?'Resume':'Pause'}</Button></div>
      </section>
      <section class="block" aria-labelledby="keys-heading">
        <h2 class="section-label" id="keys-heading">CONTROLS</h2>
        <DataTable label="Keyboard shortcuts" rows={[{key:'Pan',value:'WASD / arrows'},{key:'Zoom',value:'+ / − / wheel'},{key:'Rotate',value:'Q / E'},{key:'Layers',value:'G / O'},{key:'Time',value:'Space / [ ]'},{key:'Diagnostics',value:'F3'},{key:'Return',value:'Esc'}]}/>
      </section>
      <p class="model-note">LOCAL MODEL · NOT CANON</p>
      {/if}
    </aside>
  </div>
</section>
<style>
  .atlas{width:100%;height:100%;min-width:0;min-height:0;display:grid;grid-template-rows:auto minmax(0,1fr);}
  .top{display:flex;align-items:center;min-width:0;background:var(--surface-panel);border-bottom:1px solid var(--border-strong);}
  h1{font-size:18px;margin:0;padding:8px 14px;font-weight:600;flex:1;min-width:0;}
  .link{padding:0 12px;}
  .workspace{min-width:0;min-height:0;display:grid;grid-template-columns:minmax(0,1fr) clamp(280px,23vw,360px);}
  .viewport{min-width:0;min-height:0;display:grid;grid-template-rows:auto minmax(0,1fr) auto;}
  .viewport-bar{display:flex;align-items:center;gap:12px;min-width:0;background:var(--surface-header);border-bottom:1px solid var(--border-subtle);}
  .section-label{font:600 12px var(--font-data);letter-spacing:.04em;color:var(--text-secondary);margin:0;padding:9px 10px;background:var(--surface-header);}
  .map-tag{font:12px var(--font-data);color:var(--text-secondary);flex:1;min-width:0;}
  .zoom-readout{font:12px var(--font-data);color:var(--accent-light);padding:0 10px;}
  .map{min-width:0;min-height:0;position:relative;overflow:hidden;background:var(--surface-canvas);}
  canvas{position:absolute;inset:0;width:100%;height:100%;display:block;image-rendering:pixelated;}
  .map-label{position:absolute;pointer-events:none;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;background:#030615;color:#edf3fa;font:13px/16px sans-serif;padding:0 4px;}
  .lab-note{position:absolute;top:10px;left:10px;padding:5px 8px;pointer-events:none;background:var(--surface-panel);color:var(--accent-light);border:1px solid var(--border-subtle);font:11px var(--font-data);}
  .loading{position:absolute;top:50%;left:50%;transform:translate(-50%,-50%);color:var(--text-secondary);}
  .tools{display:flex;flex-wrap:wrap;min-width:0;background:var(--surface-header);border-top:1px solid var(--border-strong);}
  .toolbar-spacer{flex:1;}
  aside{min-width:0;min-height:0;overflow-y:auto;overflow-x:hidden;background:var(--surface-panel);border-left:1px solid var(--border-strong);}
  .block{min-width:0;border-bottom:1px solid var(--border-strong);}
  .block>.section-label{border-bottom:1px solid var(--border-subtle);}
  .objects{display:grid;min-width:0;}
  .object-symbol{width:8px;height:8px;background:#d3e8ff;flex:none;}
  .object-symbol.dwarf{background:#f08a58;}
  .object-symbol.planet{background:#86bdcf;}
  .object-name{flex:1;min-width:0;text-align:left;}
  .object-type{color:var(--text-secondary);font:11px var(--font-data);text-transform:uppercase;}
  .pair{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));}
  .range-row{display:grid;grid-template-columns:1fr auto;align-items:center;gap:6px;padding:8px 10px;border-top:1px solid var(--border-subtle);font-size:13px;color:var(--text-secondary);}
  .range-row span{font-family:var(--font-data);}
  input[type=range]{grid-column:1/-1;width:100%;min-width:0;margin:0;appearance:none;background:var(--surface-input);height:16px;border:1px solid var(--border-subtle);border-radius:0;}
  input[type=range]::-webkit-slider-thumb{appearance:none;width:12px;height:16px;background:var(--accent-hover);border:1px solid var(--border-strong);border-radius:0;}
  .sim-state{display:flex;align-items:center;justify-content:space-between;gap:6px;padding:8px 10px;border-bottom:1px solid var(--border-subtle);font:12px var(--font-data);}
  .pause{display:grid;}
  #sim-seconds{color:var(--accent-light);font-variant-numeric:tabular-nums;}
  #selected-body{color:var(--accent-light);}
  .model-note{margin:0;padding:10px;color:var(--text-muted);font:11px var(--font-data);}
  @media(max-width:720px){.atlas{height:auto;}.workspace{grid-template-columns:minmax(0,1fr);grid-template-rows:380px auto;}aside{overflow:visible;border-left:0;border-top:1px solid var(--border-strong);}.link{padding:0 6px;}.section-label{letter-spacing:0;}}
</style>

<script lang="ts">
  import Button from './Button.svelte';
  import DataTable from './DataTable.svelte';
  import type { Stats } from '../graphics/metrics';
  let { scene,adapter,drawCalls,triangles,textureCount,interval,prepare,render,ipc,update,projection,snapshotInterval,snapshotAge,longFrame,presentationDelay,width,height,bufferWidth,bufferHeight,dpr,objects,zoom,close }:{
    scene:string;adapter:string;drawCalls:number;triangles:number;textureCount:number;interval:Stats|null;prepare:Stats|null;render:Stats|null;ipc:Stats|null;update:Stats|null;projection:Stats|null;snapshotInterval:Stats|null;snapshotAge:Stats|null;longFrame:Stats|null;presentationDelay:number;
    width:number;height:number;bufferWidth:number;bufferHeight:number;dpr:number;objects:number|null;zoom:number|null;close:()=>void;
  }=$props();
  function ms(s:Stats|null){return s===null?'N/A':s.mean.toFixed(2)+' / '+s.p95.toFixed(2)+' ms';}
</script>
<section class="diagnostics" aria-label="Engine diagnostics" id="engine-diagnostics">
  <header><strong>ENGINE DIAGNOSTICS / F3</strong><Button variant="secondary" aria-label="Close diagnostics" onclick={close}>×</Button></header>
  <DataTable label="Engine measurements" rows={[
    {key:'Scene',value:scene},
    {key:'FPS (RAF)',value:interval&&interval.mean>0?(1000/interval.mean).toFixed(1):'N/A'},
    {key:'Frame interval',value:ms(interval)},
    {key:'JS prepare',value:ms(prepare)},
    {key:'WebGL submit',value:ms(render)},
    {key:'IPC round trip',value:ms(ipc)},
    {key:'Snapshot rate',value:snapshotInterval&&snapshotInterval.mean>0?(1000/snapshotInterval.mean).toFixed(1)+' Hz':'N/A'},
    {key:'Snapshot interval',value:ms(snapshotInterval)},
    {key:'Latest snapshot age',value:ms(snapshotAge)},
    {key:'Presentation buffer',value:presentationDelay+' ms'},
    {key:'RAF intervals >25 ms',value:longFrame?(longFrame.mean*100).toFixed(1)+'%':'N/A'},
    {key:'Rust update',value:ms(update)},
    {key:'Rust projection',value:ms(projection)},
    {key:'Viewport (CSS)',value:width+' × '+height},
    {key:'Raster / DPR',value:bufferWidth+' × '+bufferHeight+' / '+dpr.toFixed(2)},
    {key:'Objects / zoom',value:(objects??'N/A')+' / '+(zoom===null?'N/A':zoom.toFixed(2)+'×')},
    {key:'Renderer',value:'Three.js / WebGL 2'},
    {key:'Draw calls',value:drawCalls.toString()},
    {key:'Triangles',value:triangles.toString()},
    {key:'Textures',value:textureCount.toString()},
    {key:'Reported adapter',value:adapter}
  ]}/>
  <p>Mean / p95 · up to 120 samples. Submit is not GPU/compositor time. Long intervals are not measured dropped frames. 60 FPS reference, not a cap.</p>
</section>
<style>
  .diagnostics { position:absolute; right:0; top:0; z-index:3; width:min(390px,100%); max-height:100%; overflow-y:auto; background:var(--surface-panel); border:1px solid var(--border-strong); }
  header { display:flex; justify-content:space-between; align-items:center; gap:8px; padding-left:10px; background:var(--surface-header); border-bottom:1px solid var(--border-strong); font-size:12px; color:var(--accent-ink); }
  p { color:var(--text-secondary); font-size:12px; line-height:1.45; margin:0; padding:10px; border-top:1px solid var(--border-subtle); }
</style>

<script lang="ts">
  import type { Stats } from '$lib/graphics/metrics';
  let { scene,interval,prepare,render,ipc,update,projection,width,height,bufferWidth,bufferHeight,dpr,objects,zoom,close }:{
    scene:string;interval:Stats|null;prepare:Stats|null;render:Stats|null;ipc:Stats|null;update:Stats|null;projection:Stats|null;
    width:number;height:number;bufferWidth:number;bufferHeight:number;dpr:number;objects:number|null;zoom:number|null;close:()=>void;
  }=$props();
  function ms(s:Stats|null){return s===null?'N/A':s.mean.toFixed(2)+' / '+s.p95.toFixed(2)+' ms';}
</script>
<section class="diagnostics" aria-label="Engine diagnostics" id="engine-diagnostics">
  <header><strong>Engine diagnostics</strong><button type="button" aria-label="Close diagnostics" onclick={close}>F3 · ×</button></header>
  <dl>
    <div><dt>Scene</dt><dd>{scene}</dd></div>
    <div><dt>FPS (RAF)</dt><dd>{interval&&interval.mean>0?(1000/interval.mean).toFixed(1):'N/A'}</dd></div>
    <div><dt>Frame interval</dt><dd>{ms(interval)}</dd></div>
    <div><dt>JS prepare</dt><dd>{ms(prepare)}</dd></div>
    <div><dt>Canvas submit</dt><dd>{ms(render)}</dd></div>
    <div><dt>IPC round trip</dt><dd>{ms(ipc)}</dd></div>
    <div><dt>Rust update</dt><dd>{ms(update)}</dd></div>
    <div><dt>Rust projection</dt><dd>{ms(projection)}</dd></div>
    <div><dt>Viewport (CSS)</dt><dd>{width} × {height}</dd></div>
    <div><dt>Raster / DPR</dt><dd>{bufferWidth} × {bufferHeight} / {dpr.toFixed(2)}</dd></div>
    <div><dt>Objects / zoom</dt><dd>{objects??'N/A'} / {zoom===null?'N/A':zoom.toFixed(2)+'×'}</dd></div>
    <div><dt>Renderer</dt><dd>Canvas 2D</dd></div>
  </dl>
  <p>Mean / p95 · up to 120 samples. Submit is not GPU/compositor time. 60 FPS reference, not a cap.</p>
</section>
<style>
  .diagnostics{position:absolute;right:12px;top:44px;z-index:3;width:min(320px,calc(100% - 24px));max-height:calc(100% - 116px);overflow:auto;background:var(--surface-panel);border:1px solid var(--border-subtle);border-radius:var(--radius-control);padding:12px;box-shadow:var(--shadow-panel);font-size:11px;}
  header,dl div{display:flex;justify-content:space-between;align-items:center;gap:8px;}
  header{font-size:12px;color:var(--accent);}button{border:0;background:transparent;color:var(--text-secondary);cursor:pointer;padding:4px;}
  dl{margin:8px 0;}dl div{padding:3px 0;}dt,p{color:var(--text-secondary);}dd{font:11px var(--font-data);margin:0;text-align:right;}p{font-size:10px;line-height:1.4;margin:0;}
</style>

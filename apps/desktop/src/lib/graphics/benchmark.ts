import { readAtlas } from '../ipc/atlas';
import { paintAtlas } from './atlas';
import { stars,rasterSize } from './starfield';
import { summarize } from './metrics';

export async function renderExperiments(){
  const canvas=document.createElement('canvas');
  const ctx=canvas.getContext('2d',{alpha:false});
  if(!ctx)throw new Error('Canvas unavailable');
  const rows=[];
  for(const [width,height] of [[1280,720],[1920,1080]]){
    const frame=await readAtlas({width,height,x:0,y:0,zoom:1,azimuth:35,elevation:50});
    for(const dpr of [1,2])for(const count of [180,1800,10000]){
      const [w,h]=rasterSize(width,height,dpr);
      canvas.width=w;canvas.height=h;
      const field=stars(count);
      const samples:number[]=[];
      for(let i=0;i<24;i++){
        const start=performance.now();
        paintAtlas(ctx,w,h,frame,field,0,0,false,true);
        const ms=performance.now()-start;
        if(i>=4)samples.push(ms);
      }
      // Readback separately, not part of Canvas submission timing.
      const begin=performance.now();
      const pixel=ctx.getImageData(Math.floor(w/2),Math.floor(h/2),1,1);
      const readbackMs=performance.now()-begin;
      if(pixel.data[3]!==255)throw new Error('Opaque raster expected');
      rows.push({width,height,dpr,bufferWidth:w,bufferHeight:h,stars:count,submit:summarize(samples),readbackMs});
      await new Promise(resolve=>setTimeout(resolve,0));
    }
  }
  return {userAgent:navigator.userAgent,devicePixelRatio,workload:'detached Canvas 2D, fixed paused snapshot, 4 warmup + 20 submit samples',rows};
}

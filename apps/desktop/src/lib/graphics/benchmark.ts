import { readAtlas,type Frame } from '../ipc/atlas';
import { paintAtlas } from './atlas';
import { stars,rasterSize } from './starfield';
import { summarize } from './metrics';

export async function renderExperiments(liveIntervals:number[]=[]){
  const canvases=[document.createElement('canvas'),document.createElement('canvas')];
  const contexts=canvases.map(canvas=>canvas.getContext('2d',{alpha:false}));
  if(contexts.some(ctx=>!ctx))throw new Error('Canvas unavailable');
  const rows=[];
  for(const [width,height] of [[1280,720],[1920,1080]]){
    const frame=await readAtlas({width,height,x:0,y:0,zoom:1,azimuth:35,elevation:50});
    for(const dpr of [1,2])for(const count of [180,1800,10000]){
      const [w,h]=rasterSize(width,height,dpr);
      canvases.forEach(canvas=>{canvas.width=w;canvas.height=h;});
      const field=stars(count),samples:number[][]=[[],[]];
      for(let i=0;i<24;i++){
        const moving:Frame={...frame,bodies:frame.bodies.map(b=>({...b,screen:[b.screen[0]+i*.12,b.screen[1]+i*.07]}))};
        // Alternate ordering to reduce systematic first/second-run bias.
        for(const mode of (i%2?[1,0]:[0,1])){
          const start=performance.now();
          paintAtlas(contexts[mode]!,w,h,moving,field,i/60,0,false,true,mode===1);
          const ms=performance.now()-start;
          if(i>=4)samples[mode].push(ms);
        }
      }
      const begin=performance.now();
      const pixel=contexts[1]!.getImageData(Math.floor(w/2),Math.floor(h/2),1,1);
      const readbackMs=performance.now()-begin;
      if(pixel.data[3]!==255)throw new Error('Opaque raster expected');
      rows.push({width,height,dpr,bufferWidth:w,bufferHeight:h,stars:count,uncachedSubmit:summarize(samples[0]),submit:summarize(samples[1]),readbackMs});
      await new Promise(resolve=>setTimeout(resolve,0));
    }
  }
  return {userAgent:navigator.userAgent,devicePixelRatio:navigator.devicePixelRatio,liveRaf:summarize(liveIntervals),
    workload:'detached Canvas 2D, synthetic fractional motion and changing texture phase, cached vs uncached geometry, 4 warmup + 20 submit samples per mode',rows};
}

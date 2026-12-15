import type { Body,Frame,Point } from '../ipc/atlas';
import { paint,type Star } from './starfield.ts';

/** In the orthographic view, ray/sphere intersection maps to a disc hit.
 * Choose the visible silhouette in reverse painter order. */
export function pick(bodies:readonly Pick<Body,'id'|'screen'|'screenRadius'>[],x:number,y:number):number|undefined{
  for(let i=bodies.length-1;i>=0;i--){
    const b=bodies[i];if(Math.hypot(x-b.screen[0],y-b.screen[1])<=b.screenRadius)return b.id;
  }
}
export function clip(a:Point,b:Point,w:number,h:number):[Point,Point]|undefined{
  if(![...a,...b,w,h].every(Number.isFinite)||w<1||h<1)return;
  let lo=0,hi=1;const dx=b[0]-a[0],dy=b[1]-a[1];
  for(const [p,q] of [[-dx,a[0]],[dx,w-1-a[0]],[-dy,a[1]],[dy,h-1-a[1]]]){
    if(p===0){if(q<0)return;}
    else{const t=q/p;if(p<0)lo=Math.max(lo,t);else hi=Math.min(hi,t);if(lo>hi)return;}
  }
  return [[a[0]+lo*dx,a[1]+lo*dy],[a[0]+hi*dx,a[1]+hi*dy]];
}
export function line(ctx:Pick<CanvasRenderingContext2D,'fillRect'>,a:Point,b:Point,w:number,h:number):void{
  const c=clip(a,b,w,h);if(!c)return;
  let [x,y]=c[0].map(Math.round);const [ex,ey]=c[1].map(Math.round);
  const dx=Math.abs(ex-x),dy=-Math.abs(ey-y),sx=x<ex?1:-1,sy=y<ey?1:-1;
  let error=dx+dy;
  for(;;){ctx.fillRect(x,y,1,1);if(x===ex&&y===ey)break;
    const e=2*error;if(e>=dy){error+=dy;x+=sx;}if(e<=dx){error+=dx;y+=sy;}}
}
function disk(ctx:CanvasRenderingContext2D,x:number,y:number,r:number,w:number,h:number){
  for(let row=Math.max(0,Math.ceil(y-r));row<=Math.min(h-1,Math.floor(y+r));row++){
    const half=Math.sqrt(Math.max(0,r*r-(row-y)**2));
    const left=Math.max(0,Math.ceil(x-half)),right=Math.min(w-1,Math.floor(x+half));
    if(right>=left)ctx.fillRect(left,row,right-left+1,1);
  }
}
export function paintAtlas(ctx:CanvasRenderingContext2D,w:number,h:number,frame:Frame,field:Star[],seconds:number,selected:number,grid:boolean,orbits:boolean){
  paint(ctx,w,h,field,seconds);
  const sx=w/frame.width,sy=h/frame.height,scale=Math.min(sx,sy);
  const point=([x,y]:Point):Point=>[x*sx,y*sy];
  if(grid){ctx.fillStyle='#25394a';for(const [a,b] of frame.grid)line(ctx,point(a),point(b),w,h);}
  if(orbits){ctx.fillStyle='#455568';for(const path of frame.orbits)for(let i=1;i<path.length;i++)line(ctx,point(path[i-1]),point(path[i]),w,h);}
  for(const b of frame.bodies){
    const [x,y]=point(b.screen),r=Math.max(.75,b.screenRadius*scale);
    if(x+r<0||x-r>w||y+r<0||y-r>h)continue;
    ctx.fillStyle=b.id===0?'#ead6a1':b.id===1?'#e7a192':'#86bdcf';disk(ctx,x,y,r,w,h);
    ctx.fillStyle=b.id===0?'#fff3d4':b.id===1?'#ffd9c9':'#b9e8ef';disk(ctx,x-r*.18,y-r*.18,r*.58,w,h);
  }
  const b=frame.bodies.find(b=>b.id===selected);
  if(b){
    const [x,y]=point(b.screen),r=b.screenRadius*scale+6*scale;
    ctx.fillStyle='#9cdee5';
    for(const [a,z] of [[[x-r,y-r],[x-r+6*scale,y-r]],[[x-r,y-r],[x-r,y-r+6*scale]],[[x+r,y+r],[x+r-6*scale,y+r]],[[x+r,y+r],[x+r,y+r-6*scale]]] as [Point,Point][])line(ctx,a,z,w,h);
  }
  // Non-pixelated text, clipped to viewport and checked for label collisions.
  ctx.font=Math.max(11,Math.round(12*scale))+'px sans-serif';ctx.textBaseline='top';
  const used:number[][]=[];
  for(const b of [...frame.bodies].reverse()){
    const [x,y]=point(b.screen);if(x<0||x>=w||y<0||y>=h)continue;
    const tw=ctx.measureText(b.name).width+8*scale,th=16*scale;
    const lx=Math.max(0,Math.min(w-tw,x+b.screenRadius*scale+8*scale)),ly=Math.max(0,Math.min(h-th,y-th/2));
    if(used.some(([a,c,d,e])=>lx<a+d&&lx+tw>a&&ly<c+e&&ly+th>c))continue;
    used.push([lx,ly,tw,th]);ctx.fillStyle='#080d15';ctx.fillRect(lx,ly,tw,th);
    ctx.fillStyle='#edf3fa';ctx.fillText(b.name,lx+4*scale,ly+2*scale);
  }
}

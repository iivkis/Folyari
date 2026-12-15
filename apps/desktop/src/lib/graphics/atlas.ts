import type { Body,Frame,Point } from '../ipc/atlas';
import { paint,SPACE_BACKGROUND,type Star } from './starfield.ts';
import { paintBody,lightSector,type Appearance } from './body-art.ts';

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
// Map selection belongs to the UI palette; the body art keeps its own colors.
const selectionColors = new WeakMap<CanvasRenderingContext2D,string>();
function selectionColor(ctx:CanvasRenderingContext2D):string {
  const cached=selectionColors.get(ctx);
  if(cached)return cached;
  const doc=ctx.canvas.ownerDocument;
  const color=doc.defaultView?.getComputedStyle(doc.documentElement).getPropertyValue('--accent-light').trim() || '#ffda63';
  selectionColors.set(ctx,color);
  return color;
}
interface GeometryCache {
  canvas:HTMLCanvasElement; key:string; grid:Frame['grid']; orbits:Frame['orbits']; dimensions:string;
}
const geometries=new WeakMap<CanvasRenderingContext2D,GeometryCache>();
function drawGeometry(ctx:CanvasRenderingContext2D,w:number,h:number,frame:Frame,grid:boolean,orbits:boolean){
  const point=([x,y]:Point):Point=>[x*w/frame.width,y*h/frame.height];
  if(grid){ctx.fillStyle='#293957';for(const [a,b] of frame.grid)line(ctx,point(a),point(b),w,h);}
  if(orbits){ctx.fillStyle='#526889';for(const path of frame.orbits)for(let i=1;i<path.length;i++)line(ctx,point(path[i-1]),point(path[i]),w,h);}
}
function paintGeometry(ctx:CanvasRenderingContext2D,w:number,h:number,frame:Frame,grid:boolean,orbits:boolean){
  if(!grid&&!orbits)return;
  const dimensions=[w,h,frame.width,frame.height,grid,orbits].join(':');
  let cached=geometries.get(ctx);
  if(!cached||cached.dimensions!==dimensions||cached.grid!==frame.grid||cached.orbits!==frame.orbits){
    const key=dimensions+JSON.stringify([grid?frame.grid:null,orbits?frame.orbits:null]);
    if(!cached||cached.key!==key){
      const canvas=cached?.canvas??ctx.canvas.ownerDocument.createElement('canvas');
      canvas.width=w;canvas.height=h;
      const raster=canvas.getContext('2d');
      if(!raster){drawGeometry(ctx,w,h,frame,grid,orbits);return;}
      drawGeometry(raster,w,h,frame,grid,orbits);
      cached={canvas,key,grid:frame.grid,orbits:frame.orbits,dimensions};
      geometries.set(ctx,cached);
    }else{cached.grid=frame.grid;cached.orbits=frame.orbits;}
  }
  ctx.drawImage(cached.canvas,0,0);
}
export function paintAtlas(ctx:CanvasRenderingContext2D,w:number,h:number,frame:Frame,field:Star[],seconds:number,selected:number,grid:boolean,orbits:boolean,cacheGeometry=true){
  paint(ctx,w,h,field,seconds);
  const sx=w/frame.width,sy=h/frame.height,scale=Math.min(sx,sy);
  const point=([x,y]:Point):Point=>[x*sx,y*sy];
  if(cacheGeometry)paintGeometry(ctx,w,h,frame,grid,orbits);else drawGeometry(ctx,w,h,frame,grid,orbits);
  const primary=frame.bodies.find(b=>b.id===0);
  for(const b of frame.bodies){
    const [x,y]=point(b.screen),r=Math.max(.75,b.screenRadius*scale);
    const appearance:Appearance=b.id===0?'fol':b.id===1?'yari':'hano';
    const extent=appearance==='fol'?1.8:appearance==='yari'?1.55:1.16;
    if(x+r*extent<0||x-r*extent>w||y+r*extent<0||y-r*extent>h)continue;
    const sector=primary?lightSector((primary.screen[0]-b.screen[0])*sx,(primary.screen[1]-b.screen[1])*sy):20;
    paintBody(ctx,appearance,x,y,r,seconds,sector);
  }
  const b=frame.bodies.find(b=>b.id===selected);
  if(b){
    const [x,y]=point(b.screen),r=b.screenRadius*scale+6*scale;
    ctx.fillStyle=selectionColor(ctx);
    const edge=6*scale;
    // Fractional axis-aligned corners follow the same presentation position as the sprite.
    ctx.fillRect(x-r,y-r,edge,1);ctx.fillRect(x-r,y-r,1,edge);
    ctx.fillRect(x+r-edge+1,y+r,edge,1);ctx.fillRect(x+r,y+r-edge+1,1,edge);
  }
  // Non-pixelated text, clipped to viewport and checked for label collisions.
  ctx.font=Math.max(11,Math.round(13*scale))+'px sans-serif';ctx.textBaseline='top';
  const used:number[][]=[];
  for(const b of [...frame.bodies].reverse()){
    const [x,y]=point(b.screen);if(x<0||x>=w||y<0||y>=h)continue;
    const tw=ctx.measureText(b.name).width+8*scale,th=16*scale;
    const lx=Math.max(0,Math.min(w-tw,x+b.screenRadius*scale*(b.id===0?1.8:b.id===1?1.55:1.16)+6*scale)),ly=Math.max(0,Math.min(h-th,y-th/2));
    if(used.some(([a,c,d,e])=>lx<a+d&&lx+tw>a&&ly<c+e&&ly+th>c))continue;
    used.push([lx,ly,tw,th]);ctx.fillStyle=SPACE_BACKGROUND;ctx.fillRect(lx,ly,tw,th);
    ctx.fillStyle='#edf3fa';ctx.fillText(b.name,lx+4*scale,ly+2*scale);
  }
}

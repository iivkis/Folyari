/** Procedural presentation-only sphere art. No orbital, climate or physical simulation here.
 * Texture geography, rotation, colors and halo strength are illustrative.
 * Work and memory are bounded: at most four endpoint sprites and one blend surface per body/context.
 */
export type Appearance = 'fol' | 'yari' | 'hano';
type RGB = readonly [number, number, number];
export interface SpriteSpec {
  size: number;
  radius: number;
  extent: number;
}
export const MAX_SPRITE = 512;
const PALETTES = {
  fol: { dark:[64,113,184], mid:[158,204,247], bright:[249,251,255], halo:[111,180,255] },
  yari:{ dark:[111,25,24], mid:[225,79,41], bright:[255,205,121], halo:[255,89,40] },
  hano:{ dark:[13,40,67], mid:[29,104,144], bright:[122,190,210], halo:[100,184,235] }
} as const;
const clamp = (v:number,lo=0,hi=1) => Math.max(lo,Math.min(hi,v));
const lerp = (a:number,b:number,t:number) => a+(b-a)*t;
function mix(a:RGB,b:RGB,t:number):RGB {
  t=clamp(t);
  return [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t)];
}
function hash(x:number,y:number,seed:number):number {
  let n=Math.imul(x,374761393)+Math.imul(y,668265263)+Math.imul(seed,69069);
  n=Math.imul(n^(n>>>13),1274126177);
  return ((n^(n>>>16))>>>0)/4294967295;
}
function noise(x:number,y:number,seed:number):number {
  const ix=Math.floor(x),iy=Math.floor(y);
  let u=x-ix,v=y-iy;u=u*u*(3-2*u);v=v*v*(3-2*v);
  return lerp(lerp(hash(ix,iy,seed),hash(ix+1,iy,seed),u),
    lerp(hash(ix,iy+1,seed),hash(ix+1,iy+1,seed),u),v);
}
function surface(u:number,v:number,seed:number):number {
  return .62*noise(u,v,seed)+.26*noise(u*2.7,v*2.7,seed+7)+.12*noise(u*7.1,v*7.1,seed+19);
}
export function spriteSpec(radius:number,appearance:Appearance):SpriteSpec {
  const r=Number.isFinite(radius)?Math.max(.75,radius):.75;
  // Actual high-DPI raster size at normal zoom. Bounded nearest-neighbor LOD at extreme zoom.
  const extent=appearance==='fol'?1.8:appearance==='yari'?1.55:1.16;
  const size=Math.max(3,Math.min(MAX_SPRITE,Math.ceil(r*extent*2)));
  return {size,radius:size/(2*extent),extent};
}
export function lightSector(dx:number,dy:number):number {
  if(!Number.isFinite(dx)||!Number.isFinite(dy)||Math.hypot(dx,dy)<1e-6)return 20;
  return (Math.atan2(dy,dx)*32/(2*Math.PI)+32)%32;
}
/** Integer texture endpoints avoid regenerating a detailed texture at every RAF.
 * A zero presentation time (reduced motion / fixed fixture) is stable.
 */
export function visualPhase(seconds:number):number {
  return Number.isFinite(seconds)?Math.max(0,Math.floor(seconds*4)):0;
}
export function bodyPixels(appearance:Appearance,spec:SpriteSpec,phase:number,sector:number):Uint8ClampedArray {
  const {size,radius,extent}=spec;
  if(!Number.isInteger(size)||size<3||size>MAX_SPRITE||!Number.isFinite(radius)||radius<=0)throw new Error('Invalid body sprite');
  const bytes=new Uint8ClampedArray(size*size*4);
  const palette=PALETTES[appearance],seed=appearance==='fol'?37:appearance==='yari'?93:173;
  const angle=sector*2*Math.PI/32, lx=Math.cos(angle)*.88,ly=Math.sin(angle)*.88,lz=Math.sqrt(1-.88*.88);
  const time=phase/4;
  for(let y=0;y<size;y++)for(let x=0;x<size;x++){
    const nx=(x+.5-size/2)/radius,ny=(y+.5-size/2)/radius;
    const d2=nx*nx+ny*ny;
    if(d2>=extent*extent)continue;
    const index=(y*size+x)*4;
    let color:RGB,alpha=255;
    if(d2>1){
      const d=Math.sqrt(d2),fade=1-(d-1)/(extent-1);
      const az=Math.atan2(ny,nx);
      // Irregular, slowly changing corona; no flickering random pixels.
      const streak=.65+.35*Math.sin(az*(appearance==='fol'?13:9)+time*.35)*Math.sin(az*5-time*.18);
      const intensity=appearance==='fol'?115:appearance==='yari'?95:94;
      alpha=Math.round(intensity*fade*fade*(appearance==='hano'?1:streak));
      color=palette.halo;
    }else{
      const nz=Math.sqrt(Math.max(0,1-d2));
      // Sphere coordinates, not a second world model.
      const u=Math.atan2(nx,nz)+time*(appearance==='hano'?.035:.055);
      const v=Math.asin(clamp(ny,-1,1));
      const n=surface(u*5,v*5,seed);
      if(appearance!=='hano'){
        const cells=surface(u*12+Math.sin(v*4+time*.12),v*12,seed+41);
        const limb=.45+.55*nz;
        const temperature=clamp((.36+n*.68+cells*.22)*limb);
        color=temperature<.5?mix(palette.dark,palette.mid,temperature*2):mix(palette.mid,palette.bright,(temperature-.5)*2);
        // Keep a bright, recognizable edge and differentiated granular photospheres.
        if(d2>.91)color=mix(color,palette.mid,.36);
      }else{
        const land=surface(u*2.7,v*2.7,seed+29);
        const clouds=surface(u*4+time*.018,v*7,seed+83);
        const ocean:RGB=[24,91,134],rock:RGB=[113,128,95],vegetation:RGB=[55,120,99],mineral:RGB=[157,117,77];
        let base=land<.49?mix(ocean,[57,151,170],n*.65):mix(vegetation,rock,clamp((land-.49)*4));
        if(land>.66)base=mix(base,mineral,.48);
        if(clouds>.61)base=mix(base,[207,226,228],clamp((clouds-.61)*3));
        // Direction follows Fol in screen space; the assumed frontal component is artistic.
        const daylight=clamp(nx*lx+ny*ly+nz*lz);
        color=mix([8,17,30],base,.13+.87*daylight);
        const rim=clamp((1-nz)*.6)*(.35+.65*daylight);
        color=mix(color,palette.halo,rim);
      }
    }
    bytes[index]=color[0];bytes[index+1]=color[1];bytes[index+2]=color[2];bytes[index+3]=alpha;
  }
  return bytes;
}
/** Continuous presentation weights over a bounded set of expensive texture samples. */
export function textureSamples(seconds:number,sector:number,large:boolean,appearance:Appearance){
  const value=Number.isFinite(seconds)?Math.max(0,seconds*4):0,step=large?4:1;
  const phase=Math.floor(visualPhase(seconds)/step)*step,t=(value-phase)/step;
  const light=appearance==='hano'&&Number.isFinite(sector)?((sector%32)+32)%32:0;
  const direction=Math.floor(light),u=light-direction;
  return [{phase,sector:direction,weight:(1-t)*(1-u)},
    {phase:phase+step,sector:direction,weight:t*(1-u)},
    {phase,sector:(direction+1)%32,weight:(1-t)*u},
    {phase:phase+step,sector:(direction+1)%32,weight:t*u}].filter(s=>s.weight>0);
}
interface SpriteCache { size:number; endpoints:Map<string,HTMLCanvasElement>; mixed:HTMLCanvasElement; }
const cache=new WeakMap<CanvasRenderingContext2D,Map<Appearance,SpriteCache>>();
function makeCanvas(ctx:CanvasRenderingContext2D,size:number){
  const canvas=ctx.canvas.ownerDocument.createElement('canvas');canvas.width=size;canvas.height=size;return canvas;
}
export function paintBody(ctx:CanvasRenderingContext2D,appearance:Appearance,x:number,y:number,r:number,seconds:number,sector:number):void {
  const spec=spriteSpec(r,appearance),samples=textureSamples(seconds,sector,spec.size>256,appearance);
  let sprites=cache.get(ctx);
  if(!sprites){sprites=new Map();cache.set(ctx,sprites);}
  let sprite=sprites.get(appearance);
  if(!sprite||sprite.size!==spec.size){sprite={size:spec.size,endpoints:new Map(),mixed:makeCanvas(ctx,spec.size)};sprites.set(appearance,sprite);}
  const key=(s:{phase:number;sector:number})=>s.phase+':'+s.sector;
  const keep=new Set(samples.map(key));
  for(const k of sprite.endpoints.keys())if(!keep.has(k))sprite.endpoints.delete(k);
  for(const sample of samples){
    const k=key(sample);
    if(sprite.endpoints.has(k))continue;
    const canvas=makeCanvas(ctx,spec.size),raster=canvas.getContext('2d');
    if(!raster)return;
    const image=raster.createImageData(spec.size,spec.size);
    image.data.set(bodyPixels(appearance,spec,sample.phase,sample.sector));
    raster.putImageData(image,0,0);sprite.endpoints.set(k,canvas);
  }
  let source=sprite.endpoints.get(key(samples[0]))!;
  if(samples.length>1){
    const raster=sprite.mixed.getContext('2d');
    if(!raster)return;
    raster.clearRect(0,0,spec.size,spec.size);
    // Add premultiplied weighted RGBA, then composite once onto the scene.
    raster.globalCompositeOperation='lighter';
    for(const sample of samples){raster.globalAlpha=sample.weight;raster.drawImage(sprite.endpoints.get(key(sample))!,0,0);}
    raster.globalAlpha=1;raster.globalCompositeOperation='source-over';source=sprite.mixed;
  }
  const span=Math.max(3,r*spec.extent*2);
  // At native raster size, low-quality interpolation affects only fractional pixel edges.
  // Very large sprites retain nearest-neighbor LOD rather than blurring enlarged texels.
  ctx.imageSmoothingEnabled=span<=spec.size*1.25;
  ctx.imageSmoothingQuality='low';
  ctx.drawImage(source,x-span/2,y-span/2,span,span);
  ctx.imageSmoothingEnabled=false;
}

import type { Body, Frame, View } from '../ipc/atlas';

export const PRESENTATION_DELAY_MS = 80;
const MAX_GAP_MS = 250;
const CAPACITY = 16;
type Sample = { frame: Frame; received: number; viewKey: string };

export function viewKey(v: View): string {
  return [v.width,v.height,v.x,v.y,v.zoom,v.azimuth,v.elevation].join(':');
}
const mix = (a:number,b:number,t:number) => a+(b-a)*t;

/** Visual-only interpolation. Do not feed these coordinates back to Rust. */
export function interpolate(a:Frame,b:Frame,alpha:number):Frame {
  const t=Math.max(0,Math.min(1,alpha));
  if(t===0)return a;
  if(t===1)return b;
  const previous=new Map(a.bodies.map(body=>[body.id,body]));
  const bodies=b.bodies.map((body):Body=>{
    const old=previous.get(body.id);
    if(!old)return body;
    return {...body,screen:[mix(old.screen[0],body.screen[0],t),mix(old.screen[1],body.screen[1],t)],
      depth:mix(old.depth,body.depth,t),
      position:[mix(old.position[0],body.position[0],t),mix(old.position[1],body.position[1],t),mix(old.position[2],body.position[2],t)]};
  }).sort((x,y)=>x.depth-y.depth||x.id-y.id);
  return {...b,seconds:mix(a.seconds,b.seconds,t),bodies};
}

/** Bounded, monotonic receive-time history. Hold endpoints; never extrapolate.
 * Camera changes, clock discontinuities and long gaps start a new segment. */
export class SnapshotBuffer {
  private samples:Sample[]=[];
  clear(){this.samples=[];}
  push(frame:Frame,received:number,key:string):void {
    if(!Number.isFinite(received))return;
    const prev=this.samples.at(-1);
    if(prev&&received<=prev.received)return;
    if(prev&&(key!==prev.viewKey||frame.paused!==prev.frame.paused||frame.speed!==prev.frame.speed||
      frame.seconds<prev.frame.seconds||received-prev.received>MAX_GAP_MS||
      frame.bodies.length!==prev.frame.bodies.length||
      frame.bodies.some(body=>!prev.frame.bodies.some(old=>old.id===body.id))))this.clear();
    this.samples.push({frame,received,viewKey:key});
    if(this.samples.length>CAPACITY)this.samples.shift();
  }
  at(now:number):Frame|null {
    const first=this.samples[0],last=this.samples.at(-1);
    if(!first||!last)return null;
    if(last.frame.paused||!Number.isFinite(now))return last.frame;
    const target=now-PRESENTATION_DELAY_MS;
    if(target<=first.received)return first.frame;
    if(target>=last.received)return last.frame;
    for(let i=1;i<this.samples.length;i++){
      const b=this.samples[i],a=this.samples[i-1];
      if(target<=b.received)return interpolate(a.frame,b.frame,(target-a.received)/(b.received-a.received));
    }
    return last.frame;
  }
  get latestReceived():number|null {return this.samples.at(-1)?.received??null;}
}

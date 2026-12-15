import type { Body,Frame } from '../ipc/atlas';

/** In the orthographic view, ray/sphere intersection maps to a disc hit.
 * Choose the visible silhouette in reverse painter order. */
export function pick(bodies:readonly Pick<Body,'id'|'screen'|'screenRadius'>[],x:number,y:number):number|undefined{
  for(let i=bodies.length-1;i>=0;i--){
    const b=bodies[i];if(Math.hypot(x-b.screen[0],y-b.screen[1])<=b.screenRadius)return b.id;
  }
}

export interface AtlasLabel { id:number;name:string;left:number;top:number;width:number; }
/** HTML labels remain readable and follow the interpolated projection, not the latest IPC snapshot. */
export function atlasLabels(frame:Frame):AtlasLabel[]{
  const used:AtlasLabel[]=[];
  for(const b of [...frame.bodies].reverse()){
    const [x,y]=b.screen;
    if(x<0||x>=frame.width||y<0||y>=frame.height)continue;
    const width=Math.min(frame.width,b.name.length*8+8),height=16;
    const left=Math.max(0,Math.min(frame.width-width,x+b.screenRadius*(b.id===0?1.8:b.id===1?1.55:1.16)+6));
    const top=Math.max(0,Math.min(frame.height-height,y-height/2));
    if(used.some(l=>left<l.left+l.width&&left+width>l.left&&top<l.top+height&&top+height>l.top))continue;
    used.push({id:b.id,name:b.name,left,top,width});
  }
  return used;
}

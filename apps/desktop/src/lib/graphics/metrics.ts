/** Rolling monotonic timing samples, all durations in milliseconds. */
export interface Stats { count:number; mean:number; p95:number; }
export function summarize(values:readonly number[]):Stats|null {
  if(!values.length)return null;
  const sorted=[...values].sort((a,b)=>a-b);
  return {count:values.length,mean:values.reduce((a,b)=>a+b,0)/values.length,p95:sorted[Math.ceil(sorted.length*.95)-1]};
}
export class Samples {
  private values:number[]=[];
  private readonly capacity:number;
  constructor(capacity=120){this.capacity=Math.max(1,Math.floor(capacity));}
  add(ms:number){
    if(!Number.isFinite(ms)||ms<0)return;
    this.values.push(ms);
    if(this.values.length>this.capacity)this.values.shift();
  }
  clear(){this.values=[];}
  stats(){return summarize(this.values);}
}

import type { Frame,Point } from '../ipc/atlas';
import { SPACE_BACKGROUND,type Star } from './starfield.ts';
import { bodyPixels,spriteSpec,textureSamples,lightSector,type Appearance } from './body-art.ts';

const STAR_VERTEX=`#version 300 es
layout(location=0) in vec4 a_star;
uniform vec2 u_size;
uniform float u_time;
out vec3 v_color;
void main(){
  float s=1.0+a_star.w;
  vec2 p=floor(a_star.xy*u_size)+vec2(s*.5);
  gl_Position=vec4(p.x/u_size.x*2.0-1.0,1.0-p.y/u_size.y*2.0,0.0,1.0);
  gl_PointSize=s;
  float intensity=floor(65.0+mix(28.0,105.0,a_star.w)*(.65+.35*cos(u_time*.65+a_star.z*6.28318530718))+.5);
  v_color=(vec3(intensity)+vec3(0,12,26))/255.0;
}`;
const STAR_FRAGMENT=`#version 300 es
precision highp float;
in vec3 v_color;
out vec4 outColor;
void main(){outColor=vec4(v_color,1);}`;
const LINE_VERTEX=`#version 300 es
layout(location=0) in vec2 a_point;
uniform vec2 u_size;
void main(){gl_Position=vec4(a_point.x/u_size.x*2.0-1.0,1.0-a_point.y/u_size.y*2.0,0,1);}`;
const LINE_FRAGMENT=`#version 300 es
precision highp float;
uniform vec3 u_color;
out vec4 outColor;
void main(){outColor=vec4(u_color,1);}`;
const BODY_VERTEX=`#version 300 es
layout(location=0) in vec2 a_uv;
uniform vec2 u_size;
uniform vec4 u_rect;
out vec2 v_uv;
void main(){v_uv=a_uv;vec2 p=u_rect.xy+a_uv*u_rect.zw;gl_Position=vec4(p.x/u_size.x*2.0-1.0,1.0-p.y/u_size.y*2.0,0,1);}`;
const BODY_FRAGMENT=`#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex0;
uniform sampler2D u_tex1;
uniform sampler2D u_tex2;
uniform sampler2D u_tex3;
uniform vec4 u_weights;
out vec4 outColor;
void main(){outColor=texture(u_tex0,v_uv)*u_weights.x+texture(u_tex1,v_uv)*u_weights.y+texture(u_tex2,v_uv)*u_weights.z+texture(u_tex3,v_uv)*u_weights.w;}`;

type GL=WebGL2RenderingContext;
type Pipeline={program:WebGLProgram;vao:WebGLVertexArrayObject;buffer:WebGLBuffer;uniforms:Record<string,WebGLUniformLocation>};
function requireResource<T>(value:T|null,message:string):T{if(value===null)throw new Error(message);return value;}
function shader(gl:GL,kind:number,source:string){
  const s=requireResource(gl.createShader(kind),'Cannot create shader');
  gl.shaderSource(s,source);gl.compileShader(s);
  if(!gl.getShaderParameter(s,gl.COMPILE_STATUS)){const log=gl.getShaderInfoLog(s);gl.deleteShader(s);throw new Error('Shader compilation: '+log);}
  return s;
}
function pipeline(gl:GL,vertex:string,fragment:string,components:number,names:string[]):Pipeline{
  const vs=shader(gl,gl.VERTEX_SHADER,vertex),fs=shader(gl,gl.FRAGMENT_SHADER,fragment);
  const program=requireResource(gl.createProgram(),'Cannot create program');
  gl.attachShader(program,vs);gl.attachShader(program,fs);gl.linkProgram(program);
  gl.deleteShader(vs);gl.deleteShader(fs);
  if(!gl.getProgramParameter(program,gl.LINK_STATUS)){const log=gl.getProgramInfoLog(program);gl.deleteProgram(program);throw new Error('Program link: '+log);}
  const vao=requireResource(gl.createVertexArray(),'Cannot create vertex array'),buffer=requireResource(gl.createBuffer(),'Cannot create buffer');
  gl.bindVertexArray(vao);gl.bindBuffer(gl.ARRAY_BUFFER,buffer);gl.enableVertexAttribArray(0);gl.vertexAttribPointer(0,components,gl.FLOAT,false,0,0);
  const uniforms:Record<string,WebGLUniformLocation>={};
  for(const name of names)uniforms[name]=requireResource(gl.getUniformLocation(program,name),'Missing uniform '+name);
  return {program,vao,buffer,uniforms};
}
function rgb(hex:string):[number,number,number]{return [1,3,5].map(i=>parseInt(hex.slice(i,i+2),16)/255) as [number,number,number];}
type CachedBody={size:number;textures:Map<string,WebGLTexture>};
type Geometry={key:string;grid:Frame['grid'];orbits:Frame['orbits'];gridCount:number;orbitCount:number};

/** Single WebGL scene renderer. Rust owns projection and world state.
 * CPU generates bounded pixel-art source textures; the GPU performs drawing and blending. */
export class GpuRenderer {
  readonly gl:GL;
  readonly adapter:string;
  private star:Pipeline;
  private grid:Pipeline;
  private orbits:Pipeline;
  private selection:Pipeline;
  private body:Pipeline;
  private field:Star[]|null=null;
  private geometry:Geometry|null=null;
  private sprites=new Map<Appearance,CachedBody>();
  private accent:[number,number,number];
  constructor(readonly canvas:HTMLCanvasElement){
    this.gl=requireResource(canvas.getContext('webgl2',{alpha:false,antialias:false,depth:false,stencil:false,preserveDrawingBuffer:false}), 'WebGL 2 unavailable');
    const gl=this.gl;
    const debug=gl.getExtension('WEBGL_debug_renderer_info');
    this.adapter=String(gl.getParameter(debug?debug.UNMASKED_RENDERER_WEBGL:gl.RENDERER));
    this.star=pipeline(gl,STAR_VERTEX,STAR_FRAGMENT,4,['u_size','u_time']);
    this.grid=pipeline(gl,LINE_VERTEX,LINE_FRAGMENT,2,['u_size','u_color']);
    this.orbits=pipeline(gl,LINE_VERTEX,LINE_FRAGMENT,2,['u_size','u_color']);
    this.selection=pipeline(gl,LINE_VERTEX,LINE_FRAGMENT,2,['u_size','u_color']);
    this.body=pipeline(gl,BODY_VERTEX,BODY_FRAGMENT,2,['u_size','u_rect','u_weights','u_tex0','u_tex1','u_tex2','u_tex3']);
    this.upload(this.body,new Float32Array([0,0,1,0,0,1,1,1]),gl.STATIC_DRAW);
    const token=canvas.ownerDocument.defaultView?.getComputedStyle(canvas.ownerDocument.documentElement).getPropertyValue('--accent-light').trim()??'';
    this.accent=rgb(/^#[0-9a-f]{6}$/i.test(token)?token:'#ffda63');
    gl.disable(gl.DITHER);gl.disable(gl.DEPTH_TEST);gl.disable(gl.CULL_FACE);
    gl.enable(gl.BLEND);gl.blendFunc(gl.ONE,gl.ONE_MINUS_SRC_ALPHA);
  }
  private upload(p:Pipeline,data:Float32Array,usage:number){
    const gl=this.gl;gl.bindVertexArray(p.vao);gl.bindBuffer(gl.ARRAY_BUFFER,p.buffer);gl.bufferData(gl.ARRAY_BUFFER,data,usage);
  }
  private use(p:Pipeline,w:number,h:number){
    const gl=this.gl;gl.useProgram(p.program);gl.bindVertexArray(p.vao);gl.uniform2f(p.uniforms.u_size,w,h);
  }
  clear(){
    const gl=this.gl;gl.viewport(0,0,gl.drawingBufferWidth,gl.drawingBufferHeight);gl.clearColor(...rgb(SPACE_BACKGROUND),1);gl.clear(gl.COLOR_BUFFER_BIT);
  }
  background(field:Star[],seconds:number){
    const gl=this.gl;
    this.clear();
    if(this.field!==field){
      this.upload(this.star,new Float32Array(field.flatMap(s=>[s.x,s.y,s.phase,s.bright?1:0])),gl.STATIC_DRAW);
      this.field=field;
    }
    this.use(this.star,gl.drawingBufferWidth,gl.drawingBufferHeight);
    gl.uniform1f(this.star.uniforms.u_time,seconds);
    gl.drawArrays(gl.POINTS,0,field.length);
  }
  private drawLines(p:Pipeline,count:number,color:[number,number,number],w:number,h:number){
    this.use(p,w,h);this.gl.uniform3f(p.uniforms.u_color,...color);this.gl.drawArrays(this.gl.LINES,0,count);
  }
  private prepareGeometry(frame:Frame,cache:boolean){
    const g=this.geometry;
    if(cache&&g&&g.grid===frame.grid&&g.orbits===frame.orbits)return g;
    const key=JSON.stringify([frame.grid,frame.orbits]);
    if(cache&&g&&g.key===key){g.grid=frame.grid;g.orbits=frame.orbits;return g;}
    const grid=new Float32Array(frame.grid.flat(2));
    const segments:number[]=[];
    for(const path of frame.orbits)for(let i=1;i<path.length;i++)segments.push(...path[i-1],...path[i]);
    this.upload(this.grid,grid,this.gl.STATIC_DRAW);
    this.upload(this.orbits,new Float32Array(segments),this.gl.STATIC_DRAW);
    return this.geometry={key,grid:frame.grid,orbits:frame.orbits,gridCount:grid.length/2,orbitCount:segments.length/2};
  }
  sprite(appearance:Appearance,x:number,y:number,r:number,seconds:number,sector:number){
    const gl=this.gl,spec=spriteSpec(r,appearance),samples=textureSamples(seconds,sector,spec.size>256,appearance);
    let entry=this.sprites.get(appearance);
    if(!entry||entry.size!==spec.size){
      if(entry)for(const tex of entry.textures.values())gl.deleteTexture(tex);
      entry={size:spec.size,textures:new Map()};this.sprites.set(appearance,entry);
    }
    const key=(s:{phase:number;sector:number})=>s.phase+':'+s.sector;
    const keep=new Set(samples.map(key));
    for(const [k,tex] of entry.textures)if(!keep.has(k)){gl.deleteTexture(tex);entry.textures.delete(k);}
    const span=Math.max(3,r*spec.extent*2),filter=span<=spec.size*1.25?gl.LINEAR:gl.NEAREST;
    for(const s of samples){
      const k=key(s);
      if(entry.textures.has(k))continue;
      const tex=requireResource(gl.createTexture(),'Cannot create sprite texture');
      const pixels=bodyPixels(appearance,spec,s.phase,s.sector);
      // Premultiply before filtering to avoid dark/colored transparent edges.
      for(let i=0;i<pixels.length;i+=4){const a=pixels[i+3]/255;pixels[i]*=a;pixels[i+1]*=a;pixels[i+2]*=a;}
      gl.activeTexture(gl.TEXTURE0);gl.bindTexture(gl.TEXTURE_2D,tex);
      gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,spec.size,spec.size,0,gl.RGBA,gl.UNSIGNED_BYTE,pixels);
      gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);
      entry.textures.set(k,tex);
    }
    this.use(this.body,gl.drawingBufferWidth,gl.drawingBufferHeight);
    gl.uniform4f(this.body.uniforms.u_rect,x-span/2,y-span/2,span,span);
    const weights=[0,0,0,0];
    for(let i=0;i<4;i++){
      const s=samples[i]??samples[0];weights[i]=samples[i]?.weight??0;
      gl.activeTexture(gl.TEXTURE0+i);gl.bindTexture(gl.TEXTURE_2D,entry.textures.get(key(s))!);
      gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,filter);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,filter);
      gl.uniform1i(this.body.uniforms['u_tex'+i],i);
    }
    gl.uniform4fv(this.body.uniforms.u_weights,weights);
    gl.drawArrays(gl.TRIANGLE_STRIP,0,4);
  }
  atlas(frame:Frame,field:Star[],seconds:number,selected:number,grid:boolean,orbits:boolean,cacheGeometry=true){
    const gl=this.gl,w=gl.drawingBufferWidth,h=gl.drawingBufferHeight;
    this.background(field,seconds);
    if(grid||orbits){
      const g=this.prepareGeometry(frame,cacheGeometry);
      if(grid)this.drawLines(this.grid,g.gridCount,rgb('#293957'),frame.width,frame.height);
      if(orbits)this.drawLines(this.orbits,g.orbitCount,rgb('#526889'),frame.width,frame.height);
    }
    const sx=w/frame.width,sy=h/frame.height,scale=Math.min(sx,sy);
    const point=([x,y]:Point):Point=>[x*sx,y*sy];
    const primary=frame.bodies.find(b=>b.id===0);
    for(const b of frame.bodies){
      const [x,y]=point(b.screen),r=Math.max(.75,b.screenRadius*scale),appearance:Appearance=b.id===0?'fol':b.id===1?'yari':'hano';
      const extent=appearance==='fol'?1.8:appearance==='yari'?1.55:1.16;
      if(x+r*extent<0||x-r*extent>w||y+r*extent<0||y-r*extent>h)continue;
      const sector=primary?lightSector((primary.screen[0]-b.screen[0])*sx,(primary.screen[1]-b.screen[1])*sy):20;
      this.sprite(appearance,x,y,r,seconds,sector);
    }
    const b=frame.bodies.find(b=>b.id===selected);
    if(b){
      const [x,y]=point(b.screen),r=(b.screenRadius+6)*scale,edge=6*scale;
      this.upload(this.selection,new Float32Array([x-r,y-r,x-r+edge,y-r,x-r,y-r,x-r,y-r+edge,x+r,y+r,x+r-edge,y+r,x+r,y+r,x+r,y+r-edge]),gl.DYNAMIC_DRAW);
      this.drawLines(this.selection,8,this.accent,w,h);
    }
  }
  readPixels(x=0,y=0,w=this.gl.drawingBufferWidth,h=this.gl.drawingBufferHeight){
    const gl=this.gl,pixels=new Uint8Array(w*h*4);gl.readPixels(x,y,w,h,gl.RGBA,gl.UNSIGNED_BYTE,pixels);
    if(gl.getError()!==gl.NO_ERROR)throw new Error('WebGL readback failed');return pixels;
  }
  dispose(){
    const gl=this.gl;
    for(const e of this.sprites.values())for(const tex of e.textures.values())gl.deleteTexture(tex);
    this.sprites.clear();
    for(const p of [this.star,this.grid,this.orbits,this.selection,this.body]){gl.deleteBuffer(p.buffer);gl.deleteVertexArray(p.vao);gl.deleteProgram(p.program);}
  }
}

/** Rebuild resources on context restore; no hidden Canvas 2D fallback. */
export function mountGpu(canvas:HTMLCanvasElement,onStatus:(message:string|null)=>void){
  let renderer:GpuRenderer|null=null;
  const init=()=>{try{renderer=new GpuRenderer(canvas);onStatus(null);}catch(e){renderer=null;onStatus(e instanceof Error?e.message:'WebGL 2 unavailable');}};
  const lost=(event:Event)=>{event.preventDefault();renderer=null;onStatus('Graphics context lost; waiting for restore');};
  canvas.addEventListener('webglcontextlost',lost);canvas.addEventListener('webglcontextrestored',init);
  init();
  return {get renderer(){return renderer;},dispose(){canvas.removeEventListener('webglcontextlost',lost);canvas.removeEventListener('webglcontextrestored',init);renderer?.dispose();renderer=null;}};
}

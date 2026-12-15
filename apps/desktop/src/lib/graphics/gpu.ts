import * as THREE from 'three';
import { IndustrialLab,DETAIL_NAMES } from './model-lab.ts';
import type { Frame,Point } from '../ipc/atlas';
import { SPACE_BACKGROUND,type Star } from './starfield.ts';
import { bodyPixels,spriteSpec,textureSamples,lightSector,type Appearance } from './body-art.ts';

const STAR_VERTEX=`in vec3 position;
in float a_bright;
uniform vec2 u_size;
uniform float u_time;
out vec3 v_color;
void main(){
  float s=1.0+a_bright;
  vec2 p=floor(position.xy*u_size)+vec2(s*.5);
  gl_Position=vec4(p.x/u_size.x*2.0-1.0,1.0-p.y/u_size.y*2.0,0.0,1.0);
  gl_PointSize=s;
  float intensity=floor(65.0+mix(28.0,105.0,a_bright)*(.65+.35*cos(u_time*.65+position.z*6.28318530718))+.5);
  v_color=(vec3(intensity)+vec3(0,12,26))/255.0;
}`;
const STAR_FRAGMENT=`precision highp float;
in vec3 v_color;
out vec4 outColor;
void main(){outColor=vec4(v_color,1);}`;
const LINE_VERTEX=`in vec3 position;
uniform vec2 u_size;
void main(){gl_Position=vec4(position.x/u_size.x*2.0-1.0,1.0-position.y/u_size.y*2.0,0,1);}`;
const LINE_FRAGMENT=`precision highp float;
uniform vec3 u_color;
out vec4 outColor;
void main(){outColor=vec4(u_color,1);}`;
const BODY_VERTEX=`
in vec3 position;
uniform mat4 modelViewMatrix;
uniform mat4 projectionMatrix;
uniform float u_extent;
uniform bool u_halo;
out vec2 v_uv;
void main(){
  v_uv=vec2(.5)+position.xy*vec2(.5,-.5)/(u_halo?1.0:u_extent);
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1);
}`;
const BODY_FRAGMENT=`
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex0;
uniform sampler2D u_tex1;
uniform sampler2D u_tex2;
uniform sampler2D u_tex3;
uniform vec4 u_weights;
uniform float u_extent;
uniform bool u_halo;
out vec4 outColor;
void main(){
  if(u_halo && length(v_uv-vec2(.5))*2.0*u_extent<1.0)discard;
  outColor=texture(u_tex0,v_uv)*u_weights.x+texture(u_tex1,v_uv)*u_weights.y+texture(u_tex2,v_uv)*u_weights.z+texture(u_tex3,v_uv)*u_weights.w;
}`;

type Uniforms=Record<string,THREE.IUniform>;
function rgb(hex:string){return new THREE.Vector3(...([1,3,5].map(i=>parseInt(hex.slice(i,i+2),16)/255) as [number,number,number]));}
function raw(vertexShader:string,fragmentShader:string,uniforms:Uniforms,transparent=false){
  return new THREE.RawShaderMaterial({vertexShader,fragmentShader,uniforms,glslVersion:THREE.GLSL3,
    transparent,depthTest:false,depthWrite:false,blending:transparent?THREE.CustomBlending:THREE.NoBlending,
    blendSrc:THREE.OneFactor,blendDst:THREE.OneMinusSrcAlphaFactor,blendEquation:THREE.AddEquation,toneMapped:false});
}
function geometry(points:readonly number[]){
  const g=new THREE.BufferGeometry();g.setAttribute('position',new THREE.BufferAttribute(new Float32Array(points),3));return g;
}
function replaceGeometry(object:THREE.Points|THREE.LineSegments,next:THREE.BufferGeometry){
  object.geometry.dispose();object.geometry=next;
}
function lineObject(color:string,order:number,transparent=false){
  const material=raw(LINE_VERTEX,LINE_FRAGMENT,{u_size:{value:new THREE.Vector2(1,1)},u_color:{value:rgb(color)}},transparent);
  const object=new THREE.LineSegments(geometry([]),material);object.frustumCulled=false;object.renderOrder=order;return object;
}
function lineVertices(points:readonly Point[]){return points.flatMap(([x,y])=>[x,y,0]);}
type BodyModel={core:THREE.Mesh<THREE.SphereGeometry,THREE.RawShaderMaterial>;halo:THREE.Mesh<THREE.PlaneGeometry,THREE.RawShaderMaterial>;size:number;textures:Map<string,THREE.DataTexture>};
type Geometry={key:string;grid:Frame['grid'];orbits:Frame['orbits']};

/** Single Three.js scene renderer. Rust owns world projection. Initial models
 * are sphere meshes in projected view space with pixel materials and halo planes. */
export class GpuRenderer {
  readonly gl:WebGL2RenderingContext;
  readonly adapter:string;
  private renderer:THREE.WebGLRenderer;
  private scene=new THREE.Scene();
  private camera=new THREE.OrthographicCamera(0,1,1,0,.1,1e7);
  private star:THREE.Points<THREE.BufferGeometry,THREE.RawShaderMaterial>;
  private grid=lineObject('#293957',1);
  private orbits=lineObject('#526889',2);
  private selection:ReturnType<typeof lineObject>;
  private sphere=new THREE.SphereGeometry(1,48,32);
  private plane=new THREE.PlaneGeometry(2,2);
  private field:Star[]|null=null;
  private geometry:Geometry|null=null;
  private sprites=new Map<Appearance,BodyModel>();
  private lab:IndustrialLab|null=null;
  private width=0;
  private height=0;
  constructor(readonly canvas:HTMLCanvasElement){
    this.renderer=new THREE.WebGLRenderer({canvas,alpha:false,antialias:false,depth:true,stencil:false,preserveDrawingBuffer:false});
    this.renderer.setPixelRatio(1);this.renderer.setClearColor(SPACE_BACKGROUND,1);
    this.renderer.debug.checkShaderErrors=true;
    this.renderer.debug.onShaderError=(gl,program,vertex,fragment)=>{
      throw new Error('Three.js shader: '+[gl.getProgramInfoLog(program),gl.getShaderInfoLog(vertex),gl.getShaderInfoLog(fragment)].join(' '));
    };
    const context=this.renderer.getContext();
    if(!(context instanceof WebGL2RenderingContext)){this.renderer.dispose();throw new Error('WebGL 2 required');}
    this.gl=context;
    const debug=this.gl.getExtension('WEBGL_debug_renderer_info');
    this.adapter=String(this.gl.getParameter(debug?debug.UNMASKED_RENDERER_WEBGL:this.gl.RENDERER));
    this.camera.position.z=1000000;
    const material=raw(STAR_VERTEX,STAR_FRAGMENT,{u_size:{value:new THREE.Vector2(1,1)},u_time:{value:0}});
    this.star=new THREE.Points(geometry([]),material);this.star.frustumCulled=false;this.star.renderOrder=0;
    const token=canvas.ownerDocument.defaultView?.getComputedStyle(canvas.ownerDocument.documentElement).getPropertyValue('--accent-light').trim()??'';
    this.selection=lineObject(/^#[0-9a-f]{6}$/i.test(token)?token:'#ffda63',100,true);
    this.scene.add(this.star,this.grid,this.orbits,this.selection);this.resize();
  }
  get drawCalls(){return this.renderer.info.render.calls;}
  get triangles(){return this.renderer.info.render.triangles;}
  get textureCount(){return this.renderer.info.memory.textures;}
  private resize(){
    const w=this.canvas.width,h=this.canvas.height;
    if(w===this.width&&h===this.height)return;
    this.width=w;this.height=h;this.renderer.setSize(w,h,false);
    this.camera.right=w;this.camera.top=h;this.camera.updateProjectionMatrix();
  }
  private hide(){
    this.star.visible=false;this.grid.visible=false;this.orbits.visible=false;this.selection.visible=false;
    for(const entry of this.sprites.values()){entry.core.visible=false;entry.halo.visible=false;}
  }
  clear(){this.resize();this.hide();this.renderer.clear();}
  private render(){this.renderer.render(this.scene,this.camera);}
  private prepareBackground(field:Star[],seconds:number){
    this.resize();this.hide();
    if(this.field!==field){
      const g=geometry(field.flatMap(s=>[s.x,s.y,s.phase]));
      g.setAttribute('a_bright',new THREE.Float32BufferAttribute(field.map(s=>s.bright?1:0),1));
      replaceGeometry(this.star,g);this.field=field;
    }
    this.star.material.uniforms.u_size.value.set(this.width,this.height);
    this.star.material.uniforms.u_time.value=seconds;this.star.visible=true;
  }
  background(field:Star[],seconds:number){this.prepareBackground(field,seconds);this.render();}
  private prepareGeometry(frame:Frame,cache:boolean){
    const g=this.geometry;
    if(cache&&g&&g.grid===frame.grid&&g.orbits===frame.orbits)return;
    const key=JSON.stringify([frame.grid,frame.orbits]);
    if(cache&&g&&g.key===key){g.grid=frame.grid;g.orbits=frame.orbits;return;}
    replaceGeometry(this.grid,geometry(lineVertices(frame.grid.flat())));
    const segments:Point[]=[];
    for(const path of frame.orbits)for(let i=1;i<path.length;i++)segments.push(path[i-1],path[i]);
    replaceGeometry(this.orbits,geometry(lineVertices(segments)));
    this.geometry={key,grid:frame.grid,orbits:frame.orbits};
  }
  private model(appearance:Appearance):BodyModel{
    const existing=this.sprites.get(appearance);if(existing)return existing;
    const uniforms=(halo:boolean):Uniforms=>({u_tex0:{value:null},u_tex1:{value:null},u_tex2:{value:null},u_tex3:{value:null},
      u_weights:{value:new THREE.Vector4()},u_extent:{value:1},u_halo:{value:halo}});
    const core=new THREE.Mesh(this.sphere,raw(BODY_VERTEX,BODY_FRAGMENT,uniforms(false),true));
    const halo=new THREE.Mesh(this.plane,raw(BODY_VERTEX,BODY_FRAGMENT,uniforms(true),true));
    core.name=appearance+'-sphere';halo.name=appearance+'-halo';
    core.frustumCulled=false;halo.frustumCulled=false;core.visible=false;halo.visible=false;
    this.scene.add(core,halo);
    const entry={core,halo,size:0,textures:new Map<string,THREE.DataTexture>()};
    this.sprites.set(appearance,entry);return entry;
  }
  private prepareSprite(appearance:Appearance,x:number,y:number,r:number,seconds:number,sector:number,order:number){
    const spec=spriteSpec(r,appearance),samples=textureSamples(seconds,sector,spec.size>256,appearance),entry=this.model(appearance);
    if(entry.size!==spec.size){for(const tex of entry.textures.values())tex.dispose();entry.textures.clear();entry.size=spec.size;}
    const key=(s:{phase:number;sector:number})=>s.phase+':'+s.sector;
    const keep=new Set(samples.map(key));
    for(const [k,tex] of entry.textures)if(!keep.has(k)){tex.dispose();entry.textures.delete(k);}
    const span=Math.max(3,r*spec.extent*2),filter=span<=spec.size*1.25?THREE.LinearFilter:THREE.NearestFilter;
    for(const s of samples){
      const k=key(s);
      if(!entry.textures.has(k)){
        const pixels=bodyPixels(appearance,spec,s.phase,s.sector);
        for(let i=0;i<pixels.length;i+=4){const a=pixels[i+3]/255;pixels[i]*=a;pixels[i+1]*=a;pixels[i+2]*=a;}
        const tex=new THREE.DataTexture(new Uint8Array(pixels),spec.size,spec.size,THREE.RGBAFormat,THREE.UnsignedByteType);
        tex.colorSpace=THREE.NoColorSpace;tex.generateMipmaps=false;tex.minFilter=filter;tex.magFilter=filter;tex.needsUpdate=true;
        entry.textures.set(k,tex);
      }
      const tex=entry.textures.get(k)!;
      if(tex.minFilter!==filter||tex.magFilter!==filter){tex.minFilter=filter;tex.magFilter=filter;tex.needsUpdate=true;}
    }
    for(const mesh of [entry.core,entry.halo]){
      const u=mesh.material.uniforms;
      u.u_extent.value=spec.extent;u.u_weights.value.set(...([0,1,2,3].map(i=>samples[i]?.weight??0) as [number,number,number,number]));
      for(let i=0;i<4;i++)u['u_tex'+i].value=entry.textures.get(key(samples[i]??samples[0]))!;
      mesh.position.set(x,this.height-y,0);mesh.visible=true;
    }
    entry.core.scale.setScalar(span/(2*spec.extent));entry.halo.scale.setScalar(span/2);
    entry.halo.renderOrder=order;entry.core.renderOrder=order+1;
  }
  sprite(appearance:Appearance,x:number,y:number,r:number,seconds:number,sector:number){
    this.resize();this.prepareSprite(appearance,x,y,r,seconds,sector,10);this.render();
  }
  atlas(frame:Frame,field:Star[],seconds:number,selected:number,grid:boolean,orbits:boolean,cacheGeometry=true){
    this.prepareBackground(field,seconds);
    if(grid||orbits){
      this.prepareGeometry(frame,cacheGeometry);
      for(const object of [this.grid,this.orbits])object.material.uniforms.u_size.value.set(frame.width,frame.height);
      this.grid.visible=grid;this.orbits.visible=orbits;
    }
    const sx=this.width/frame.width,sy=this.height/frame.height,scale=Math.min(sx,sy);
    const point=([x,y]:Point):Point=>[x*sx,y*sy];
    const primary=frame.bodies.find(b=>b.id===0);
    for(const [index,b] of frame.bodies.entries()){
      const [x,y]=point(b.screen),r=Math.max(.75,b.screenRadius*scale),appearance:Appearance=b.id===0?'fol':b.id===1?'yari':'hano';
      const extent=appearance==='fol'?1.8:appearance==='yari'?1.55:1.16;
      if(x+r*extent<0||x-r*extent>this.width||y+r*extent<0||y-r*extent>this.height)continue;
      const sector=primary?lightSector((primary.screen[0]-b.screen[0])*sx,(primary.screen[1]-b.screen[1])*sy):20;
      this.prepareSprite(appearance,x,y,r,seconds,sector,10+index*2);
    }
    const b=frame.bodies.find(b=>b.id===selected);
    if(b){
      const [x,y]=point(b.screen),r=(b.screenRadius+6)*scale,edge=6*scale;
      replaceGeometry(this.selection,geometry(lineVertices([[x-r,y-r],[x-r+edge,y-r],[x-r,y-r],[x-r,y-r+edge],[x+r,y+r],[x+r-edge,y+r],[x+r,y+r],[x+r,y+r-edge]])));
      this.selection.material.uniforms.u_size.value.set(this.width,this.height);this.selection.visible=true;
    }
    this.render();
  }
  /** Visual-only isolated scene, same WebGLRenderer and resource lifecycle. */
  industrial(zoom:number,azimuth:number,elevation:number){
    this.resize();
    this.lab??=new IndustrialLab();
    this.lab.configure(this.width,this.height,zoom,azimuth,elevation);
    this.renderer.render(this.lab.scene,this.lab.camera);
    return {detail:DETAIL_NAMES[this.lab.detail],triangles:this.lab.counts[this.lab.detail]};
  }
  /** CI-only model format probe, conventional 3D camera, same renderer. */
  renderModelProbe(model:THREE.Object3D){
    this.resize();const scene=new THREE.Scene(),camera=new THREE.OrthographicCamera(-1,1,1,-1,.1,10);
    camera.position.z=3;scene.add(model);this.renderer.render(scene,camera);scene.remove(model);
  }
  readPixels(x=0,y=0,w=this.gl.drawingBufferWidth,h=this.gl.drawingBufferHeight){
    const gl=this.gl,pixels=new Uint8Array(w*h*4);gl.readPixels(x,y,w,h,gl.RGBA,gl.UNSIGNED_BYTE,pixels);
    if(gl.getError()!==gl.NO_ERROR)throw new Error('WebGL readback failed');return pixels;
  }
  dispose(){
    this.lab?.dispose();this.lab=null;
    for(const e of this.sprites.values()){for(const tex of e.textures.values())tex.dispose();e.core.material.dispose();e.halo.material.dispose();}
    this.sprites.clear();this.sphere.dispose();this.plane.dispose();
    for(const object of [this.star,this.grid,this.orbits,this.selection]){object.geometry.dispose();object.material.dispose();}
    this.scene.clear();this.renderer.dispose();
  }
}

/** Recreate Three.js resources on context restore; no parallel scene renderer. */
export function mountGpu(canvas:HTMLCanvasElement,onStatus:(message:string|null)=>void){
  let renderer:GpuRenderer|null=null;
  const init=()=>{try{renderer=new GpuRenderer(canvas);onStatus(null);}catch(e){renderer=null;onStatus(e instanceof Error?e.message:'WebGL 2 unavailable');}};
  const lost=(event:Event)=>{event.preventDefault();renderer?.dispose();renderer=null;onStatus('Graphics context lost; waiting for restore');};
  canvas.addEventListener('webglcontextlost',lost);canvas.addEventListener('webglcontextrestored',init);
  init();
  return {get renderer(){return renderer;},dispose(){canvas.removeEventListener('webglcontextlost',lost);canvas.removeEventListener('webglcontextrestored',init);renderer?.dispose();renderer=null;}};
}

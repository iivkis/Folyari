import * as THREE from 'three';
import { SPACE_BACKGROUND } from './starfield.ts';

export type Detail=0|1|2;
export const DETAIL_NAMES=['LOW','MEDIUM','HIGH'] as const;
/** Hysteresis in projected physical pixels, not distance in arbitrary world units. */
export function detailForPixels(pixels:number,previous:Detail):Detail{
  if(!Number.isFinite(pixels)||pixels<0)return 0;
  if(previous===2)return pixels>=180?2:pixels>=64?1:0;
  if(previous===1)return pixels>=220?2:pixels>=64?1:0;
  return pixels>=220?2:pixels>=80?1:0;
}
export function cameraPosition(azimuth:number,elevation:number):[number,number,number]{
  const a=azimuth*Math.PI/180,e=Math.max(15,Math.min(80,elevation))*Math.PI/180;
  return [10*Math.cos(e)*Math.sin(a),10*Math.sin(e),10*Math.cos(e)*Math.cos(a)];
}
/** Original deterministic steel-panel texels. No downloaded image or simulated resource. */
export function panelPixels(size=128):Uint8Array{
  if(!Number.isInteger(size)||size<16||size>256)throw new RangeError('Panel texture size');
  const data=new Uint8Array(size*size*4);
  for(let y=0;y<size;y++)for(let x=0;x<size;x++){
    const i=(y*size+x)*4,u=x%32,v=y%32;
    const seam=u===0||v===0,edge=u===1||v===1,bolt=(u===4||u===27)&&(v===4||v===27);
    const noise=((Math.imul(x+17,73856093)^Math.imul(y+31,19349663))>>>24)%13;
    const shade=seam?38:edge?105:bolt?145:73+noise;
    data.set([shade,Math.min(255,shade+13),Math.min(255,shade+29),255],i);
  }
  return data;
}
function triangleCount(root:THREE.Object3D){
  let count=0;root.traverse(o=>{if(o instanceof THREE.Mesh)count+=(o.geometry.index?.count??o.geometry.getAttribute('position').count)/3;});return count;
}
/** Noncanonical visual sample: platform, two tanks, service module, radiator and rails.
 * All levels share silhouette and materials; no gameplay, physics or external assets. */
export class IndustrialLab {
  readonly scene=new THREE.Scene();
  readonly camera=new THREE.OrthographicCamera(-3,3,3,-3,.1,40);
  readonly texture:THREE.DataTexture;
  readonly levels:THREE.Group[];
  readonly counts:number[];
  private materials:THREE.Material[];
  private geometries=new Set<THREE.BufferGeometry>();
  detail:Detail=0;
  constructor(){
    this.scene.background=new THREE.Color(SPACE_BACKGROUND);
    this.texture=new THREE.DataTexture(panelPixels(),128,128,THREE.RGBAFormat);
    this.texture.colorSpace=THREE.SRGBColorSpace;this.texture.magFilter=THREE.NearestFilter;
    this.texture.minFilter=THREE.NearestMipmapLinearFilter;this.texture.generateMipmaps=true;this.texture.needsUpdate=true;
    const steel=new THREE.MeshStandardMaterial({map:this.texture,roughness:.82,metalness:.15,flatShading:true});
    const dark=new THREE.MeshStandardMaterial({color:'#27384f',roughness:.88,flatShading:true});
    const gold=new THREE.MeshStandardMaterial({color:'#ffc34d',roughness:.65,emissive:'#ffb327',emissiveIntensity:.12,flatShading:true});
    const lamp=new THREE.MeshStandardMaterial({color:'#ffda63',emissive:'#ffc34d',emissiveIntensity:.8,roughness:.6});
    this.materials=[steel,dark,gold,lamp];
    this.levels=([0,1,2] as const).map(level=>{
      const group=new THREE.Group();group.name='industrial-'+DETAIL_NAMES[level];group.visible=false;
      const add=(g:THREE.BufferGeometry,m:THREE.Material,x:number,y:number,z:number)=>{
        this.geometries.add(g);const mesh=new THREE.Mesh(g,m);mesh.position.set(x,y,z);group.add(mesh);return mesh;
      };
      const box=(w:number,h:number,d:number,m:THREE.Material,x:number,y:number,z:number)=>add(new THREE.BoxGeometry(w,h,d),m,x,y,z);
      const tube=(r:number,h:number,m:THREE.Material,x:number,y:number,z:number)=>add(new THREE.CylinderGeometry(r,r,h,[6,12,24][level]),m,x,y,z);
      box(3.8,.22,2.8,dark,0,-.8,0);
      box(1.48,1.35,1.45,steel,-.78,0,0);
      box(1.6,.15,1.55,dark,-.78,.74,0);
      box(.25,.22,.85,gold,-.78,.84,0);
      for(const z of [-.65,.65]){
        tube(.43,1.5,steel,.8,.03,z);
        tube(.45,.16,dark,.8,.73,z);
        tube(.45,.13,gold,.8,-.52,z);
      }
      box(.22,1.15,1.9,dark,1.58,-.06,0);
      box(.45,.13,.12,lamp,-.78,.3,.79);
      if(level>=1){
        for(const z of [-.65,.65]){tube(.46,.065,dark,.8,.35,z);tube(.46,.065,dark,.8,-.23,z);}
        for(let i=0;i<5;i++)box(.26,.07,1.96,steel,1.58,-.55+i*.24,0);
        for(const x of [-1.65,1.65])box(.13,.12,2.7,gold,x,-.62,0);
      }
      if(level===2){
        for(let i=0;i<6;i++)box(.095,.33,.06,dark,-1.28+i*.19,-.18,.76);
        for(const z of [-1.12,1.12])for(const x of [-1.55,0,1.55]){
          box(.11,.35,.11,steel,x,-.48,z);box(.15,.06,.15,gold,x,-.28,z);
        }
        for(const z of [-.65,.65]){tube(.12,.22,gold,.8,.93,z);box(.2,.14,.12,lamp,1.17,.23,z+.15);}
      }
      this.scene.add(group);return group;
    });
    this.counts=this.levels.map(triangleCount);
    this.scene.add(new THREE.HemisphereLight('#d4e4ff','#263149',1.45));
    const key=new THREE.DirectionalLight('#ffdf9b',2.2);key.position.set(-4,7,5);this.scene.add(key);
    const fill=new THREE.DirectionalLight('#819eff',.65);fill.position.set(5,2,-4);this.scene.add(fill);
  }
  configure(width:number,height:number,zoom:number,azimuth:number,elevation:number){
    const safeZoom=Math.max(.125,Math.min(4,Number.isFinite(zoom)?zoom:1));
    const short=Math.max(1,Math.min(width,height)),half=3.1/safeZoom;
    this.detail=detailForPixels(short*3.8/(half*2),this.detail);
    this.levels.forEach((g,i)=>g.visible=i===this.detail);
    this.camera.left=-half*width/short;this.camera.right=-this.camera.left;
    this.camera.top=half*height/short;this.camera.bottom=-this.camera.top;
    this.camera.position.set(...cameraPosition(azimuth,elevation));this.camera.lookAt(0,0,0);this.camera.updateProjectionMatrix();
  }
  dispose(){
    for(const g of this.geometries)g.dispose();for(const m of this.materials)m.dispose();this.texture.dispose();this.scene.clear();
  }
}

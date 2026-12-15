/** Minimal self-contained GLB 2.0 generated for automated model-format acceptance. */
export function modelFixtureGlb():ArrayBuffer{
  const coordinates=new Float32Array([-.7,-.5,0,.7,-.5,0,0,.7,0]);
  const json={asset:{version:'2.0'},scene:0,scenes:[{nodes:[0]}],nodes:[{mesh:0}],
    meshes:[{primitives:[{attributes:{POSITION:0},material:0}]}],
    materials:[{pbrMetallicRoughness:{baseColorFactor:[1,.5,.1,1]},extensions:{KHR_materials_unlit:{}}}],
    extensionsUsed:['KHR_materials_unlit'],
    buffers:[{byteLength:coordinates.byteLength}],bufferViews:[{buffer:0,byteOffset:0,byteLength:coordinates.byteLength,target:34962}],
    accessors:[{bufferView:0,componentType:5126,count:3,type:'VEC3',min:[-.7,-.5,0],max:[.7,.7,0]}]};
  const bytes=new TextEncoder().encode(JSON.stringify(json)),jsonSize=Math.ceil(bytes.length/4)*4,binSize=coordinates.byteLength;
  const data=new ArrayBuffer(12+8+jsonSize+8+binSize),view=new DataView(data),out=new Uint8Array(data);
  view.setUint32(0,0x46546c67,true);view.setUint32(4,2,true);view.setUint32(8,data.byteLength,true);
  view.setUint32(12,jsonSize,true);view.setUint32(16,0x4e4f534a,true);
  out.fill(32,20,20+jsonSize);out.set(bytes,20);
  const offset=20+jsonSize;view.setUint32(offset,binSize,true);view.setUint32(offset+4,0x004e4942,true);
  for(let i=0;i<coordinates.length;i++)view.setFloat32(offset+8+i*4,coordinates[i],true);
  return data;
}

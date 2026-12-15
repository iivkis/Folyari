import { invoke } from '@tauri-apps/api/core';
export type Point = [number,number];
export interface View { width:number; height:number; x:number; y:number; zoom:number; azimuth:number; elevation:number; }
export interface Body { id:number; name:string; kind:string; position:[number,number,number]; screen:Point; depth:number; radius:number; screenRadius:number; orbit:number; period:number; }
export interface Frame { width:number; height:number; seconds:number; paused:boolean; speed:number; rustUpdateMs:number; rustProjectionMs:number; bodies:Body[]; orbits:Point[][]; grid:[Point,Point][]; }
export type Control = 'pause'|'slower'|'faster';
export function readAtlas(view:View):Promise<Frame> { return invoke('atlas_snapshot',{view}); }
export function controlAtlas(action:Control):Promise<void> { return invoke('atlas_control',{action}); }

use folyari::{atlas::{Snapshot,View},session::DemoSession};
use serde::{Deserialize,Serialize};
use std::time::Instant;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewRequest {
    width:u32,height:u32,x:f64,y:f64,zoom:f64,azimuth:f64,elevation:f64,
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct BodyDto {
    id:usize,name:&'static str,kind:&'static str,position:[f64;3],screen:[f64;2],
    depth:f64,radius:f64,screen_radius:f64,orbit:f64,period:f64,
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub struct FrameDto {
    width:u32,height:u32,seconds:f64,paused:bool,speed:f64,
    rust_update_ms:f64,rust_projection_ms:f64,
    bodies:Vec<BodyDto>,orbits:Vec<Vec<[f64;2]>>,grid:Vec<[[f64;2];2]>,
}
impl From<Snapshot> for FrameDto {
    fn from(s:Snapshot)->Self {
        Self{width:s.width,height:s.height,seconds:s.seconds,paused:s.paused,speed:s.speed,rust_update_ms:0.0,rust_projection_ms:0.0,
            bodies:s.bodies.into_iter().map(|b|BodyDto{id:b.id,name:b.name,kind:b.kind,
                position:[b.position.x,b.position.y,b.position.z],screen:[b.screen.x,b.screen.y],
                depth:b.depth,radius:b.radius,screen_radius:b.screen_radius,orbit:b.orbit,period:b.period}).collect(),
            orbits:s.orbits.into_iter().map(|path|path.into_iter().map(|p|[p.x,p.y]).collect()).collect(),
            grid:s.grid.into_iter().map(|[a,b]|[[a.x,a.y],[b.x,b.y]]).collect()}
    }
}
pub fn snapshot(session:&mut (DemoSession,Instant),request:ViewRequest)->Result<FrameDto,&'static str>{
    let now=Instant::now();
    let delta=now.duration_since(session.1);
    let atlas=session.0.atlas_mut().ok_or("Session required")?;
    let begin=Instant::now();
    atlas.advance(delta);
    session.1=now;
    let update_ms=begin.elapsed().as_secs_f64()*1000.0;
    let begin=Instant::now();
    let mut frame=FrameDto::from(atlas.snapshot(View{width:request.width,height:request.height,x:request.x,y:request.y,zoom:request.zoom,
        azimuth:request.azimuth,elevation:request.elevation}).ok_or("Invalid viewport")?);
    frame.rust_update_ms=update_ms;
    frame.rust_projection_ms=begin.elapsed().as_secs_f64()*1000.0;
    Ok(frame)
}
pub fn control(session:&mut (DemoSession,Instant),action:&str)->Result<(),&'static str>{
    let now=Instant::now();
    let delta=now.duration_since(session.1);
    let atlas=session.0.atlas_mut().ok_or("Session required")?;
    atlas.advance(delta);
    session.1=now;
    if atlas.control(action){Ok(())}else{Err("Invalid Atlas control")}
}

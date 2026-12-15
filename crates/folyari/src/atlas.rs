//! Local simulation and bounded spatial projection snapshots.
use crate::world::BODIES;
use engine::{camera::Camera,geometry::{Point,Vec3},time::Clock};
use std::time::Duration;

#[derive(Clone,Copy)]
pub struct View {
    pub width:u32,pub height:u32,pub x:f64,pub y:f64,pub zoom:f64,pub azimuth:f64,pub elevation:f64,
}
impl View {
    fn camera(self)->Option<Camera>{
        if ![self.x,self.y].iter().all(|v|v.is_finite()&&v.abs()<=1000.0)
            ||!(-360.0..=360.0).contains(&self.azimuth)||!(15.0..=80.0).contains(&self.elevation){return None;}
        Camera::new(Vec3::new(self.x,self.y,0.0),[self.azimuth.to_radians(),self.elevation.to_radians()],
            self.zoom,9.0,[self.width,self.height])
    }
}
pub struct BodyView{
    pub id:usize,pub name:&'static str,pub kind:&'static str,pub position:Vec3,pub screen:Point,
    pub depth:f64,pub radius:f64,pub screen_radius:f64,pub orbit:f64,pub period:f64,
}
pub struct Snapshot{
    pub width:u32,pub height:u32,pub seconds:f64,pub paused:bool,pub speed:f64,
    pub bodies:Vec<BodyView>,pub orbits:Vec<Vec<Point>>,pub grid:Vec<[Point;2]>,
}
#[derive(Default)]
pub struct Atlas{clock:Clock}
impl Atlas{
    pub fn advance(&mut self,delta:Duration){self.clock.advance(delta);}
    pub fn control(&mut self,action:&str)->bool{
        match action{
            "pause"=>self.clock.toggle_pause(),
            "slower"=>self.clock.set_speed(self.clock.speed()*0.5),
            "faster"=>self.clock.set_speed(self.clock.speed()*2.0),
            _=>return false,
        }
        true
    }
    pub fn snapshot(&self,view:View)->Option<Snapshot>{
        let c=view.camera()?;
        let seconds=self.clock.simulated_seconds();
        let mut bodies=Vec::with_capacity(BODIES.len());
        let mut orbits=Vec::with_capacity(BODIES.len());
        for (id,body) in BODIES.iter().copied().enumerate(){
            let position=body.position(seconds);
            let p=c.project(position)?;
            bodies.push(BodyView{id,name:body.name,kind:body.kind,position,screen:p.screen,depth:p.depth,
                radius:body.radius,screen_radius:body.radius*c.scale(),orbit:body.orbit,period:body.period});
            let mut path=Vec::with_capacity(97);
            for i in 0..=96{
                let angle=f64::from(i)*std::f64::consts::TAU/96.0;
                path.push(c.project(Vec3::new(body.orbit*angle.cos(),body.orbit*angle.sin(),0.0))?.screen);
            }
            orbits.push(path);
        }
        bodies.sort_by(|a,b|a.depth.total_cmp(&b.depth).then(a.id.cmp(&b.id)));
        let mut grid=Vec::with_capacity(22);
        for i in -5..=5{
            let p=f64::from(i)*2.0;
            for (a,b) in [(Vec3::new(p,-10.0,0.0),Vec3::new(p,10.0,0.0)),
                (Vec3::new(-10.0,p,0.0),Vec3::new(10.0,p,0.0))]{
                grid.push([c.project(a)?.screen,c.project(b)?.screen]);
            }
        }
        Some(Snapshot{width:view.width,height:view.height,seconds,paused:self.clock.paused(),speed:self.clock.speed(),bodies,orbits,grid})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn view()->View{View{width:800,height:600,x:0.0,y:0.0,zoom:1.0,azimuth:35.0,elevation:50.0}}
    #[test]
    fn projection_does_not_change_model_or_time(){
        let mut atlas=Atlas::default();
        atlas.advance(Duration::from_secs(2));
        let a=atlas.snapshot(view()).unwrap();
        let b=atlas.snapshot(View{zoom:2.0,azimuth:75.0,width:900,..view()}).unwrap();
        assert_eq!(a.seconds,b.seconds);
        for body in &a.bodies{
            assert_eq!(body.position,b.bodies.iter().find(|p|p.id==body.id).unwrap().position);
        }
        assert_eq!(a.orbits.len(),3);
        assert!(a.orbits.iter().all(|p|p.len()==97));
        assert!(a.bodies.windows(2).all(|p|p[0].depth<=p[1].depth));
    }
    #[test]
    fn pause_and_speed_only_affect_future_local_time(){
        let mut atlas=Atlas::default();
        atlas.advance(Duration::from_secs(1));
        assert!(atlas.control("pause"));
        atlas.advance(Duration::from_secs(4));
        assert_eq!(atlas.snapshot(view()).unwrap().seconds,1.0);
        assert!(atlas.control("faster"));
        assert!(atlas.control("pause"));
        atlas.advance(Duration::from_secs(1));
        assert_eq!(atlas.snapshot(view()).unwrap().seconds,3.0);
        assert!(!atlas.control("rewind"));
        assert!(atlas.snapshot(View{x:f64::NAN,..view()}).is_none());
    }
}

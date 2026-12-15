//! Orthographic oblique camera: world XYZ to logical screen pixels and depth.
use crate::geometry::{Point,Vec3};

#[derive(Clone,Copy,Debug)]
pub struct Projected {
    pub screen: Point,
    /// Larger values are closer to the observer.
    pub depth: f64,
}
#[derive(Clone,Copy,Debug)]
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}
impl Ray {
    pub fn sphere_distance(self,center:Vec3,radius:f64)->Option<f64> {
        if !center.finite()||!radius.is_finite()||radius<=0.0{return None;}
        let offset=self.origin-center;
        let b=offset.dot(self.direction);
        let c=offset.dot(offset)-radius*radius;
        let d=b*b-c;
        if !d.is_finite()||d<0.0{return None;}
        let a=-b-d.sqrt();
        let b=-b+d.sqrt();
        if a>=0.0{Some(a)}else if b>=0.0{Some(b)}else{None}
    }
    pub fn plane_z(self,z:f64)->Option<Vec3>{
        if !z.is_finite()||self.direction.z.abs()<1e-12{return None;}
        let t=(z-self.origin.z)/self.direction.z;
        (t.is_finite()&&t>=0.0).then(||self.origin+self.direction*t)
    }
}
#[derive(Clone,Copy,Debug)]
pub struct Camera {
    target:Vec3,right:Vec3,up:Vec3,near:Vec3,width:f64,height:f64,scale:f64,
}
impl Camera {
    /// Angles in radians. The shorter viewport side spans twice half_extent at zoom 1.
    pub fn new(target:Vec3,angles:[f64;2],zoom:f64,half_extent:f64,size:[u32;2])->Option<Self>{
        let [azimuth,elevation]=angles;
        let [width,height]=size;
        if !target.finite()||![azimuth,elevation,zoom,half_extent].iter().all(|v|v.is_finite())
            ||!(0.125..=64.0).contains(&zoom)||!(0.001..=1.0e6).contains(&half_extent)
            ||!(0.05..=1.52).contains(&elevation)||!(2..=8192).contains(&width)||!(2..=8192).contains(&height){return None;}
        let (sa,ca)=azimuth.sin_cos();
        let (se,ce)=elevation.sin_cos();
        Some(Self{target,right:Vec3::new(ca,sa,0.0),up:Vec3::new(-sa*se,ca*se,ce),
            near:Vec3::new(sa*ce,-ca*ce,se),width:f64::from(width),height:f64::from(height),
            scale:f64::from(width.min(height))*zoom/(2.0*half_extent)})
    }
    pub fn scale(self)->f64{self.scale}
    /// Offscreen geometry can still be projected for clipping by the renderer.
    pub fn project(self,point:Vec3)->Option<Projected>{
        if !point.finite(){return None;}
        let p=point-self.target;
        let x=self.width*0.5+p.dot(self.right)*self.scale;
        let y=self.height*0.5-p.dot(self.up)*self.scale;
        let depth=p.dot(self.near);
        [x,y,depth].iter().all(|v|v.is_finite()).then_some(Projected{screen:Point::new(x,y),depth})
    }
    pub fn ray(self,screen:Point,near_distance:f64)->Option<Ray>{
        if !(0.0..=self.width).contains(&screen.x)||!(0.0..=self.height).contains(&screen.y)
            ||!near_distance.is_finite()||near_distance<=0.0{return None;}
        let x=(screen.x-self.width*0.5)/self.scale;
        let y=(self.height*0.5-screen.y)/self.scale;
        let origin=self.target+self.right*x+self.up*y+self.near*near_distance;
        origin.finite().then_some(Ray{origin,direction:self.near* -1.0})
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn camera(w:u32,h:u32,zoom:f64,target:Vec3)->Camera{
        Camera::new(target,[35_f64.to_radians(),50_f64.to_radians()],zoom,9.0,[w,h]).unwrap()
    }
    #[test]
    fn height_changes_projection_and_depth(){
        let c=camera(800,600,1.0,Vec3::default());
        let a=c.project(Vec3::new(1.0,2.0,0.0)).unwrap();
        let b=c.project(Vec3::new(1.0,2.0,3.0)).unwrap();
        assert!((a.screen.x-b.screen.x).abs()<1e-9);
        assert!(b.screen.y<a.screen.y&&b.depth>a.depth);
        assert!(c.project(Vec3::new(f64::NAN,0.0,0.0)).is_none());
    }
    #[test]
    fn ray_plane_round_trip_pan_zoom_resize(){
        let p=Vec3::new(1.0,2.0,0.0);
        for (w,h) in [(800,600),(300,900)]{
            let c=camera(w,h,2.0,Vec3::new(1.0,1.0,0.0));
            let hit=c.ray(c.project(p).unwrap().screen,100.0).unwrap().plane_z(0.0).unwrap();
            assert!((hit-p).dot(hit-p)<1e-16);
            assert!(c.ray(Point::new(-1.0,0.0),100.0).is_none());
        }
    }
    #[test]
    fn overlapping_nonplanar_spheres_have_distinct_depth(){
        let c=camera(800,600,1.0,Vec3::default());
        let ray=c.ray(Point::new(400.0,300.0),100.0).unwrap();
        let near=ray.origin+ray.direction*95.0;
        let far=ray.origin+ray.direction*105.0;
        let a=c.project(near).unwrap();
        let b=c.project(far).unwrap();
        assert!((a.screen.x-b.screen.x).abs()<1e-9&&(a.screen.y-b.screen.y).abs()<1e-9);
        assert!(a.depth>b.depth&&ray.sphere_distance(near,1.0).unwrap()<ray.sphere_distance(far,1.0).unwrap());
    }
    #[test]
    fn zoom_and_invalid_camera(){
        assert_eq!(camera(800,600,2.0,Vec3::default()).scale(),2.0*camera(800,600,1.0,Vec3::default()).scale());
        assert!(Camera::new(Vec3::default(),[0.0,0.0],1.0,9.0,[800,600]).is_none());
        assert!(Camera::new(Vec3::default(),[0.0,0.5],1.0,9.0,[0,600]).is_none());
    }
}

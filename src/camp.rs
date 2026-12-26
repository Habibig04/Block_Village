use crate::gfx::*;
use crate::input::*;
use crate::sim::{Sfx,fwd,right,frange,BOOM,CLICK,HURT,HIT,HEAD,PICK};
use crate::{c,center,gold,rect,s,text,width};
use macroquad::prelude::*;
fn h(x:u32)->Color{c((x>>16) as u8,(x>>8) as u8,x as u8,255)}
fn glow(x:u32)->Color{let mut k=h(x);k.a=0.99;k}
fn hash(n:i32)->f32{((n as f32*91.7).sin()*43758.55).rem_euclid(1.)}
const COLE:Look=Look{cloth:0x55583f,vest:0x35382a,skin:0xc99873,hair:0x3b3f30,helmet:true};
const MAYA:Look=Look{cloth:0x4a5560,vest:0x2a2f36,skin:0xb98262,hair:0x1c130f,helmet:false};
const BULL:Look=Look{cloth:0x5d5338,vest:0x3a3324,skin:0x6d4632,hair:0x14100e,helmet:false};
const SHAW:Look=Look{cloth:0x2f3b2c,vest:0x26301f,skin:0xc9a083,hair:0x9a9a96,helmet:false};
const SARAH:Look=Look{cloth:0x8a4f5a,vest:0x9d6068,skin:0xd4a482,hair:0x7a4a26,helmet:false};
const LILY:Look=Look{cloth:0xe2b23c,vest:0x3f8fae,skin:0xdcab88,hair:0x8a5228,helmet:false};
const FOE:Look=Look{cloth:0x5f6166,vest:0x3c3d42,skin:0xc59a7c,hair:0x2e3034,helmet:true};
type Lines=&'static[(&'static str,&'static str)];
const OPEN:Lines=&[("","A burning village. Dorovka."),("OKAFOR","Mercer! You taking a nap? Get up!"),("MAYA","Sniper, church tower! Stay low or you're going home in a box!"),("COLE","I'm not going home in a box. I promised.")];
const PAST:Lines=&[("","Six weeks earlier."),("LILY","Daddy, pancakes! You promised. Three of them.")];
const MARS:Lines=&[("LILY","Daddy, when I'm big I'm going to Mars. Will you come?"),("COLE","Somebody has to carry your bags."),("","She gives him a tiny toy astronaut."),("","KNOCK. KNOCK. KNOCK.")];
const SHAWL:Lines=&[("SHAW","A village went silent. Two hundred people. Your old scout is the only one who sent a message, and he asked for you."),("COLE","I'm done, Colonel. I gave you twelve years."),("SHAW","This isn't a request. You've been recalled. If that weapon spreads, there's no kitchen to come home to."),("SARAH","Don't promise me you'll be a hero. Promise me you'll come back."),("COLE","I'll come back.")];
const MEET:Lines=&[("MAYA","So you're the legend. I expected taller."),("COLE","I expected quieter.")];
const BRIEF:Lines=&[("","Mission briefing. A ruined school."),("MAYA","Russia's official army denies it. General Dragunov has gone off on his own, and this is what he's guarding."),("SHAW","Find where it's made. Bring me proof. Don't open anything.")];
const TANKS:Lines=&[("","Enemy tanks roll over the hill."),("OKAFOR","Good news. I brought one of ours.")];
struct Foe{p:Vec3,hp:f32,cd:f32,yaw:f32,walk:f32,go:f32,dead:f32,flash:f32,kind:u8,seen:f32}
#[derive(Clone,Copy,PartialEq)]enum Mode{Pick,Talk,Play,Pause,Dead,Done}
pub struct Camp{mode:Mode,sec:usize,step:u8,t:f32,st:f32,sel:usize,lines:Lines,li:usize,lt:f32,after:u8,home:bool,mesh:Vec<Gm>,walls:Vec<(Vec3,Vec3)>,p:Vec3,vy:f32,yaw:f32,pitch:f32,hp:f32,crouch:f32,crouched:bool,bob:f32,safe:f32,gun:usize,mag:[i32;2],res:[i32;2],cd:f32,reload:f32,ads:f32,kick:f32,nades:i32,nade_t:f32,nade:Vec<(Vec3,Vec3,f32)>,foes:Vec<Foe>,trc:Vec<(Vec3,Vec3,f32)>,fx:Vec<(Vec3,Vec3,f32,f32,u32)>,maya:f32,mouse:Vec2,hurt:f32,flash:f32,hit:f32,msg:(String,f32),secret:bool,cakes:u8,pan:f32,sprint:bool,save:std::path::PathBuf}
fn ray_box(o:Vec3,d:Vec3,lo:Vec3,hi:Vec3)->Option<f32>{let(a,b)=((lo-o)/d,(hi-o)/d);let(n,f)=(a.min(b).max_element(),a.max(b).min_element());(f>=n.max(0.)).then_some(n.max(0.))}
struct Build<'a>{g:&'a Gfx,v:Vec<Vt>,out:Vec<Gm>,walls:Vec<(Vec3,Vec3)>}
impl<'a> Build<'a>{
fn put(&mut self,shape:usize,p:Vec3,size:Vec3,ry:f32,col:u32){self.g.add(&mut self.v,shape,Mat4::from_translation(p)*Mat4::from_rotation_y(ry)*Mat4::from_scale(size),h(col));if self.v.len()>40000{self.cut()}}
fn cut(&mut self){if !self.v.is_empty(){self.out.push(self.g.bake(&self.v));self.v.clear();}}
fn solid(&mut self,x:f32,y:f32,z:f32,w:f32,hh:f32,l:f32,col:u32){self.put(BOX,vec3(x,y+hh/2.,z),vec3(w,hh,l),0.,col);self.walls.push((vec3(x-w/2.,y,z-l/2.),vec3(x+w/2.,y+hh,z+l/2.)));}
fn deco(&mut self,x:f32,y:f32,z:f32,w:f32,hh:f32,l:f32,col:u32){self.put(BOX,vec3(x,y+hh/2.,z),vec3(w,hh,l),0.,col)}
fn house(&mut self,x:f32,z:f32,wall:u32,roof:u32,side:f32,burnt:bool){let(w,l,t)=(7.,8.,0.3);
self.solid(x-side*(w/2.),0.,z,t,3.2,l,wall);for s_ in[-1.,1.]{self.solid(x,0.,z+s_*l/2.,w,3.2,t,wall);self.solid(x+side*(w/2.),0.,z+s_*2.6,t,3.2,2.8,wall);}
self.deco(x+side*(w/2.),2.3,z,t,0.9,2.4,wall);self.deco(x,0.,z,w,0.04,l,0x5b4a3a);
for s_ in[-1.,1.]{self.deco(x+side*(w/2.+0.17),1.2,z+s_*2.7,0.05,1.0,1.1,0x232a30);self.deco(x+side*(w/2.+0.2),1.66,z+s_*2.7,0.04,0.07,1.2,0xcfc4ae);self.deco(x+side*(w/2.+0.2),1.14,z+s_*2.7,0.14,0.09,1.35,0xcfc4ae);}
self.deco(x,3.2,z,w+0.3,0.15,l+0.3,0x4a3b30);if burnt{for k in 0..7{self.put(BOX,vec3(x,4.3-((k as f32-3.).abs()*0.28),z-l/2.+k as f32*l/6.),vec3(w*0.9,0.16,0.18),0.,0x1d1a18)}}else{self.put(ROOF,vec3(x,4.45,z),vec3(w+0.9,2.3,l+0.7),0.,roof);self.deco(x-side*1.6,4.,z-2.,0.6,1.9,0.6,0x6e4638);}}
fn tree(&mut self,x:f32,z:f32,k:i32){let hh=2.2+hash(k)*1.8;self.put(TAPER,vec3(x,hh/2.,z),vec3(0.42,hh,0.42),0.,0x3d3128);self.walls.push((vec3(x-0.2,0.,z-0.2),vec3(x+0.2,hh,z+0.2)));
if k%3==0{for j in 0..5{let a=j as f32*1.35;self.g.add(&mut self.v,TAPER,Mat4::from_translation(vec3(x+a.cos()*0.45,hh+0.35,z+a.sin()*0.45))*Mat4::from_rotation_y(-a)*Mat4::from_rotation_z(-0.8)*Mat4::from_scale(vec3(0.13,1.3,0.13)),h(0x332821));}}
else{for j in 0..5{let a=j as f32*1.26;let r=if j==0{0.}else{0.75};self.put(BALL,vec3(x+a.cos()*r,hh+0.5+hash(k+j)*0.9,z+a.sin()*r),Vec3::splat(1.5+hash(k*3+j)),0.,[0x56603a,0x6a6233,0x7a5a30][(k as usize+j as usize/2)%3]);}}}
fn car(&mut self,x:f32,z:f32,ry:f32,col:u32){let m=Mat4::from_translation(vec3(x,0.,z))*Mat4::from_rotation_y(ry);let g=self.g;let v=&mut self.v;let mut b=|s:usize,p:Vec3,z:Vec3,q:u32|g.add(v,s,m*Mat4::from_translation(p)*Mat4::from_scale(z),h(q));
b(BOX,vec3(0.,0.75,0.),vec3(1.9,0.6,3.9),col);b(TAPER,vec3(0.,1.35,0.25),vec3(2.1,0.65,2.6),col);b(BOX,vec3(0.,1.36,0.25),vec3(1.62,0.42,1.7),0x1c252b);
for x in[-0.95,0.95]{for z in[-1.3,1.3]{g.add(v,TUBE,m*Mat4::from_translation(vec3(x,0.42,z))*Mat4::from_rotation_z(1.5708)*Mat4::from_scale(vec3(0.84,0.34,0.84)),h(0x17171a));g.add(v,TUBE,m*Mat4::from_translation(vec3(x*1.19,0.42,z))*Mat4::from_rotation_z(1.5708)*Mat4::from_scale(vec3(0.36,0.04,0.36)),h(0x6d7075));}}
let e=vec3(ry.cos().abs()*0.95+ry.sin().abs()*1.95,0.,ry.sin().abs()*0.95+ry.cos().abs()*1.95);self.walls.push((vec3(x,0.,z)-e,vec3(x,1.3,z)+e));}
fn bags(&mut self,x:f32,z:f32,n:i32){for r in 0..3{for k in 0..n-r%2{self.put(BALL,vec3(x-(n-1) as f32*0.31+k as f32*0.62+(r%2) as f32*0.31,0.18+r as f32*0.3,z),vec3(0.72,0.34,0.5),hash(k+r*9)*0.3,0x9a8a64)}}self.walls.push((vec3(x-n as f32*0.32,0.,z-0.25),vec3(x+n as f32*0.32,1.0,z+0.25)));}
}
fn town(g:&Gfx)->(Vec<Gm>,Vec<(Vec3,Vec3)>){let mut b=Build{g,v:vec![],out:vec![],walls:vec![]};
for i in -12..12{for k in 0..52{let(x,z)=(i as f32*4.+2.,18.-k as f32*4.);let n=hash(i*57+k);let col=if x.abs()<6.{[0x6a5d4c,0x665948,0x706251][(n*3.) as usize]}else{[0x6b6440,0x625d3a,0x736a46][(n*3.) as usize]};b.deco(x,-0.3,z,4.,0.3,4.,col);}}
for k in 0..260{let(x,z)=(hash(k)*13.-6.5,16.-hash(k+999)*190.);b.put(BALL,vec3(x,0.02,z),vec3(0.1+hash(k*3)*0.3,0.08,0.12+hash(k*5)*0.3),k as f32,0x55504a);}
for k in 0..6{let z=-9.-k as f32*9.5;if k!=5{b.house(-12.,z-4.,[0xc2b196,0xa99a86,0xb9a27c][k%3],0x7d3f30,1.,k%2==1);}b.house(12.,z,[0xaaa08e,0xc7b79b,0x9d8f7d][k%3],0x5d4038,-1.,k%3==0);}
for(x,z)in[(-12.,2.),(12.,4.),(-13.,-66.),(13.,-70.),(14.,-132.),(-14.,-134.)]{b.house(x,z,0xa89880,0x6b3a2e,if x<0.{1.}else{-1.},false);}
for k in 0..90{let side=if k%2==0{-1.}else{1.};b.tree(side*(19.+hash(k)*16.),14.-hash(k+55)*180.,k);}
for k in 0..30{let side=if k%2==0{-1.}else{1.};b.solid(side*17.5,0.,12.-(k/2) as f32*12.,0.25,1.6,11.8,0x5b4c3c);}
for k in -8..9{if k==0{}b.solid(k as f32*2.2,0.,17.,2.2,3.,0.6,0x6f6a62);b.solid(k as f32*2.2,0.,-171.,2.2,3.,0.6,0x6f6a62);}
for x in[-18.,18.]{b.walls.push((vec3(x-0.5,0.,-172.),vec3(x+0.5,9.,18.)));}
b.put(BOX,vec3(4.1,1.0,3.4),vec3(2.2,1.7,3.4),0.5,0x4a5038);b.put(BOX,vec3(2.8,0.85,1.0),vec3(2.0,1.5,1.5),0.5,0x3f452f);for k in 0..4{b.g.add(&mut b.v,TUBE,Mat4::from_translation(vec3(4.9+(k%2) as f32*0.5,1.95,2.+(k/2) as f32*2.6))*Mat4::from_rotation_z(0.3)*Mat4::from_scale(vec3(1.0,0.4,1.0)),h(0x17171a));}b.walls.push((vec3(2.8,0.,0.6),vec3(5.8,1.8,4.6)));
for k in 0..11{let x=-3.+k as f32*0.6;for r in 0..3{b.put(BALL,vec3(x+(r%2) as f32*0.25,0.2+r as f32*0.36,-8.),vec3(0.75,0.46,0.6),hash(k*7+r)*2.,[0x8b857a,0x7a746a,0x979085][((k+r)%3) as usize]);}}b.walls.push((vec3(-3.2,0.,-8.3),vec3(3.3,1.15,-7.7)));
b.car(-4.,-17.,0.4,0x74352c);b.car(4.5,-29.,-0.2,0x3d5566);b.car(-3.,-41.,1.6,0x77705c);b.bags(3.,-21.,4);b.bags(-3.5,-33.,4);b.bags(2.,-44.,5);
for k in 0..22{let(x,z)=(-5.5+(k%5) as f32*2.6+hash(k)*0.7,-52.-(k/5) as f32*2.9);if x>2.4&&x<5.6{continue}b.solid(x,0.,z,0.8,1.15,0.25,0x8f8d86);b.put(TUBE,vec3(x,1.15,z),vec3(0.8,0.24,0.8),0.,0x8f8d86);}
b.solid(0.,0.,-68.,6.,5.,4.,0x8d8272);for x in[-2.8,0.,2.8]{b.solid(x,5.,-66.15,0.5,0.75,0.3,0x8d8272);}for x in[-2.85,2.85]{for z in[-66.4,-69.7]{b.deco(x,5.,z,0.3,2.6,0.3,0x5d5248);}}b.put(CONE,vec3(0.,8.4,-68.),vec3(8.,2.0,6.),0.,0x4d3a34);
for k in 0..14{b.solid(3.8,0.,-60.2-k as f32*0.45,1.6,(k+1) as f32*0.36,0.45,0x857b6c);}b.solid(3.8,0.,-67.75,1.6,5.04,2.9,0x857b6c);
b.solid(-13.,0.,-80.,8.,6.,10.,0x9b9080);b.put(ROOF,vec3(-13.,7.6,-80.),vec3(9.,3.2,11.),0.,0x55342c);b.solid(-13.,0.,-73.5,3.5,9.,3.,0x9b9080);b.put(CONE,vec3(-13.,11.5,-73.5),vec3(4.4,5.,4.),0.,0x4d3a34);b.deco(-13.,13.6,-73.5,0.15,1.4,0.15,0x222222);b.deco(-13.,14.3,-73.5,0.8,0.15,0.15,0x222222);
b.house(-8.,-88.,0xbfae92,0x6d3b2f,1.,false);b.house(8.,-101.,0xa8a090,0x52423c,-1.,true);b.house(-8.,-114.,0xb59c80,0x7d3f30,1.,false);
b.bags(0.,-124.,5);b.bags(-3.5,-112.,3);b.bags(3.5,-95.,3);b.car(3.,-117.,1.4,0x5a5f4a);b.bags(-4.,-131.,3);b.bags(4.,-131.,3);
for x in[-7.,7.]{b.solid(x,0.,-146.,11.6,6.,4.,0xb9a58a);}b.solid(0.,3.,-146.,2.4,3.,4.,0xb9a58a);b.deco(0.,0.,-147.,2.4,3.,0.2,0x5a3a26);b.put(ROOF,vec3(0.,7.2,-146.),vec3(5.,2.6,27.),1.5708,0x6b3a2e);for k in 0..10{let x=-11.4+k as f32*2.5+if k>4{0.3}else{0.};for y in[1.,3.8]{if x.abs()>2.{b.deco(x,y,-143.96,1.2,1.3,0.08,0x26303a);b.deco(x,y+0.62,-143.9,1.3,0.08,0.06,0xd8ccb4);}}}
for k in 0..150{let a=k as f32*0.19;let r=150.+hash(k)*40.;b.put(CONE,vec3(a.sin()*r,4.+hash(k*7)*8.,-75.+a.cos()*r),vec3(30.,12.+hash(k*3)*20.,30.),0.,0x4a4a46);}
b.cut();(b.out,b.walls)}
fn house_map(g:&Gfx)->(Vec<Gm>,Vec<(Vec3,Vec3)>){let mut b=Build{g,v:vec![],out:vec![],walls:vec![]};
for k in 0..20{b.deco(-4.75+k as f32*0.5,-0.2,0.,0.49,0.2,8.,[0x9a6e48,0x8d633f,0xa4774f][k%3]);}
for x in[-5.15,5.15]{b.solid(x,0.,0.,0.3,3.2,8.6,0xe0c9a2);}for z in[-4.15,4.15]{b.solid(0.,0.,z,10.,3.2,0.3,0xd9bd96);}b.deco(0.,3.2,0.,10.4,0.2,8.4,0xeee2cc);
for x in[-2.5,2.5]{b.deco(x,1.2,-3.98,1.7,1.3,0.05,0x9fd0e8);b.deco(x,1.82,-3.94,1.8,0.07,0.04,0xf4eee0);b.deco(x,1.2,-3.94,0.07,1.3,0.04,0xf4eee0);for s_ in[-1.,1.]{b.put(TUBE,vec3(x+s_*1.05,1.75,-3.88),vec3(0.35,1.7,0.2),0.,0xb8523c);}}
b.solid(-4.4,0.,-2.,1.1,0.95,3.4,0x6f8f8a);b.deco(-4.4,0.95,-2.,1.2,0.07,3.5,0xd8d2c4);b.deco(-4.4,1.02,-2.6,0.8,0.02,0.8,0x222222);for k in 0..3{b.deco(-3.83,0.55,-3.2+k as f32*1.1,0.04,0.06,0.45,0xd8b35a);}
b.put(TUBE,vec3(-4.4,1.07,-2.6),vec3(0.55,0.07,0.55),0.,0x34363a);b.deco(-4.,1.05,-2.6,0.45,0.04,0.08,0x2a2a2e);
b.solid(0.6,0.,0.2,1.8,0.78,1.1,0x7a5233);for x in[-0.5,1.7]{b.solid(x,0.,0.2,0.5,0.45,0.5,0x684428);b.deco(x+if x<0.{-0.22}else{0.22},0.45,0.2,0.07,0.6,0.5,0x684428);}b.put(TUBE,vec3(0.2,0.8,0.2),vec3(0.4,0.03,0.4),0.,0xf2eee4);
b.solid(3.9,0.,2.7,2.2,0.5,2.4,0x6b4a36);b.deco(3.9,0.5,2.6,2.1,0.2,2.0,0x4a78b0);b.put(BALL,vec3(3.9,0.75,3.55),vec3(1.0,0.22,0.55),0.,0xf4f0e8);b.deco(3.9,0.,3.92,2.3,1.1,0.12,0x6b4a36);
b.deco(-1.,0.,3.96,1.2,2.3,0.06,0x7b4a2c);b.put(BALL,vec3(-0.6,1.1,3.9),Vec3::splat(0.1),0.,0xd8b35a);
b.deco(0.,0.001,1.2,3.6,0.012,2.4,0x9c4238);b.solid(3.9,0.,-3.4,1.8,0.8,0.8,0x8a5f3c);b.put(TUBE,vec3(3.9,1.05,-3.4),vec3(0.18,0.5,0.18),0.,0x4a6a7a);b.put(BALL,vec3(3.9,1.45,-3.4),vec3(0.55,0.35,0.55),0.,0xf0d890);
for k in 0..9{b.put(BALL,vec3(hash(k)*8.-4.,1.5+hash(k+4),-3.99),vec3(0.3,0.38,0.02),0.,[0xd8704a,0x5a9a6a,0xe0b84a][k as usize%3]);}
b.cut();(b.out,b.walls)}
impl Camp{
pub fn new(g:&Gfx,save:std::path::PathBuf)->Camp{let(mesh,walls)=town(g);let mut q=Camp{mode:Mode::Pick,sec:0,step:0,t:0.,st:0.,sel:0,lines:&[],li:0,lt:0.,after:0,home:false,mesh,walls,p:vec3(0.,0.,2.),vy:0.,yaw:0.,pitch:0.,hp:100.,crouch:0.,crouched:false,bob:0.,safe:0.,gun:0,mag:[30,12],res:[120,48],cd:0.,reload:0.,ads:0.,kick:0.,nades:2,nade_t:0.,nade:vec![],foes:vec![],trc:vec![],fx:vec![],maya:100.,mouse:Vec2::ZERO,hurt:0.,flash:0.,hit:0.,msg:(String::new(),0.),secret:false,cakes:0,pan:0.,sprint:false,save};
q.sec=std::fs::read_to_string(&q.save).ok().and_then(|x|x.trim().parse().ok()).unwrap_or(0).min(6);q}
fn cursor(&mut self,m:Mode){self.mode=m;let g=m==Mode::Play||m==Mode::Talk;set_cursor_grab(g);show_mouse(!g);self.mouse=mouse_position().into();}
fn say(&mut self,l:Lines,after:u8){self.lines=l;self.li=0;self.lt=0.;self.after=after;self.cursor(Mode::Talk)}
fn foe(&mut self,x:f32,y:f32,z:f32,kind:u8){self.foes.push(Foe{p:vec3(x,y,z),hp:if kind==2{9999.}else{100.},cd:frange(1.,2.5),yaw:3.14,walk:0.,go:0.,dead:0.,flash:0.,kind,seen:0.});}
fn start(&mut self,g:&Gfx,sec:usize){let home=sec==2;if home!=self.home{let(m,w)=if home{house_map(g)}else{town(g)};self.mesh=m;self.walls=w;self.home=home;}
self.sec=sec;self.step=0;self.st=0.;self.hp=100.;self.maya=100.;self.foes.clear();self.nade.clear();self.fx.clear();self.trc.clear();self.mag=[30,12];self.res=[150,60];self.nades=2;self.reload=0.;self.gun=0;self.crouched=false;self.vy=0.;self.pitch=0.;self.yaw=0.;self.cakes=0;self.pan=0.;self.nade_t=0.;
if sec<7{if let Some(d)=self.save.parent(){let _=std::fs::create_dir_all(d);}let _=std::fs::write(&self.save,sec.to_string());}
self.p=[vec3(-0.5,0.,2.),vec3(0.,0.,-7.),vec3(0.,0.,1.8),vec3(-1.,0.,-47.),vec3(0.,0.,-76.),vec3(0.,0.,-130.),vec3(0.,0.,-134.),vec3(0.,0.,-134.)][sec];
match sec{0=>{self.crouched=true;self.cursor(Mode::Play)}
1=>{for(x,z)in[(-3.,-19.),(4.,-23.),(-4.5,-31.),(2.,-31.),(5.,-38.),(-3.,-44.),(3.,-47.),(-1.,-49.)]{self.foe(x,0.,z,0)}self.cursor(Mode::Play)}
2=>{self.yaw=-0.8;self.say(PAST,0)}
3=>{self.foe(0.,5.,-66.6,1);self.say(MEET,0)}
4=>{for(x,z)in[(-9.,-86.),(-7.,-90.),(9.,-99.),(7.,-103.),(-9.,-112.),(-7.,-116.)]{self.foe(x,0.,z,0)}self.foe(0.,0.,-125.2,2);self.cursor(Mode::Play)}
5=>{self.yaw=3.14159;self.cursor(Mode::Play)}
_=>{self.say(BRIEF,1)}}}
fn blocked(&self,p:Vec3,r:f32)->bool{self.walls.iter().any(|w|w.1.y>p.y+0.5&&w.0.y<p.y+1.6&&p.x>w.0.x-r&&p.x<w.1.x+r&&p.z>w.0.z-r&&p.z<w.1.z+r)}
fn floor(&self,p:Vec3)->f32{self.walls.iter().filter(|w|w.1.y<=p.y+0.5&&p.x>w.0.x-0.3&&p.x<w.1.x+0.3&&p.z>w.0.z-0.3&&p.z<w.1.z+0.3).map(|w|w.1.y).fold(0.,f32::max)}
fn mv(&self,p:&mut Vec3,d:Vec3){for a in[0,2]{let mut q=*p;q[a]+=d[a];if !self.blocked(q,0.32){*p=q;p.y=p.y.max(self.floor(*p));}}}
fn ray(&self,o:Vec3,d:Vec3,max:f32)->f32{let d=d+Vec3::splat(1e-6);self.walls.iter().filter_map(|w|ray_box(o,d,w.0,w.1)).fold(max,f32::min)}
fn sees(&self,a:Vec3,b:Vec3)->bool{let d=b-a;let l=d.length();self.ray(a,d/l,l)>l-0.1}
fn eye(&self)->Vec3{self.p+vec3(0.,1.66-self.crouch*0.72,0.)}
fn harm(&mut self,d:f32,s:&Sfx){self.hp-=d;self.hurt=0.5;self.safe=0.;s.play(HURT,0.8);}
fn burst(&mut self,p:Vec3,n:i32,col:u32,sp:f32){for _ in 0..n{if self.fx.len()<600{self.fx.push((p,vec3(frange(-1.,1.),frange(-0.2,1.4),frange(-1.,1.))*sp,frange(0.25,0.9),frange(0.05,0.16),col))}}}
fn explode(&mut self,p:Vec3,s:&Sfx){s.play(BOOM,(1.-p.distance(self.p)/60.).max(0.2));self.burst(p,30,0xffa030,7.);self.burst(p,25,0x4a4440,4.);let mut n=0;for f in &mut self.foes{if f.dead==0.&&f.kind!=1&&f.p.distance(p)<5.5{f.hp=0.;f.dead=0.001;n+=1}}if n>0{self.hit=0.2}let d=self.p.distance(p);if d<5.&&self.sees(p+Vec3::Y*0.5,self.eye()){self.harm(60.*(1.-d/5.),s)}}
fn interact(&mut self,pad:&Pad)->bool{is_key_pressed(KeyCode::E)||pad.hit(X)}
fn near(&self,x:f32,z:f32,r:f32)->bool{vec2(self.p.x-x,self.p.z-z).length()<r}
fn play(&mut self,g:&Gfx,dt:f32,pad:&Pad,sfx:&Sfx,sens:(f32,f32)){
self.st+=dt;self.safe+=dt;self.msg.1-=dt;
let now:Vec2=mouse_position().into();let md=now-self.mouse;self.mouse=now;let z=1.-self.ads*0.4;
self.yaw+=(md.x*0.0022*sens.0+pad.r.x*pad.r.length()*3.*sens.1*dt)*z;self.pitch=(self.pitch+(-md.y*0.0022*sens.0+pad.r.y*pad.r.length()*2.2*sens.1*dt)*z).clamp(-1.3,1.3);
let k=|x|is_key_down(x);let ax=|a,b|(k(a) as i32-k(b) as i32) as f32;
if is_key_pressed(KeyCode::C)||is_key_pressed(KeyCode::LeftControl)||pad.hit(B){self.crouched^=true}self.crouch+=((self.crouched as i32 as f32)-self.crouch)*(10.*dt).min(1.);
if pad.hit(L3){self.sprint=true}if pad.l.y<0.3{self.sprint=false}
let w=(vec2(ax(KeyCode::D,KeyCode::A),ax(KeyCode::W,KeyCode::S))+pad.l).clamp_length_max(1.);let run=(k(KeyCode::LeftShift)||self.sprint)&&!self.crouched&&w.y>0.;
let spd=if self.crouched{2.2}else if run{6.6}else{4.2}*(1.-self.ads*0.45);let f=vec3(self.yaw.sin(),0.,-self.yaw.cos());let d=(f*w.y+right(self.yaw)*w.x)*spd*dt;let mut p=self.p;self.mv(&mut p,d);self.p=p;
self.vy-=20.*dt;let ny=self.p.y+self.vy*dt;let fl=self.floor(self.p);if ny<=fl{self.p.y=fl;self.vy=0.;if (is_key_pressed(KeyCode::Space)||pad.hit(A))&&!self.crouched{self.vy=5.6}}else{self.p.y=ny}
self.bob+=d.length()*2.2;
if self.safe>4.&&self.hp<100.{self.hp=(self.hp+22.*dt).min(100.)}
self.hurt-=dt;self.hit-=dt;self.flash-=dt;self.kick=(self.kick-dt*8.).max(0.);self.cd-=dt;
for t in &mut self.trc{t.2-=dt}self.trc.retain(|t|t.2>0.);for q in &mut self.fx{q.2-=dt;q.1.y-=7.*dt;q.0+=q.1*dt;if q.0.y<0.05{q.0.y=0.05;q.1*=0.5}}self.fx.retain(|q|q.2>0.);
let armed=self.sec!=2;
if armed{
let want=if is_key_pressed(KeyCode::Key1){Some(0)}else if is_key_pressed(KeyCode::Key2){Some(1)}else if pad.hit(Y|LB)||mouse_wheel().1!=0.{Some(self.gun^1)}else{None};if let Some(n)=want{if n!=self.gun{self.gun=n;self.reload=0.;self.cd=0.35;sfx.play(CLICK,1.)}}
let aim=(is_mouse_button_down(MouseButton::Right)||pad.held(LT))&&self.reload<=0.&&!run;self.ads+=((aim as i32 as f32)-self.ads)*(12.*dt).min(1.);
let n=self.gun;let cap=[30,12][n];
if self.reload>0.{self.reload-=dt;if self.reload<=0.{let t=(cap-self.mag[n]).min(self.res[n]);self.mag[n]+=t;self.res[n]-=t}}
let trig=if n==0{is_mouse_button_down(MouseButton::Left)||pad.held(RT)}else{is_mouse_button_pressed(MouseButton::Left)||pad.hit(RT)};
if (is_key_pressed(KeyCode::R)||pad.hit(X)&&!(self.sec==3&&self.near(0.,-66.6,2.2))||trig&&self.mag[n]==0)&&self.reload<=0.&&self.mag[n]<cap&&self.res[n]>0{self.reload=1.6;sfx.play(CLICK,1.)}
if trig&&self.cd<=0.&&self.reload<=0.&&self.mag[n]>0&&!run{self.mag[n]-=1;self.cd=[0.1,0.18][n];self.kick=1.;self.flash=0.05;sfx.play([0,3][n],0.8);
let sp=(1.-self.ads)*0.018+0.003;let dir=(fwd(self.yaw,self.pitch)+vec3(frange(-sp,sp),frange(-sp,sp),frange(-sp,sp))).normalize();let o=self.eye();let mut best=self.ray(o,dir,120.);let mut hit=None;
for(i,q)in self.foes.iter().enumerate(){if q.dead>0.{continue}for(r,lo,hi,hd)in[(0.17,1.55,1.9,true),(0.33,0.,1.55,false)]{if let Some(t)=ray_box(o,dir,q.p+vec3(-r,lo,-r),q.p+vec3(r,hi,r)){if t<best{best=t;hit=Some((i,hd))}}}}
let end=o+dir*best;self.trc.push((o+dir*1.2+right(self.yaw)*0.12-Vec3::Y*0.1,end,0.05));
if let Some((i,hd))=hit{let q=&mut self.foes[i];if q.kind==1{self.msg=("HE IS BEHIND COVER. GET CLOSE.".into(),2.)}else if q.kind==2{self.msg=("THE SANDBAGS STOP BULLETS. USE A GRENADE.".into(),2.)}else{q.hp-=[34.,42.][n]*if hd{3.}else{1.};q.seen=4.;self.hit=0.12;sfx.play(if hd{HEAD}else{HIT},1.);if q.hp<=0.{q.dead=0.001}self.burst(end,6,0x8a1a14,2.);}}else{self.burst(end,4,0xcbbf9e,2.)}
self.pitch+=0.006;}
if (is_key_pressed(KeyCode::G)||pad.hit(RB))&&self.nades>0{self.nades-=1;let v=fwd(self.yaw,self.pitch)*15.+Vec3::Y*4.;self.nade.push((self.eye(),v,1.9));sfx.play(CLICK,1.)}}
let mut boom=vec![];let mut nd=std::mem::take(&mut self.nade);nd.retain_mut(|n|{n.2-=dt;n.1.y-=18.*dt;for a in 0..3{let mut q=n.0;q[a]+=n.1[a]*dt;if q.y<0.1||self.walls.iter().any(|w|q.cmpgt(w.0).all()&&q.cmplt(w.1).all()){n.1[a]*=-0.3;n.1.x*=0.8;n.1.z*=0.8}else{n.0=q}}if n.2>0.{true}else{boom.push(n.0);false}});self.nade=nd;for p in boom{self.explode(p,sfx)}
let eye=self.eye();let active=self.st>1.5;let mut shots=vec![];let mut foes=std::mem::take(&mut self.foes);
for(i,q)in foes.iter_mut().enumerate(){q.flash-=dt;q.go=0.;if q.dead>0.{q.dead+=dt;continue}if !active{continue}
let from=q.p+vec3(0.,1.55,0.);let to_maya=self.sec==5&&i%2==0;let tgt=if to_maya{vec3(0.,1.3,-141.5)}else{eye};let dist=from.distance(tgt);let see=dist<[34.,60.,32.,0.][q.kind.min(3) as usize]&&self.sees(from,tgt);
if see{q.seen=3.}else{q.seen-=dt}
let d=tgt-q.p;if q.seen>0.||self.sec==5{let y=d.x.atan2(-d.z);q.yaw+=((y-q.yaw+9.4248).rem_euclid(6.2832)-3.1416)*(6.*dt).min(1.);}
if q.kind==0&&((!see&&q.seen>0.)||(see&&dist>14.)||self.sec==5&&dist>11.){let mut p=q.p;let dir=vec3(d.x,0.,d.z).normalize_or_zero();self.mv(&mut p,dir*2.*dt);if p.distance(q.p)<dt*0.5{self.mv(&mut p,vec3(-dir.z,0.,dir.x)*if i%2==0{2.}else{-2.}*dt);}q.walk+=p.distance(q.p)*4.5;q.go=1.;q.p=p;}
q.cd-=dt;if !see{q.cd=q.cd.max(0.7)}
if see&&q.cd<=0.{q.cd=match q.kind{1=>2.8,2=>0.16,_=>frange(0.7,1.8)};q.flash=0.06;let chance=if q.kind==1{0.95}else{(0.62-dist/70.)*if self.crouched{0.7}else{1.}*if w.length()>0.5{0.7}else{1.}};let ok=frange(0.,1.)<chance.max(0.08);
shots.push((from,if ok{tgt}else{tgt+vec3(frange(-1.5,1.5),frange(-0.5,1.2),frange(-1.5,1.5))},ok,match q.kind{1=>40.,2=>7.,_=>8.},to_maya));sfx.play(if q.kind==1{2}else{0},(0.45*(1.-dist/70.)).max(0.08));}}
self.foes=foes;for(a,b,ok,dmg,m)in shots{self.trc.push((a,b+(a-b).normalize()*0.8,0.06));if ok{if m{self.maya-=dmg*0.5}else{self.harm(dmg,sfx)}}}
self.story(g,dt,pad,sfx);
if self.hp<=0.||self.maya<=0.{self.sel=0;self.cursor(Mode::Dead)}}
fn story(&mut self,g:&Gfx,dt:f32,pad:&Pad,sfx:&Sfx){let act=self.interact(pad);let alive=self.foes.iter().filter(|f|f.dead==0.).count();
match self.sec{
0=>{if self.st>0.6&&frange(0.,1.)<dt*5.{let e=self.eye();let from=vec3(frange(-5.,5.),frange(1.5,4.),-45.);let hit=!self.crouched&&self.p.z> -6.6;let to=e+vec3(frange(-1.5,1.5),if hit{frange(-0.4,0.4)}else{frange(0.3,1.0)},0.);self.trc.push((from,to,0.07));sfx.play(0,0.25);if hit&&frange(0.,1.)<0.45&&self.st>3.{self.harm(12.,sfx)}if frange(0.,1.)<0.4{self.burst(vec3(frange(-3.,3.),1.1,-7.8),5,0xb0a890,2.)}}
if self.p.z< -5.8&&self.p.x.abs()<3.6&&self.crouched{self.start(g,1)}}
1=>{if alive>0{if frange(0.,1.)<dt*0.45{if let Some(i)=(0..self.foes.len()).find(|&i|self.foes[i].dead==0.&&self.sees(vec3(-3.,1.5,-9.),self.foes[i].p+Vec3::Y*1.5)){let t=self.foes[i].p+Vec3::Y*1.2;self.trc.push((vec3(-2.9,1.45,-9.),t,0.06));sfx.play(0,0.4);self.foes[i].hp-=20.;if self.foes[i].hp<=0.{self.foes[i].dead=0.001}}}if self.st>25.&&self.res[0]<60{self.res[0]=90;self.msg=("OKAFOR TOSSES YOU AMMO".into(),2.)}}else{if self.step==0{self.step=1;self.st=100.;}if self.st>102.{self.flash=1.6;sfx.play(BOOM,1.);self.start(g,2);self.flash=1.6}}}
2=>{match self.step{
0=>{if self.near(-3.7,-2.6,1.4)&&act{self.step=1;self.pan=0.}}
1=>{self.pan+=dt*0.7;let v=self.pan.fract();if act{if v>0.55&&v<0.82{self.cakes+=1;self.pan=0.;sfx.play(PICK,1.);self.msg=(["PERFECT FLIP","ANOTHER GOOD ONE","THREE PANCAKES"][(self.cakes-1) as usize].into(),1.5);if self.cakes>=3{self.step=2}}else{self.pan=0.;sfx.play(CLICK,1.);self.msg=("FLIP WHEN THE MARKER IS IN THE GREEN".into(),2.)}}}
2=>{if self.near(0.6,0.2,1.9)&&act{self.step=3;sfx.play(PICK,1.)}}
3=>{if self.near(3.9,2.6,2.3)&&act{self.step=4;sfx.play(PICK,1.);self.say(MARS,0)}}
_=>{if self.near(-1.,3.6,1.5)&&act{self.say(SHAWL,2)}}}
if self.near(-4.,-0.9,1.3)&&act&&!self.secret{self.secret=true;sfx.play(PICK,1.);self.msg=("SECRET FOUND: LILY'S FIRST DRAWING".into(),3.)}}
3=>{if self.step<3&&self.near(0.,-66.6,2.)&&self.p.y>4.&&act{self.step+=1;sfx.play(HIT,1.);self.burst(vec3(0.,6.,-66.6),8,0x8a1a14,2.);self.hit=0.15;if self.step>=3{for f in &mut self.foes{f.dead=0.001;}self.msg=("SNIPER DOWN".into(),2.);self.st=200.;}}if self.step>=3&&self.st>202.5{self.start(g,4)}else if self.step<3&&self.near(0.,-66.6,2.)&&self.p.y>4.{if let Some(f)=self.foes.first_mut(){f.cd=f.cd.max(1.2)}}}
4=>{if self.nades==0&&self.nade.is_empty(){self.nade_t+=dt;if self.nade_t>6.{self.nades=2;self.nade_t=0.;self.msg=("MAYA PASSES YOU 2 GRENADES".into(),2.5)}}
if alive==0{if self.step==0{self.step=1;self.st=300.;}if self.st>302.{self.start(g,5)}}else if self.res[0]<30{self.res[0]=90;}}
5=>{let left=38.-self.st;if left>6.&&alive<4&&frange(0.,1.)<dt*0.8{let x=if frange(0.,1.)<0.5{-6.5}else{6.5};self.foe(x,0.,frange(-112.,-106.),0);}
if self.res[0]<30{self.res[0]=90;}if left<=0.&&alive==0||left< -15.{self.foes.clear();self.start(g,6)}}
_=>{}}}
fn view(&mut self,g:&mut Gfx,eye:Vec3,dir:Vec3,fov:f32,scale:u32,first:bool){let(w,hh)=(screen_width(),screen_height());let t=get_time() as f32;
let(top,hor)=if self.home{(vec3(0.5,0.6,0.7),vec3(0.95,0.82,0.62))}else{(vec3(0.19,0.21,0.27),vec3(0.66,0.48,0.36))};
for i in 0..32{let k=(i as f32/31.*1.5).min(1.);let c_=top.lerp(hor,k);rect(0.,hh*i as f32/32.,w,hh/32.+1.,Color::new(c_.x,c_.y,c_.z,1.));}
g.fog=[hor.x,hor.y,hor.z,if self.home{200.}else{170.}];g.begin(scale);g.camera(eye,dir,fov);for m in &self.mesh{g.draw(m,Mat4::IDENTITY,WHITE)}
if !self.home{for(k,p)in[vec3(2.6,1.6,2.4),vec3(-11.,3.4,-19.),vec3(12.,3.2,-9.),vec3(-4.,1.2,-17.),vec3(9.,3.4,-101.),vec3(-12.,3.6,-42.),vec3(14.,3.,-47.),vec3(3.,1.2,-117.)].into_iter().enumerate(){for n in 0..10{let a=(t*0.9+n as f32*0.1+hash(k as i32*13+n)).fract();let q=p+vec3((n as f32*2.1+t).sin()*0.35,a*1.6,(n as f32*1.7).cos()*0.35);g.ball(q,Vec3::splat(0.55*(1.-a)),glow(if a<0.3{0xffd860}else if a<0.6{0xff8a20}else{0xc83c14}));}
for n in 0..16{let a=(t*0.07+n as f32/16.+hash(k as i32)).fract();g.ball(p+vec3(a*a*7.+(n as f32).sin()*0.5,1.5+a*14.,(t*0.5+n as f32).sin()*0.6),Vec3::splat(0.9+a*2.2),h([0x6a5a54,0x75645e,0x80706a][(n%3) as usize]));}}}
let face=|p:Vec3,to:Vec3|Mat4::from_translation(p)*Mat4::from_rotation_y(-(to.x-p.x).atan2(-(to.z-p.z)));
for q in &self.foes{if q.p.distance(eye)>120.{continue}let fall=(q.dead*3.).min(1.)*1.5;let m=Mat4::from_translation(q.p+Vec3::Y*(q.dead*3.).min(1.)*0.15)*Mat4::from_rotation_y(-q.yaw)*Mat4::from_rotation_x(fall);let pitch=if q.kind==1{-0.3}else{0.};g.human(m,&FOE,q.walk,q.go,pitch,if q.kind==2{0.8}else{0.},true,q.flash>0.);
if q.kind==1&&q.dead==0.&&(t*3.).fract()<0.5{g.ball(q.p+vec3(0.1,1.6,0.9),Vec3::splat(0.12),glow(0xffffff))}
if q.kind==2&&q.dead==0.{g.limb(Mat4::IDENTITY,q.p+vec3(0.,1.15,0.7),q.p+vec3(0.,1.15,1.6),0.07,1.,h(0x1c1d20));g.cube(Mat4::IDENTITY,q.p+vec3(0.,1.12,0.6),vec3(0.24,0.2,0.5),h(0x26282b));}}
match self.sec{
0=>{g.human(face(vec3(-3.4,0.,-7.),eye),&BULL,0.,0.,0.,1.,true,false);}
1=>{g.human(face(vec3(-3.,0.,-9.),vec3(-3.,0.,-30.)),&BULL,0.,0.,0.,0.5,true,(t*9.).sin()>0.9);}
2=>{let talk=self.mode==Mode::Talk;let dad=self.step==4;g.human(face(if dad{vec3(3.,0.,1.4)}else{vec3(-2.2,0.,-1.)},eye)*Mat4::from_scale(Vec3::splat(0.66)),&LILY,t*3.,0.08,0.,0.,false,false);
if self.step==4{g.human(face(vec3(-1.,0.,3.),eye),&SHAW,0.,0.,0.,0.,false,false);g.human(face(vec3(1.6,0.,2.2),eye),&SARAH,0.,0.,0.,0.,false,false);}else if !talk{g.human(face(vec3(2.6,0.,-1.6),eye),&SARAH,0.,0.,0.,0.,false,false);}
if self.step<=2{g.cube(Mat4::IDENTITY,vec3(0.9,0.8,0.3),vec3(0.45,0.015,0.35),h(0xc05a34));}else if self.step==4{g.ball(vec3(3.9,2.,3.9),vec3(0.8,0.8,0.08),h(0xc8542c));g.ball(vec3(3.7,2.1,3.85),vec3(0.18,0.18,0.02),h(0x8a3418));}
let flip=if self.step==1{let v=self.pan.fract();if v<0.12{(v*26.).sin()*0.35}else{0.}}else{0.};if self.step==1{g.put(TUBE,Mat4::from_translation(vec3(-4.4,1.13+flip,-2.6))*Mat4::from_rotation_x(flip*9.)*Mat4::from_scale(vec3(0.4,0.035,0.4)),h(0xd89a48));}for n in 0..self.cakes{g.put(TUBE,Mat4::from_translation(vec3(0.2,0.83+n as f32*0.045,0.2))*Mat4::from_scale(vec3(0.3,0.04,0.3)),h(0xd89a48));}}
3=>{g.human(face(vec3(-3.5,0.,-50.),vec3(0.,0.,-60.)),&MAYA,0.,0.,0.,0.6,true,false);}
4=>{g.human(face(vec3(2.6,0.,(self.p.z+4.).min(-78.)),vec3(0.,0.,-130.)),&MAYA,t*7.,0.,0.,0.4,true,false);}
5=>{g.human(face(vec3(0.,0.,-142.9),vec3(0.,0.,-150.)),&MAYA,t*9.,0.05,-0.3,0.3,false,false);g.human(face(vec3(-4.6,0.,-130.),vec3(-4.,0.,-100.)),&BULL,0.,0.,0.,0.6,true,(t*11.).sin()>0.9);}
_=>{if self.after==1{for(x,l)in[(-1.3,&MAYA),(0.2,&SHAW),(1.5,&BULL)]{g.human(face(vec3(x,0.,-138.),eye),l,t*2.,0.04,0.,0.,false,false);}g.human(face(vec3(-0.2,0.,-135.6),vec3(0.,0.,-140.)),&COLE,0.,0.,0.,0.,false,false);}
else{for(n,x)in[(0,-9.),(1,0.),(2,9.)]{let m=Mat4::from_translation(vec3(x,0.,-43.-n as f32*5.+self.st*2.5));let g_=&g;g_.cube(m,vec3(0.,0.9,0.),vec3(3.2,0.9,5.),h(0x4b5138));for s_ in[-1.7,1.7]{g_.cube(m,vec3(s_,0.55,0.),vec3(0.7,0.9,5.4),h(0x222420));for w_ in 0..5{g_.put(TUBE,m*Mat4::from_translation(vec3(s_*1.22,0.5,-2.+w_ as f32))*Mat4::from_rotation_z(1.5708)*Mat4::from_scale(vec3(0.8,0.1,0.8)),h(0x3a3d34));}}g_.put(TAPER,m*Mat4::from_translation(vec3(0.,1.75,0.3))*Mat4::from_scale(vec3(2.6,0.8,2.6)),h(0x575e42));g_.limb(m,vec3(0.,1.85,1.),vec3(0.,1.95,5.),0.14,1.,h(0x2c3022));}
g.human(face(vec3(-3.,0.,-9.),eye),&BULL,0.,0.,0.,0.,false,false);}}}
for&(p,_,l,z,col)in &self.fx{g.ball(p,Vec3::splat(z*(l*2.).min(1.)*1.6),if col>0xff0000{glow(col)}else{h(col)})}
for&(p,_,f)in &self.nade{g.ball(p,Vec3::splat(0.2),h(0x3a4a2a));if (f*9.) as i32%2==0{g.ball(p+Vec3::Y*0.12,Vec3::splat(0.07),glow(0xff3020))}}
for&(a,b,_)in &self.trc{let d=b-a;let l=d.length();if l>1.{let m=a+d*frange(0.2,0.8);g.put(BOX,Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z,d/l),m)*Mat4::from_scale(vec3(0.02,0.02,(l*0.35).min(5.))),glow(0xffd880))}}
if first&&self.sec!=2{g.clear_depth();g.camera(Vec3::ZERO,-Vec3::Z,55.);let a=self.ads;let rl=if self.reload>0.{((1.-self.reload/1.6)*3.14159).sin()}else{0.};
let pos=vec3(0.17,-0.17,-0.42).lerp(vec3(0.,-0.118,-0.36),a)+vec3((self.bob).sin()*0.006*(1.-a),(self.bob*2.).sin().abs()*0.005*(1.-a)-rl*0.14,self.kick*0.045);let m=Mat4::from_translation(pos)*Mat4::from_rotation_y(0.05*(1.-a))*Mat4::from_rotation_x(self.kick*0.06-rl*0.5);
let(metal,dark,tan,skin,sleeve)=(h(0x3a3d42),h(0x1d1f22),h(0x8a7452),h(COLE.skin),h(COLE.cloth));let cyl=|z0:f32,z1:f32,y:f32,r:f32,col:Color|g.limb(m,vec3(0.,y,z0),vec3(0.,y,z1),r,1.,col);
if self.gun==0{cyl(0.06,-0.14,0.02,0.032,metal);g.cube(m,vec3(0.,0.01,-0.03),vec3(0.052,0.07,0.22),metal);cyl(-0.14,-0.3,0.02,0.033,tan);cyl(-0.3,-0.44,0.02,0.012,dark);cyl(-0.44,-0.48,0.02,0.019,dark);g.limb(m,vec3(0.,-0.03,-0.07),vec3(0.,-0.14,-0.1),0.023,0.9,dark);g.limb(m,vec3(0.,-0.02,0.05),vec3(0.,-0.11,0.09),0.022,0.9,tan);cyl(0.06,0.19,0.005,0.026,tan);g.cube(m,vec3(0.,0.056,0.02),vec3(0.024,0.018,0.07),dark);g.put(TUBE,m*Mat4::from_translation(vec3(0.,0.085,0.015))*Mat4::from_rotation_x(1.5708)*Mat4::from_scale(vec3(0.05,0.07,0.05)),dark);g.ball(m.transform_point3(vec3(0.,0.085,0.05)),Vec3::splat(0.006),glow(0xff3030));g.cube(m,vec3(0.,0.06,-0.26),vec3(0.008,0.035,0.01),dark);}
else{g.cube(m,vec3(0.,0.025,-0.04),vec3(0.04,0.045,0.2),metal);cyl(-0.14,-0.17,0.028,0.012,dark);g.limb(m,vec3(0.,0.,0.02),vec3(0.,-0.1,0.065),0.024,1.,dark);g.cube(m,vec3(0.,0.057,-0.13),vec3(0.008,0.016,0.012),dark);g.cube(m,vec3(0.,0.055,0.05),vec3(0.03,0.014,0.014),dark);}
for(hand,elbow)in[(vec3(0.005,-0.08,0.07),vec3(0.09,-0.22,0.3)),(if self.gun==0{vec3(-0.012,-0.015,-0.22)}else{vec3(-0.02,-0.085,0.06)},vec3(-0.17,-0.2,0.14))]{g.ball(m.transform_point3(hand),vec3(0.062,0.055,0.075),skin);g.limb(m,hand.lerp(elbow,0.12),elbow,0.026,1.5,sleeve);}
if self.flash>0.&&self.flash<0.1{g.ball(m.transform_point3(vec3(0.,0.02,if self.gun==0{-0.52}else{-0.2})),Vec3::splat(frange(0.05,0.09)),glow(0xffd060))}}
g.end();g.fog=[0.,0.,0.,1e9];for i in 0..10{let a=(10-i) as u8*7;let e=s(16.);let(x,y)=(i as f32*e,i as f32*e*0.6);rect(x,0.,e,hh,c(0,0,0,a/3));rect(w-x-e,0.,e,hh,c(0,0,0,a/3));rect(0.,y,w,e*0.6,c(0,0,0,a/2));rect(0.,hh-y-e*0.6,w,e*0.6,c(0,0,0,a/2));}}
pub fn backdrop(&mut self,g:&mut Gfx,scale:u32){self.t+=get_frame_time();let t=self.t;let shot=(t/11.) as usize%3;let u=(t%11.)/11.;if self.foes.is_empty(){for(x,z)in[(-3.,-24.),(2.,-30.),(4.5,-21.),(-4.,-40.)]{self.foe(x,0.,z,0)}}for(i,f)in self.foes.iter_mut().enumerate(){f.flash=if (t*7.+i as f32*2.).sin()>0.93{0.05}else{0.};f.yaw=3.14159;}self.sec=1;
let(eye,at)=match shot{0=>(vec3(7.-u*9.,2.2+u*5.,9.-u*6.),vec3(-1.,2.,-30.)),1=>(vec3(-6.+u*3.,1.3,-4.-u*10.),vec3(1.,1.7,-30.)),_=>(vec3(13.-u*24.,9.+u*2.,-52.),vec3(0.,3.,-76.))};self.view(g,eye,(at-eye).normalize(),62.,scale,false);let fade=(1.-(t%11.)/0.8).max(((t%11.)-10.2)/0.8).clamp(0.,1.);rect(0.,0.,screen_width(),screen_height(),c(0,0,0,(fade*255.) as u8));}
fn button(&mut self,i:usize,y:f32,label_:&str,pad:&Pad)->bool{let r=Rect::new(screen_width()/2.-s(200.),s(y),s(400.),s(58.));let m:Vec2=mouse_position().into();let over=r.contains(m);if over&&mouse_delta_position().length_squared()>0.{self.sel=i}let on=self.sel==i;rect(r.x,r.y,r.w,r.h,if on{c(214,96,44,240)}else{c(14,14,16,215)});rect(r.x,r.y,s(5.),r.h,c(214,96,44,255));text(label_,r.x+r.w/2.-width(label_,27.)/2.,r.y+s(15.),27.,WHITE);(over&&is_mouse_button_pressed(MouseButton::Left))||(on&&pad.ok())}
pub fn frame(&mut self,dt:f32,g:&mut Gfx,pad:&Pad,sfx:&Sfx,sens:(f32,f32),scale:u32)->bool{let(w,hh)=(screen_width(),screen_height());self.t+=dt;
match self.mode{
Mode::Pick=>{if !self.save.exists(){self.start(g,0);self.say(OPEN,0);return false}let e=vec3((self.t*0.1).sin()*6.,4.,8.);self.view(g,e,(vec3(0.,2.,-30.)-e).normalize(),62.,scale,false);rect(0.,0.,w,hh,c(0,0,0,150));center("ASHFALL",s(110.),96.,WHITE);let names=["The Promise","The Promise","Home","The church tower","The houses","The school","Briefing"];center(&format!("Checkpoint: {}",names[self.sec]),s(240.),24.,LIGHTGRAY);
if pad.up()||pad.down(){self.sel^=1}if self.button(0,320.,"CONTINUE",pad){let n=self.sec;self.start(g,n)}else if self.button(1,394.,"NEW GAME",pad){self.secret=false;self.start(g,0);self.say(OPEN,0);}else if pad.back(){return true}
if self.mode==Mode::Play&&self.sec==0{self.say(OPEN,0)}}
Mode::Talk=>{if self.lines.is_empty(){self.cursor(Mode::Play);return false}
self.lt+=dt;let(who,line)=self.lines[self.li];let orbit=self.li as f32*0.5+self.lt*0.04;
let(eye,at,fov)=match self.sec{0=>(vec3(-1.6+self.lt*0.08,1.25,2.8-self.li as f32*0.5),vec3(-1.2,1.2,-12.),68.),2=>(vec3(orbit.sin()*0.7-0.6,1.6,-0.4),if self.after==2{vec3(0.2,1.3,3.)}else{vec3(if self.step==4{3.}else{-2.2},1.0,if self.step==4{1.4}else{-1.})},62.),3=>(vec3(0.5,1.5,-46.5),vec3(-3.5,1.4,-50.),50.),
_ if self.after==1=>(vec3(orbit.sin()*1.6,1.9,-133.),vec3(0.,1.4,-139.),55.),_=>(vec3(-6.+self.lt*0.2,2.2,-4.),vec3(0.,1.5,-40.),58.)};
self.view(g,eye,(at-eye).normalize(),fov,scale,false);let black=self.sec==0&&self.li==0;if black{rect(0.,0.,w,hh,BLACK);center("...heavy breathing...",hh*0.62,22.,c(160,160,160,((self.lt*2.).sin().abs()*255.) as u8));}
rect(0.,0.,w,s(74.),BLACK);rect(0.,hh-s(150.),w,s(150.),BLACK);
if self.sec==6&&self.after==1&&self.li==1{let(x,y)=(w/2.-s(150.),s(120.));rect(x,y,s(300.),s(200.),c(206,196,170,255));rect(x+s(45.),y+s(60.),s(210.),s(95.),c(92,98,104,255));rect(x+s(120.),y+s(40.),s(60.),s(22.),c(60,62,66,255));rect(x+s(45.),y+s(96.),s(210.),s(6.),c(50,52,56,255));text("ASH",x+s(122.),y+s(108.),34.,c(230,190,40,255));}
if !who.is_empty(){center(who,hh-s(132.),22.,c(232,130,66,255));}
let shown=&line[..line.len().min((self.lt*55.) as usize)];let z=if width(line,23.)>w-s(60.){17.}else{23.};center(shown,hh-s(if who.is_empty(){108.}else{92.}),z,if who.is_empty(){LIGHTGRAY}else{WHITE});text("ENTER / A / click",w-s(190.),hh-s(30.),15.,GRAY);
let next=self.lt>0.25&&(pad.ok()||is_key_pressed(KeyCode::Space)||is_mouse_button_pressed(MouseButton::Left));if next&&((self.lt*55.) as usize)<line.len(){self.lt=1000.}else if next{self.li+=1;self.lt=0.;if self.li>=self.lines.len(){match self.after{1=>{self.say(TANKS,3);self.st=0.;}2=>self.start(g,3),3=>{let _=std::fs::write(&self.save,"0");self.sel=0;self.cursor(Mode::Done)}_=>self.cursor(Mode::Play)}}}
if self.after==3{self.st+=dt;}
if is_key_pressed(KeyCode::Escape)||pad.hit(START){self.sel=0;self.cursor(Mode::Pause)}}
Mode::Play=>{if is_key_pressed(KeyCode::Escape)||pad.hit(START)||pad.lost{self.sel=0;self.cursor(Mode::Pause);return false}
self.play(g,dt,pad,sfx,sens);if self.mode!=Mode::Play{return false}let e=self.eye();let fov=72.-self.ads*24.;self.view(g,e,fwd(self.yaw,self.pitch),fov,scale,true);self.hud(g)}
Mode::Pause=>{let e=self.eye();self.view(g,e,fwd(self.yaw,self.pitch),72.,scale,false);rect(0.,0.,w,hh,c(0,0,0,170));center("PAUSED",s(180.),60.,WHITE);if pad.up()||pad.down(){self.sel^=1}if self.button(0,340.,"RESUME",pad)||pad.hit(START)||pad.back(){self.cursor(if self.lines.len()>self.li{Mode::Talk}else{Mode::Play})}else if self.button(1,414.,"QUIT TO MENU",pad){return true}}
Mode::Dead=>{let e=self.eye()-Vec3::Y*0.8;self.view(g,e,fwd(self.yaw,0.25),72.,scale,false);rect(0.,0.,w,hh,c(60,0,0,170));center(if self.maya<=0.{"MAYA IS DOWN"}else{"YOU DIED"},s(180.),66.,WHITE);if pad.up()||pad.down(){self.sel^=1}if self.button(0,340.,"RETRY FROM CHECKPOINT",pad){let n=self.sec;self.start(g,n)}else if self.button(1,414.,"QUIT TO MENU",pad){return true}}
Mode::Done=>{rect(0.,0.,w,hh,BLACK);center("END OF ACT 1",s(200.),70.,WHITE);center("The Promise",s(290.),30.,c(232,130,66,255));center(if self.secret{"Secret item found: Lily's first drawing"}else{"Secret item missed: check Cole's kitchen drawer"},s(360.),22.,LIGHTGRAY);center("Act 2: Steel is not built yet.",s(400.),22.,GRAY);self.sel=0;if self.button(0,480.,"MAIN MENU",pad){return true}}}
false}
fn hud(&self,g:&Gfx){let(w,hh)=(screen_width(),screen_height());let(cx,cy)=(w/2.,hh/2.);let armed=self.sec!=2;
if self.hurt>0.||self.hp<40.{rect(0.,0.,w,hh,c(150,0,0,(self.hurt.max(0.)*130.+(40.-self.hp).max(0.)*1.5) as u8))}
if armed&&self.ads<0.6{let col=c(255,255,255,200);for(x,y)in[(-1.,0.),(1.,0.),(0.,-1.),(0.,1.)]{draw_line(cx+x*s(7.),cy+y*s(7.),cx+x*s(15.),cy+y*s(15.),2.,col)}}
if self.hit>0.{let d=s(11.);for(x,y)in[(-1.,-1.),(1.,-1.),(-1.,1.),(1.,1.)]{draw_line(cx+x*d,cy+y*d,cx+x*d/2.,cy+y*d/2.,2.,WHITE)}}
let(obj,mark)=match self.sec{0=>("Crawl to the stone wall. Press C or B to crouch.",Some(vec3(0.,1.3,-7.))),1=>("Clear the street. Aim: right mouse or LT. Reload: R or X.",None),
2=>match self.step{0=>("Make pancakes at the stove",Some(vec3(-4.4,1.5,-2.6))),1=>("Press E or X when the marker is green",None),2=>("Take the paper Mars from the table",Some(vec3(0.9,1.1,0.3))),3=>("Hang it above Lily's bed",Some(vec3(3.9,1.9,3.8))),_=>("Answer the door",Some(vec3(-1.,1.6,3.9)))},
3=>("Sneak past the gravestones, climb the tower stairs, take down the sniper",Some(vec3(0.,6.6,-66.6))),4=>("Clear the houses, then grenade the machine gun (G or RB)",None),5=>("Protect Maya while she unlocks the door",Some(vec3(0.,2.2,-143.))),_=>("",None)};
rect(s(18.),s(16.),width(obj,20.)+s(26.),s(38.),c(0,0,0,150));rect(s(18.),s(16.),s(4.),s(38.),c(214,96,44,255));text(obj,s(32.),s(26.),20.,WHITE);
if let Some(m)=mark{if let Some(q)=g.project(m){draw_poly(q.x,q.y,4,s(8.),0.,c(255,170,60,220));let l=format!("{}m",m.distance(self.p) as i32);text(&l,q.x-width(&l,15.)/2.,q.y+s(10.),15.,WHITE);}}
if self.sec==1||self.sec==4{for f in self.foes.iter().filter(|f|f.dead==0.){if let Some(q)=g.project(f.p+Vec3::Y*2.15){draw_poly(q.x,q.y,3,s(6.),90.,c(230,60,50,230))}}let n=self.foes.iter().filter(|f|f.dead==0.).count();text(&format!("Enemies left: {n}"),s(32.),s(62.),18.,LIGHTGRAY);}
if self.sec==5{center(&format!("DOOR UNLOCKS IN {}",(38.-self.st).max(0.).ceil()),s(64.),26.,gold());rect(cx-s(120.),s(100.),s(240.),s(10.),c(0,0,0,170));rect(cx-s(120.),s(100.),s(2.4*self.maya.max(0.)),s(10.),c(90,160,230,255));text("MAYA",cx-s(175.),s(96.),16.,WHITE);}
let prompt=match self.sec{2=>{if self.near(-4.,-0.9,1.3)&&!self.secret{"E / X   Open the drawer"}else{match self.step{0 if self.near(-3.7,-2.6,1.4)=>"E / X   Cook",2 if self.near(0.6,0.2,1.9)=>"E / X   Pick up",3 if self.near(3.9,2.6,2.3)=>"E / X   Hang",4 if self.near(-1.,3.6,1.5)=>"E / X   Open the door",_=>""}}}3 if self.step<3&&self.near(0.,-66.6,2.)&&self.p.y>4.=>"E / X   Strike (3 times)",_=>""};if !prompt.is_empty(){center(prompt,cy+s(90.),26.,gold());}
if self.sec==2&&self.step==1{let(x,y,bw)=(cx-s(200.),cy+s(130.),s(400.));rect(x,y,bw,s(22.),c(0,0,0,180));rect(x+bw*0.55,y,bw*0.27,s(22.),c(80,180,90,255));rect(x+bw*self.pan.fract()-s(3.),y-s(5.),s(6.),s(32.),WHITE);}
if armed{rect(s(24.),hh-s(42.),s(240.),s(12.),c(0,0,0,160));rect(s(24.),hh-s(42.),s(2.4*self.hp.max(0.)),s(12.),c(225,225,220,255));text(&format!("{}",self.mag[self.gun]),w-s(180.),hh-s(78.),48.,WHITE);text(&format!("/ {}",self.res[self.gun]),w-s(105.),hh-s(62.),26.,LIGHTGRAY);text(["RIFLE","PISTOL"][self.gun],w-s(180.),hh-s(102.),18.,c(232,130,66,255));text(&format!("Grenades {}",self.nades),w-s(180.),hh-s(30.),17.,WHITE);if self.reload>0.{center("RELOADING",cy+s(50.),20.,WHITE)}}
if self.msg.1>0.{center(&self.msg.0,hh*0.24,28.,gold())}
if self.flash>0.1{rect(0.,0.,w,hh,c(255,250,235,(self.flash.min(1.)*255.) as u8))}}}

#![windows_subsystem="windows"]
mod gfx;mod input;mod sim;mod vdm;mod world;
use gfx::*;use input::*;use sim::*;use world::*;
use macroquad::prelude::*;
use macroquad::miniquad::conf::Platform;
const SHOT:f32=7.;
const QN:[&str;4]=["LOW","MEDIUM","HIGH","ULTRA"];const QS:[u32;4]=[75,90,100,100];const QD:[f32;4]=[160.,260.,380.,520.];const FPS:[u32;5]=[0,30,60,120,144];
const TIPS:[&str;6]=["Headshots deal 2.5 times the normal damage.","Reload before the magazine runs dry.","Hold right mouse or LT to aim down sights.","Press TAB or the controller BACK button for scores.","Lower the render scale in Settings for a smoother framerate.","On a controller, click the left stick to sprint."];
#[derive(Clone,Copy,PartialEq)]enum Sc{Home,Map,Mode,Diff,Load,Deploy,Play,Pause,Set,End,Name,Vdm}
#[derive(Clone)]struct St{sens:f32,psens:f32,invert:bool,fov:i32,q:usize,scale:u32,fps:usize,vol:u32,bob:bool,show:bool,auto:bool,name:String}
impl Default for St{fn default()->St{St{sens:1.,psens:1.,invert:false,fov:70,q:2,scale:100,fps:0,vol:80,bob:true,show:false,auto:true,name:"PLAYER".into()}}}
impl St{
fn path()->std::path::PathBuf{let e=|k:&str|std::env::var_os(k).map(std::path::PathBuf::from);let base=if cfg!(windows){e("APPDATA")}else{e("XDG_CONFIG_HOME").or_else(||e("HOME").map(|h|h.join(".config")))};base.unwrap_or_else(||".".into()).join("block_village").join("settings.cfg")}
fn load()->St{let mut s=St::default();for l in std::fs::read_to_string(St::path()).unwrap_or_default().lines(){let Some((k,v))=l.split_once(' ')else{continue};let n:f32=v.trim().parse().unwrap_or(0.);match k{"name"=>s.name=v.into(),"sens"=>s.sens=n,"padsens"=>s.psens=n,"inverty"=>s.invert=n!=0.,"fov"=>s.fov=n as i32,"quality"=>s.q=n as usize,"scale"=>s.scale=n as u32,"fps"=>s.fps=n as usize,"volume"=>s.vol=n as u32,"bob"=>s.bob=n!=0.,"showfps"=>s.show=n!=0.,"autoq"=>s.auto=n!=0.,_=>{}}}s.clamp();s}
fn clamp(&mut self){self.sens=self.sens.clamp(0.2,3.);self.psens=self.psens.clamp(0.2,3.);self.fov=self.fov.clamp(55,100);self.q=self.q.min(3);self.scale=self.scale.clamp(50,100);self.fps=self.fps.min(4);self.vol=self.vol.min(100);self.name=self.name.chars().take(12).collect();if self.name.trim().is_empty(){self.name="PLAYER".into()}}
fn save(&self){let p=St::path();if let Some(d)=p.parent(){let _=std::fs::create_dir_all(d);}let _=std::fs::write(p,format!("sens {:.2}\npadsens {:.2}\ninverty {}\nfov {}\nquality {}\nscale {}\nfps {}\nvolume {}\nbob {}\nshowfps {}\nautoq {}\nname {}\n",self.sens,self.psens,self.invert as u8,self.fov,self.q,self.scale,self.fps,self.vol,self.bob as u8,self.show as u8,self.auto as u8,self.name));}}
fn c(r:u8,g:u8,b:u8,a:u8)->Color{Color::from_rgba(r,g,b,a)}
fn gold()->Color{c(255,220,90,255)}
fn u_()->f32{screen_height()/720.}
fn u()->f32{u_()}
fn s(v:f32)->f32{(v*u()).round()}
const FS:[u16;6]=[16,24,32,48,64,128];
fn base(px:f32)->u16{FS.into_iter().find(|&f|f as f32>=px).unwrap_or(128)}
fn label(t:&str,x:f32,y:f32,px:f32,col:Color){let b=base(px);draw_text_ex(t,x,y,TextParams{font_size:b,font_scale:px/b as f32,color:col,..Default::default()});}
fn width(t:&str,z:f32)->f32{let px=s(z);let b=base(px);measure_text(t,None,b,px/b as f32).width}
fn text(t:&str,x:f32,y:f32,z:f32,col:Color){label(t,x+2.,y+s(z)*0.7+2.,s(z),c(0,0,0,(col.a*170.) as u8));label(t,x,y+s(z)*0.7,s(z),col);}
fn center(t:&str,y:f32,z:f32,col:Color){text(t,screen_width()/2.-width(t,z)/2.,y,z,col)}
fn rect(x:f32,y:f32,w:f32,h:f32,col:Color){draw_rectangle(x,y,w,h,col)}
struct Ui{sel:usize,moved:bool}
impl Ui{
fn nav(&mut self,n:usize,p:&Pad){if p.down(){self.sel=(self.sel+1)%n}if p.up(){self.sel=(self.sel+n-1)%n}self.sel=self.sel.min(n-1)}
fn item(&mut self,i:usize,r:Rect,title:&str,sub:&str,val:&str,p:&Pad)->i32{let m:Vec2=mouse_position().into();let h=r.contains(m);let click=h&&is_mouse_button_pressed(MouseButton::Left);if h&&(self.moved||click){self.sel=i}let on=self.sel==i;
rect(r.x,r.y,r.w,r.h,if on{c(255,190,60,235)}else{c(12,14,22,205)});draw_rectangle_lines(r.x,r.y,r.w,r.h,2.,if on{c(255,240,180,255)}else{c(100,105,125,255)});
let col=if on{c(20,20,20,255)}else{WHITE};let z=(r.h/u()*0.5).min(26.);let ty=if sub.is_empty(){r.y+r.h/2.-s(z)/2.}else{r.y+s(10.)};
let tx=if sub.is_empty()&&val.is_empty(){r.x+r.w/2.-width(title,z)/2.}else{r.x+s(16.)};label(title,tx,ty+s(z)*0.75,s(z),col);
if !sub.is_empty(){label(sub,r.x+s(16.),r.y+r.h-s(14.),s(17.),col);}if !val.is_empty(){label(val,r.x+r.w-width(val,z)-s(18.),ty+s(z)*0.75,s(z),col);}
if click{if !val.is_empty()&&m.x<r.x+r.w/2.{return -1}return 1}if on&&p.ok(){return 1}if on&&!val.is_empty(){if p.right(){return 1}if p.left(){return -1}}0}}
struct Game{root:String,st:St,g:Gfx,sfx:Sfx,pad:Pad,world:World,m:Option<Match>,vdm:Option<Box<vdm::Vdm>>,title:Option<Texture2D>,sc:Sc,ret:Sc,ui:Ui,map:usize,mode:usize,diff:usize,tgt:usize,time:usize,t:f32,cycle:f32,msg:(String,f32),perf:(f32,u32,f32,f32),name:String,spots:Vec<usize>,full:bool,quit:bool,mouse:Vec2,sprint:bool}
impl Game{
fn go(&mut self,sc:Sc,sel:usize){self.sc=sc;self.ui.sel=sel;self.t=0.;let play=sc==Sc::Play;set_cursor_grab(play);show_mouse(!play);self.mouse=mouse_position().into();while get_char_pressed().is_some(){}}
fn need(&mut self,id:usize){if self.world.id!=id{self.world=World::load(id,&self.root,&self.g)}}
fn scene3d(&mut self,eye:Vec3,dir:Vec3,fov:f32,actors:bool){let fc=[c(225,235,242,255),c(250,225,180,255),c(225,232,240,255),c(210,240,250,255)][self.world.id];self.g.fog=[fc.r,fc.g,fc.b,if actors{QD[self.st.q]*1.15}else{700.}];
let(w,h)=(screen_width(),screen_height());let sky=[(c(105,155,215,255),c(225,235,242,255)),(c(110,170,220,255),c(250,225,180,255)),(c(140,160,190,255),c(225,232,240,255)),(c(60,150,230,255),c(210,240,250,255))][self.world.id];
for i in 0..32{let k=i as f32/31.;let l=|a:f32,b:f32|a+(b-a)*k;rect(0.,h*i as f32/32.,w,h/32.+1.,Color::new(l(sky.0.r,sky.1.r),l(sky.0.g,sky.1.g),l(sky.0.b,sky.1.b),1.));}
self.g.begin(self.st.scale);self.g.camera(eye,dir,fov);self.world.draw(&self.g,eye,dir,if actors{QD[self.st.q]}else{1000.});
if actors{if let Some(m)=&self.m{for(i,a)in m.a.iter().enumerate().skip(1){if a.alive||a.dead_t<1.2{let d=a.pos-eye;let l=d.length();if l<QD[self.st.q]&&(l<4.||d.dot(dir)>0.){self.person(a,i,a.team==m.a[0].team)}}}
for &(a,b,_)in &m.trc{let d=b-a;let l=d.length();if l>0.1{self.g.cube(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z,d/l),a+d*0.5),Vec3::ZERO,vec3(0.02,0.02,l),c(255,230,150,255))}}
for &(p,_,_,z,col)in &m.parts{self.g.cube(Mat4::IDENTITY,p,Vec3::splat(z),col)}
let spin=get_time() as f32*1.5;
if let Some(p)=m.rocket{let x=Mat4::from_translation(p+Vec3::Y*(0.9+spin.sin()*0.12))*Mat4::from_rotation_y(spin);self.gun(x,RL,1.3);self.g.cube(Mat4::from_translation(p),vec3(0.,14.,0.),vec3(0.1,24.,0.1),c(255,150,30,255));}
for &(p,d,_,_)in &m.shots{let x=Mat4::from_rotation_translation(Quat::from_rotation_arc(-Vec3::Z,d),p);self.g.cube(x,Vec3::ZERO,vec3(0.16,0.16,0.55),c(80,100,60,255));self.g.cube(x,vec3(0.,0.,-0.34),vec3(0.12,0.12,0.14),RED);self.g.cube(x,vec3(0.,0.,0.42),Vec3::splat(0.22*frange(0.8,1.4)),c(255,170,40,255));}
for it in m.items.iter().filter(|it|it.wait<=0.&&it.pos.distance_squared(eye)<6400.){let x=Mat4::from_translation(it.pos+Vec3::Y*(0.45+(spin*2.).sin()*0.08))*Mat4::from_rotation_y(spin);
match it.kind{0=>{self.g.cube(x,Vec3::ZERO,vec3(0.5,0.5,0.5),WHITE);self.g.cube(x,Vec3::ZERO,vec3(0.34,0.11,0.52),RED);self.g.cube(x,Vec3::ZERO,vec3(0.11,0.34,0.53),RED)}1=>{self.g.cube(x,Vec3::ZERO,vec3(0.55,0.35,0.35),c(90,110,50,255));self.g.cube(x,Vec3::ZERO,vec3(0.57,0.09,0.37),gold())}2=>{self.g.cube(x,Vec3::ZERO,vec3(0.3,0.36,0.3),c(50,90,50,255));self.g.cube(x,vec3(0.,0.23,0.),vec3(0.12,0.12,0.12),LIGHTGRAY)}_=>{self.g.cube(x,Vec3::ZERO,vec3(0.5,0.55,0.2),c(60,120,230,255));self.g.cube(x,vec3(0.,0.22,0.),vec3(0.18,0.14,0.22),c(30,40,70,255))}}}
for &(p,h)in &m.drops{let x=Mat4::from_translation(p+Vec3::Y*h);self.g.cube(x,vec3(0.,0.6,0.),Vec3::splat(1.2),c(170,115,55,255));self.g.cube(x,vec3(0.,0.6,0.),vec3(1.24,0.2,1.24),gold());self.g.cube(x,vec3(0.,0.6,0.),vec3(0.2,1.24,1.24),gold());
if h>0.{for k in -2..3{let k=k as f32;self.g.cube(x,vec3(k*0.6,3.4-k*k*0.15,0.),vec3(0.62,0.2,2.2),if k as i32%2==0{RED}else{WHITE})}}else{self.g.cube(x,vec3(0.,20.,0.),vec3(0.12,36.,0.12),c(255,80,200,255))}}
for &(p,_,t,_)in &m.nades{self.g.cube(Mat4::from_translation(p)*Mat4::from_rotation_y(spin*4.),Vec3::ZERO,Vec3::splat(0.22),if(t*8.) as i32%2==0{RED}else{c(50,90,50,255)})}
for &(p,t)in &m.booms{let r=(0.35-t)*14.+0.5;self.g.cube(Mat4::from_translation(p)*Mat4::from_rotation_y(t*9.),Vec3::ZERO,Vec3::splat(r),c(255,170,40,255));self.g.cube(Mat4::from_translation(p)*Mat4::from_rotation_y(0.8),Vec3::ZERO,Vec3::splat(r*0.8),c(255,230,120,255))}}}
if let Some(p)=self.m.as_ref().filter(|_|actors).map(|m|m.a[0].clone()){if p.alive{self.viewmodel(&p)}}
if self.sc==Sc::Home{self.stage()}
self.g.end();}
fn person(&self,a:&Actor,i:usize,ally:bool){
let fall=if a.alive{0.}else{(a.dead_t/0.5).min(1.)*1.57};let m=Mat4::from_translation(a.pos)*Mat4::from_rotation_y(-a.yaw)*Mat4::from_rotation_x(fall);
let shirt=if ally{c(50,110,230,255)}else{c(215,55,55,255)};let skin=[c(236,188,150,255),c(198,140,100,255),c(140,94,62,255),c(250,208,170,255)][i%4];let hair=[c(70,45,25,255),c(30,28,28,255),c(190,140,60,255)][i%3];
let swing=a.bob.sin()*0.6*(a.vel.x.hypot(a.vel.z)/4.).min(1.);
for x in[-1f32,1.]{let leg=m*Mat4::from_translation(vec3(x*0.13,0.8,0.))*Mat4::from_rotation_x(swing*x);self.g.cube(leg,vec3(0.,-0.4,0.),vec3(0.24,0.8,0.26),c(45,50,75,255));
let arm=m*Mat4::from_translation(vec3(x*0.36,1.48,0.))*Mat4::from_rotation_x(1.3+a.pitch*0.8);self.g.cube(arm,vec3(0.,-0.18,0.),vec3(0.2,0.36,0.2),shirt);self.g.cube(arm,vec3(0.,-0.48,0.),vec3(0.18,0.24,0.18),skin);
self.g.cube(m,vec3(x*0.1,1.83,-0.225),vec3(0.09,0.06,0.02),c(30,30,45,255));}
self.g.cube(m,vec3(0.,1.2,0.),vec3(0.52,0.8,0.28),shirt);self.g.cube(m,vec3(0.,1.8,0.),vec3(0.44,0.4,0.44),skin);self.g.cube(m,vec3(0.,2.0,0.02),vec3(0.47,0.1,0.47),hair);
let gun=m*Mat4::from_translation(vec3(0.16,1.4,-0.6))*Mat4::from_rotation_x(a.pitch);self.gun(gun,a.weapon,1.0);if a.flash>0.{self.g.cube(gun,vec3(0.,0.,-W[a.weapon].tip),Vec3::splat(0.16),c(255,210,90,255))}}
fn gun(&self,m:Mat4,k:usize,sc:f32){let m=m*Mat4::from_scale(Vec3::splat(sc));
let b=|x:f32,y:f32,z:f32,w:f32,h:f32,l:f32,q:u32|self.g.cube(m,vec3(x,y,z),vec3(w,h,l),c((q>>16) as u8,(q>>8) as u8,q as u8,255));
const D:u32=0x24242b;const E:u32=0x3a3b44;const M:u32=0x8a9099;const T:u32=0xb89b67;const U:u32=0x8f7648;const O:u32=0x7a4f2c;const P:u32=0x5c3a20;const N:u32=0x55693f;const G:u32=0xe8b53a;const R:u32=0xc8382e;
let many=|n:i32,y:f32,z:f32,dz:f32,w:f32,h:f32,l:f32,q:u32|for i in 0..n{b(0.,y,z+i as f32*dz,w,h,l,q)};
match k{
0=>{b(0.,0.,0.02,0.09,0.11,0.42,T);b(0.,-0.055,0.02,0.095,0.03,0.4,U);b(0.,0.065,-0.04,0.06,0.025,0.56,D);many(11,0.084,-0.29,0.05,0.064,0.014,0.025,E);b(0.,0.005,-0.3,0.085,0.09,0.22,T);for x in[-0.046,0.046]{for i in 0..4{b(x,0.01,-0.38+i as f32*0.052,0.006,0.035,0.025,D)}b(x,0.015,0.06,0.008,0.04,0.14,E);b(x,-0.01,0.19,0.012,0.012,0.012,M);b(x,-0.01,-0.1,0.012,0.012,0.012,M)}
b(0.,0.02,-0.47,0.035,0.035,0.14,D);b(0.,0.02,-0.565,0.055,0.055,0.07,E);many(2,0.05,-0.585,0.03,0.058,0.008,0.012,D);b(0.,0.125,-0.33,0.018,0.07,0.025,D);b(0.,0.12,0.15,0.05,0.06,0.03,D);b(0.,0.135,0.15,0.016,0.03,0.035,G);
b(0.,-0.11,-0.07,0.055,0.13,0.1,D);b(0.,-0.19,-0.09,0.055,0.06,0.1,D);b(0.,-0.228,-0.098,0.065,0.02,0.115,E);many(3,-0.13,-0.1,0.03,0.06,0.09,0.008,E);
b(0.,-0.12,0.16,0.055,0.14,0.065,D);b(0.,-0.075,0.075,0.02,0.012,0.11,D);b(0.,-0.065,0.09,0.012,0.03,0.015,M);
b(0.,0.01,0.28,0.06,0.07,0.12,E);b(0.,-0.02,0.39,0.075,0.14,0.12,T);b(0.,0.06,0.37,0.078,0.03,0.1,U);b(0.,-0.02,0.455,0.082,0.15,0.02,D);b(0.048,0.02,-0.02,0.015,0.02,0.04,M)}
1=>{b(0.,0.,0.06,0.1,0.12,0.3,D);b(0.,0.065,0.06,0.075,0.02,0.26,E);b(0.,0.035,-0.36,0.055,0.055,0.54,M);b(0.,-0.028,-0.33,0.048,0.048,0.46,E);b(0.,0.035,-0.645,0.068,0.068,0.035,D);b(0.,-0.028,-0.575,0.058,0.058,0.03,G);b(0.,0.075,-0.62,0.014,0.022,0.018,G);
b(0.,-0.045,-0.3,0.095,0.075,0.2,O);many(6,-0.045,-0.38,0.033,0.102,0.08,0.012,P);b(0.,0.005,-0.5,0.07,0.1,0.025,D);
for i in 0..5{let z=-0.04+i as f32*0.045;b(0.056,-0.005,z,0.022,0.07,0.028,R);b(0.056,-0.045,z,0.024,0.016,0.03,G)}b(-0.054,0.01,0.05,0.008,0.045,0.12,M);
b(0.,-0.1,0.19,0.055,0.11,0.065,P);b(0.,-0.075,0.1,0.02,0.012,0.12,D);b(0.,-0.065,0.11,0.012,0.03,0.015,G);
b(0.,-0.015,0.26,0.075,0.09,0.1,O);b(0.,-0.05,0.36,0.072,0.13,0.14,O);b(0.,-0.05,0.44,0.08,0.145,0.025,D);b(0.,0.02,0.34,0.06,0.02,0.12,P);b(0.,0.09,0.17,0.03,0.035,0.02,D)}
2=>{b(0.,0.,0.05,0.09,0.11,0.42,N);b(0.,-0.02,-0.24,0.075,0.07,0.2,N);b(0.,0.025,-0.46,0.038,0.038,0.62,D);many(5,0.025,-0.6,0.06,0.052,0.052,0.02,E);b(0.,0.025,-0.83,0.066,0.058,0.1,D);for x in[-0.034,0.034]{b(x,0.025,-0.83,0.006,0.025,0.06,M);b(x*1.6,-0.09,-0.3,0.018,0.018,0.3,M)}
b(0.,0.135,0.02,0.062,0.062,0.26,D);b(0.,0.135,-0.15,0.09,0.09,0.1,D);b(0.,0.135,0.18,0.08,0.08,0.08,D);b(0.,0.135,-0.203,0.066,0.066,0.008,0x3a8fe0);b(0.,0.135,0.223,0.056,0.056,0.008,0x1d4f86);b(0.,0.182,0.01,0.03,0.035,0.04,E);b(0.046,0.135,0.01,0.035,0.03,0.04,E);for z in[-0.07,0.1]{b(0.,0.078,z,0.035,0.055,0.035,E)}
b(0.075,0.025,0.14,0.07,0.018,0.018,M);b(0.115,0.015,0.14,0.032,0.032,0.032,D);b(0.,-0.09,0.01,0.055,0.07,0.1,D);b(0.,-0.115,0.19,0.052,0.12,0.06,D);b(0.,-0.075,0.11,0.02,0.012,0.1,D);
b(0.,-0.015,0.34,0.075,0.09,0.18,N);b(0.,0.05,0.36,0.07,0.04,0.14,D);b(0.,-0.075,0.41,0.06,0.06,0.08,N);b(0.,-0.02,0.45,0.085,0.155,0.025,D)}
3=>{b(0.,0.,0.,0.085,0.1,0.28,D);b(0.,0.06,0.,0.06,0.022,0.24,E);b(0.,0.012,-0.22,0.062,0.062,0.17,M);many(5,0.012,-0.29,0.032,0.066,0.022,0.012,D);for x in[-0.033,0.033]{many(5,0.012,-0.29,0.032,0.001,0.001,0.001,D);b(x,0.012,-0.22,0.004,0.022,0.14,D)}b(0.,0.012,-0.32,0.034,0.034,0.04,D);
b(0.,-0.13,-0.07,0.045,0.17,0.06,E);b(0.,-0.23,-0.07,0.055,0.03,0.07,M);many(3,-0.12,-0.1,0.03,0.05,0.12,0.006,D);b(0.,-0.105,0.09,0.058,0.13,0.065,O);for i in 0..3{b(0.,-0.075-i as f32*0.033,0.09,0.064,0.009,0.07,P)}
b(0.,-0.065,0.02,0.018,0.012,0.09,D);b(0.,-0.06,0.035,0.01,0.028,0.012,G);b(0.,0.09,-0.1,0.012,0.035,0.012,G);b(0.,0.085,0.1,0.045,0.028,0.018,E);b(0.048,0.02,0.02,0.012,0.022,0.05,M);b(0.,-0.02,0.16,0.04,0.04,0.05,E)}
4=>{b(0.,0.02,-0.04,0.062,0.062,0.3,M);many(5,0.02,0.04,0.016,0.066,0.05,0.007,D);b(0.,-0.025,-0.04,0.058,0.035,0.28,D);b(0.,0.02,-0.2,0.03,0.03,0.03,D);b(0.,0.06,-0.17,0.012,0.018,0.014,G);b(0.,0.06,0.09,0.04,0.02,0.016,D);
b(0.,-0.11,0.065,0.052,0.14,0.07,D);for x in[-0.029,0.029]{b(x,-0.11,0.065,0.006,0.1,0.052,O);b(x,-0.11,0.065,0.01,0.018,0.018,G)}b(0.,-0.19,0.072,0.06,0.02,0.082,E);b(0.,-0.082,-0.02,0.016,0.01,0.09,D);b(0.,-0.062,-0.06,0.016,0.04,0.01,D);b(0.,-0.058,-0.005,0.01,0.028,0.012,M);b(0.,0.035,0.125,0.018,0.035,0.025,E)}
_=>{b(0.,0.02,-0.04,0.15,0.15,0.82,N);for z in[-0.44,-0.2,0.12,0.34]{b(0.,0.02,z,0.168,0.168,0.035,D)}b(0.,0.02,-0.48,0.19,0.19,0.07,D);b(0.,0.02,-0.522,0.11,0.11,0.02,0x0b0b0e);b(0.,0.02,-0.55,0.085,0.085,0.07,R);b(0.,0.02,-0.6,0.05,0.05,0.05,R);b(0.,0.02,-0.635,0.022,0.022,0.03,G);b(0.,0.02,0.42,0.19,0.19,0.1,D);b(0.,0.02,0.49,0.22,0.22,0.05,E);
many(4,0.098,-0.34,0.04,0.152,0.004,0.018,G);b(-0.095,0.11,-0.08,0.045,0.08,0.16,D);b(-0.095,0.115,-0.163,0.03,0.04,0.006,0x3a8fe0);b(0.,0.115,-0.3,0.018,0.05,0.02,D);b(0.,-0.11,-0.2,0.05,0.12,0.06,D);b(0.,-0.11,0.08,0.055,0.13,0.065,O);b(0.,-0.07,0.0,0.02,0.012,0.11,D);b(0.,-0.06,0.01,0.012,0.028,0.015,G);b(0.,-0.075,0.28,0.09,0.035,0.18,E)}}}
fn viewmodel(&mut self,p:&Actor){let wd=&W[p.weapon];if p.weapon==2&&p.ads>0.85{return}self.g.clear_depth();self.g.camera(Vec3::ZERO,-Vec3::Z,60.);
let inv=1.-p.ads;let ra=if p.reload>0.{((1.-p.reload/wd.reload)*std::f32::consts::PI).sin()}else{0.};let b=if self.st.bob{0.006*inv}else{0.};
let pos=wd.hip.lerp(wd.ads,p.ads)+vec3(p.bob.sin()*b,p.bob.cos().abs()*b-0.12*ra,p.kick*0.06);
let m=Mat4::from_translation(pos)*Mat4::from_rotation_y(0.13*inv)*Mat4::from_rotation_x((p.kick*3.+ra*25.).to_radians());
self.gun(m,p.weapon,0.5);
let skin=c(236,188,150,255);let(grip,fore)=[(0.16,-0.3),(0.19,-0.3),(0.19,-0.24),(0.09,-0.07),(0.065,0.06),(0.08,-0.2)][p.weapon];let g=vec3(0.01,-0.07,grip*0.5);let f=vec3(-0.025,if p.weapon==RL{-0.065}else if p.weapon==4{-0.085}else{-0.045},fore*0.5);
for(at,size,col)in[(g,vec3(0.05,0.055,0.06),skin),(g+vec3(0.025,-0.045,0.11),vec3(0.07,0.07,0.17),c(50,110,230,255)),(f,vec3(0.055,0.035,0.065),skin),(f+vec3(-0.022,-0.032,0.085),vec3(0.055,0.05,0.16),c(50,110,230,255))]{self.g.cube(m,at,size,col)}
if p.flash>0.{let f=vec3(0.,0.01,-wd.tip*0.5-0.03);self.g.cube(m,f,Vec3::splat(0.05*frange(0.8,1.4)),c(255,200,90,255));self.g.cube(m,f,Vec3::splat(0.03),WHITE)}}
fn spot(&self,x:f32,z:f32)->Vec3{let p=vec3(self.world.mid.x+x,0.,self.world.mid.z+z);vec3(p.x,self.world.ground(p,0.3,6.),p.z)}
fn stage(&self){let t=self.cycle;let shot=(t/SHOT) as usize%4;let u=t%SHOT;let road=-64.;
for i in 0..12{let team=i/6;let n=(i%6) as f32;let side=if team==0{-1.}else{1.};let march=if shot==3{0.}else{u*2.2};
let x=side*(14.+(n/2.).floor()*3.-march);let p=self.spot(x,road+(i%2) as f32*2.6-1.3+(n*1.7).sin()*0.3);
let mut a=Actor::default();a.pos=p;a.alive=true;a.weapon=[0,1,2,3,0,5][i%6];a.yaw=-side*std::f32::consts::FRAC_PI_2;a.bob=t*7.+n*1.3;if shot!=3{a.vel=vec3(3.,0.,0.)}a.flash=if (t*7.+n*2.3+side).sin()>0.82{0.05}else{0.};
self.person(&a,i,team==0);
if a.flash>0.&&shot!=1{let from=p+vec3(-side*1.3,1.4,0.);let len=4.+((t*31.+n).fract())*8.;self.g.cube(Mat4::from_translation(from+vec3(-side*len,0.,0.)),Vec3::ZERO,vec3(1.8,0.04,0.04),c(255,230,140,255))}}
for k in 0..if shot==3{3}else{0}{let q=(t*0.55+k as f32*0.37).fract();let p=self.spot(((k*7) as f32-7.)+(t*0.55+k as f32*0.37).floor()%5.,road+(k as f32-1.)*1.8);if q<0.35{let r=q*7.+0.4;let m=Mat4::from_translation(p+Vec3::Y*r*0.4)*Mat4::from_rotation_y(t*5.+k as f32);self.g.cube(m,Vec3::ZERO,Vec3::splat(r*(1.-q)),c(255,150,30,255));
for j in 0..10{let a=j as f32*0.628;self.g.cube(m,vec3(a.cos()*r,(q*9.-q*q*20.)+(j%3) as f32*0.3,a.sin()*r),Vec3::splat(0.22),if j%2==0{c(255,220,90,255)}else{c(70,70,75,255)})}}}}
fn cinematic(&mut self){let t=self.cycle;let shot=(t/SHOT) as usize%4;let u=t%SHOT;let k=u/SHOT;let e=k*k*(3.-2.*k);let mid=self.world.mid;let road=-64.;
let(eye,at,fov)=match shot{0=>(vec3(mid.x-105.+e*55.,52.-e*24.,mid.z+80.-e*45.),vec3(mid.x,4.,mid.z),62.),
1=>{let lead=self.spot(-14.+u*2.2,road);(lead+vec3(6.-e*2.,1.2+e*1.6,2.4-e*4.),lead+vec3(-3.,1.3,0.),58.)}
2=>{let a=0.6+e*1.9;(vec3(mid.x+a.cos()*(52.-e*10.),22.+e*10.,mid.z+a.sin()*(52.-e*10.)),vec3(mid.x,6.,mid.z),66.)}
_=>(self.spot(-30.+e*11.,road+1.6-e*3.2)+Vec3::Y*(5.-e*2.4),self.spot(4.,road)+Vec3::Y*1.2,52.)};
let shake=if shot==3{vec3((t*43.).sin(),(t*57.).cos(),0.)*0.035*(1.-(t*0.55%0.37)*2.).max(0.)}else{Vec3::ZERO};
self.scene3d(eye+shake,(at-eye).normalize(),fov,false);let(w,h)=(screen_width(),screen_height());
for i in 0..60{let n=i as f32;let x=((n*137.31).sin()*0.5+0.5)*w+(t*0.7+n).sin()*s(30.);let y=h-((t*(20.+(n*7.)%40.)+n*53.)%720.)*u_();draw_rectangle(x,y,s(3.),s(3.),c(255,150+(i%5) as u8*20,40,150));}
for i in 0..24{let a=(24-i) as f32*7.;draw_rectangle(i as f32*s(26.),0.,s(26.),h,c(0,0,0,a as u8));}
let fade=(1.-u/0.7).max((u-SHOT+0.7)/0.7).clamp(0.,1.);draw_rectangle(0.,0.,w,h,c(0,0,0,(fade*255.) as u8));
let bar=s(54.)*(self.t/0.8).min(1.);draw_rectangle(0.,0.,w,bar,BLACK);draw_rectangle(0.,h-bar,w,bar,BLACK);}
fn orbit(&mut self,zoom:f32){let w=&self.world;let r=w.radius*(1.25-0.5*zoom);let a=get_time() as f32*0.16;let e=vec3(w.mid.x+a.cos()*r,58.-36.*zoom,w.mid.z+a.sin()*r);let d=(vec3(w.mid.x,2.,w.mid.z)-e).normalize();self.scene3d(e,d,55.,false)}
fn camera(&mut self){let Some(m)=&self.m else{return};let p=&m.a[0];let mut e=p.eye();if self.st.bob{e.y+=p.bob.sin().abs()*0.03}let f=self.st.fov as f32;let fov=f+(f*W[p.weapon].fov/70.-f)*p.ads;let d=fwd(p.yaw,p.pitch);self.scene3d(e,d,fov,true)}
fn cmd(&mut self,dt:f32)->Cmd{let p=&self.pad;let k=is_key_down;let mut o=Cmd::default();let ads=self.m.as_ref().map_or((0.,0),|m|(m.a[0].ads,m.a[0].weapon));let zoom=1.+(W[ads.1].fov/70.-1.)*ads.0;
let now:Vec2=mouse_position().into();let md=now-self.mouse;self.mouse=now;
o.look=vec2(md.x,-md.y)*0.0022*self.st.sens*zoom;o.look+=vec2(p.r.x,p.r.y*if self.st.invert{-0.7}else{0.7})*p.r.length()*3.4*self.st.psens*zoom*dt;
let ax=|a,b|k(a) as i32 as f32-k(b) as i32 as f32;o.mv=(vec2(ax(KeyCode::D,KeyCode::A),ax(KeyCode::W,KeyCode::S))+p.l).clamp_length_max(1.);
if p.hit(L3){self.sprint=true}if p.l.y<0.3{self.sprint=false}
o.fire=is_mouse_button_down(MouseButton::Left)||p.held(RT);o.tap=is_mouse_button_pressed(MouseButton::Left)||p.hit(RT);o.aim=is_mouse_button_down(MouseButton::Right)||p.held(LT);
o.nade=is_key_pressed(KeyCode::G)||p.hit(RB);o.jump=is_key_pressed(KeyCode::Space)||p.hit(A);o.up=k(KeyCode::Space)||p.held(A);o.sprint=k(KeyCode::LeftShift)||self.sprint;o.reload=is_key_pressed(KeyCode::R)||p.hit(X);
for(i,(key,d))in[(KeyCode::Key1,DU),(KeyCode::Key2,DR),(KeyCode::Key3,DD),(KeyCode::Key4,DL),(KeyCode::Key5,0),(KeyCode::Key6,0)].into_iter().enumerate(){if is_key_pressed(key)||p.hit(d){o.slot=Some(i)}}
let wheel=mouse_wheel().1;o.cycle=if wheel>0.||p.hit(Y){1}else if wheel<0.||p.hit(LB){-1}else{0};o}
fn hud(&mut self){let Some(m)=&self.m else{return};let(w,h)=(screen_width(),screen_height());let(cx,cy)=(w/2.,h/2.);let p=&m.a[0];let wd=&W[p.weapon];
if p.weapon==2&&p.ads>0.85&&p.alive{let r=h*0.45;for i in 0..64{let a=|k:i32,d:f32|{let t=k as f32/64.*6.2832;vec2(cx+t.cos()*d,cy+t.sin()*d)};draw_triangle(a(i,r),a(i,w+h),a(i+1,w+h),BLACK);draw_triangle(a(i,r),a(i+1,w+h),a(i+1,r),BLACK);}draw_line(cx-r,cy,cx+r,cy,1.,BLACK);draw_line(cx,cy-r,cx,cy+r,1.,BLACK);draw_circle(cx,cy,2.,RED);}
else if p.alive{let g=s(6.)+(wd.spread+(wd.aspread-wd.spread)*p.ads)*400.*u();let col=c(255,255,255,220);for(x,y,a,b)in[(cx-g-s(9.),cy-1.,s(9.),2.),(cx+g,cy-1.,s(9.),2.),(cx-1.,cy-g-s(9.),2.,s(9.)),(cx-1.,cy+g,2.,s(9.))]{rect(x,y,a,b,col)}}
if p.hit>0.{let col=if p.head>0.{c(255,60,60,255)}else{WHITE};let d=s(10.);for(x,y)in[(-1.,-1.),(1.,-1.),(-1.,1.),(1.,1.)]{draw_line(cx+x*d,cy+y*d,cx+x*d/2.,cy+y*d/2.,2.,col)}}
self.g.camera(p.eye(),fwd(p.yaw,p.pitch),{let f=self.st.fov as f32;f+(f*wd.fov/70.-f)*p.ads});
for(i,a)in m.a.iter().enumerate().skip(1){if !a.alive{continue}let top=a.pos+vec3(0.,2.3,0.);let to=top-p.eye();let l=to.length();if l>40.||self.world.raycast(p.eye(),to/l,l).is_some(){continue}let Some(q)=self.g.project(top)else{continue};
let ally=a.team==p.team;let bw=s(60.);rect(q.x-bw/2.,q.y,bw,s(6.),c(0,0,0,160));rect(q.x-bw/2.,q.y,bw*a.hp/100.,s(6.),if ally{c(90,160,255,255)}else{c(230,60,60,255)});let n=m.name_of(i);text(&n,q.x-width(&n,16.)/2.,q.y-s(16.),16.,if ally{c(170,210,255,255)}else{c(255,170,170,255)});}
if let Some(d)=m.rocket{if let Some(q)=self.g.project(d+Vec3::Y*2.){let l=format!("ROCKET LAUNCHER {}m",d.distance(p.pos) as i32);text(&l,q.x-width(&l,18.)/2.,q.y,18.,c(255,165,50,255))}}
for &(d,h)in &m.drops{let t=d+Vec3::Y*(h+2.5);if let Some(q)=self.g.project(t){let l=format!("PACKAGE {}m",d.distance(p.pos) as i32);text(&l,q.x-width(&l,18.)/2.,q.y,18.,c(255,120,220,255))}}
if m.note.1>0.{center(&m.note.0,h-s(130.),22.,gold())}
self.minimap(m,w-s(196.),s(10.),s(186.));
rect(s(24.),h-s(70.),s(260.)*p.armor/100.,s(10.),c(70,140,255,255));text(&format!("GRENADES {}{}",p.nades,if p.boost>0.{format!("    BOOST {}s",p.boost.ceil())}else{String::new()}),s(24.),h-s(98.),20.,gold());
if p.hurt>0.{rect(0.,0.,w,h,c(200,0,0,((p.hurt/0.45).clamp(0.,1.)*110.) as u8))}
rect(s(24.),h-s(54.),s(260.),s(26.),c(0,0,0,140));rect(s(26.),h-s(52.),s(256.)*p.hp/100.,s(22.),if p.hp>30.{c(60,200,80,255)}else{c(220,50,50,255)});text(&format!("{}",p.hp.ceil()),s(34.),h-s(50.),20.,WHITE);
text(&format!("{}",p.mag[p.weapon]),w-s(190.),h-s(80.),52.,WHITE);text(&format!("/ {}",p.res[p.weapon]),w-s(105.),h-s(62.),30.,LIGHTGRAY);text(wd.name,w-s(190.),h-s(102.),20.,gold());
if p.reload>0.{center("RELOADING",cy+s(70.),22.,gold())}
for i in 0..if p.rocket{6}else{5}{text(&format!("{} {}",i+1,W[i].name),cx-s(300.)+i as f32*s(104.),h-s(30.),18.,if i==p.weapon{gold()}else{GRAY})}
rect(cx-s(270.),s(10.),s(540.),s(46.),c(0,0,0,150));
if m.solo(){let t=m.left.ceil() as i32;center(&format!("TIME  {:02}:{:02}",t/60,t%60),s(22.),28.,WHITE);text(&format!("KILLS  {}",p.kills),cx-s(255.),s(24.),24.,gold());}
else{text(&format!("BLUE  {}",m.score[0]),cx-s(255.),s(22.),28.,c(120,180,255,255));let r=format!("RED  {}",m.score[1]);text(&r,cx+s(255.)-width(&r,28.),s(22.),28.,c(255,120,120,255));center(&format!("FIRST TO {}",m.target),s(25.),20.,WHITE);}
for(i,(t,life,head))in m.feed.iter().enumerate(){let mut col=if *head{c(255,200,120,255)}else{WHITE};col.a=(life/1.5).min(1.);text(t,w-width(t,18.)-s(16.),s(206.)+i as f32*s(22.),18.,col)}
if self.st.show{text(&format!("{} FPS  {}",get_fps(),QN[self.st.q]),s(20.),s(64.),18.,GREEN)}
if !p.alive{rect(0.,0.,w,h,c(0,0,0,120));center("ELIMINATED",h/3.,60.,WHITE);center(&format!("RESPAWNING IN {}",p.respawn.ceil().max(1.)),h/3.+s(80.),30.,gold());}}
fn minimap(&self,m:&Match,x:f32,y:f32,z:f32){rect(x-2.,y-2.,z+4.,z+4.,c(0,0,0,180));if let Some(t)=self.world.mini{draw_texture_ex(&Texture2D::from_miniquad_texture(t),x,y,WHITE,DrawTextureParams{dest_size:Some(vec2(z,z)),..Default::default()})}
let at=|p:Vec3|vec2(x,y)+self.world.uv(p).clamp(Vec2::ZERO,Vec2::ONE)*z;let me=&m.a[0];
for a in m.a.iter().skip(1){if a.alive&&(a.team==me.team||a.flash>0.){let q=at(a.pos);draw_circle(q.x,q.y,s(2.5),if a.team==me.team{c(60,140,255,255)}else{RED})}}
for d in &m.drops{let q=at(d.0);rect(q.x-s(4.),q.y-s(4.),s(8.),s(8.),c(255,80,200,255))}
if let Some(p)=m.rocket{let q=at(p);draw_circle(q.x,q.y,s(4.5),ORANGE);}
let q=at(me.pos);let f=vec2(me.yaw.sin(),-me.yaw.cos());let r=vec2(-f.y,f.x);draw_triangle(q+f*s(9.),q-f*s(5.)+r*s(5.),q-f*s(5.)-r*s(5.),gold());}
fn table(&self,y:f32,step:f32){let Some(m)=&self.m else{return};let x=screen_width()/2.-s(330.);
for(t,dx)in[("PLAYER",0.),("TEAM",260.),("KILLS",430.),("DEATHS",560.)]{text(t,x+s(dx),y,18.,LIGHTGRAY)}
let mut o=m.standings();if o.len()>20{let me=o.iter().position(|&i|i==0).unwrap_or(0);o.truncate(20);if me>=20{o[19]=0}}for(r,i)in o.into_iter().enumerate(){let a=&m.a[i];let y=y+s(28.)+r as f32*s(step);let team=if m.solo(){("SOLO",WHITE)}else if a.team==0{("BLUE",c(120,180,255,255))}else{("RED",c(255,120,120,255))};
text(&m.name_of(i),x,y,17.,if i==0{gold()}else{WHITE});text(team.0,x+s(260.),y,17.,team.1);text(&a.kills.to_string(),x+s(430.),y,17.,WHITE);text(&a.deaths.to_string(),x+s(560.),y,17.,WHITE);}}
fn start(&mut self,node:usize){self.m=Some(Match::new(&self.world,self.mode,self.diff,TARGETS[self.tgt],TIMES[self.time],node,self.st.name.clone()));self.perf=(0.,0,0.,0.);self.go(Sc::Play,0)}
fn deploy(&mut self){let w=&self.world;let ar=arena(w,self.mode);let side=(self.mode!=2).then_some(0);let cand:Vec<usize>=w.spawns.iter().copied().filter(|&u|in_arena(w,w.pos(u),ar,side)).collect();let cand:Vec<usize>=cand.iter().copied().step_by((cand.len()/800).max(1)).collect();let mut out:Vec<usize>=World::pick(&cand).into_iter().collect();
while !out.is_empty()&&out.len()<10{let score=|u:usize|out.iter().map(|&o|w.pos(o).distance_squared(w.pos(u))).fold(1e12,f32::min);let Some(&b)=cand.iter().max_by(|&&a,&&b|score(a).total_cmp(&score(b)))else{break};out.push(b)}
self.spots=out;self.go(Sc::Deploy,0)}
fn panel(&self,w:f32){rect(0.,0.,s(w),screen_height(),c(0,0,0,175))}
fn frame(&mut self,dt:f32){
let(w,h)=(screen_width(),screen_height());self.pad.poll();self.ui.moved=mouse_delta_position().length_squared()>0.;self.t+=dt;self.msg.1-=dt;self.sfx.vol=self.st.vol as f32/100.;
if is_key_pressed(KeyCode::F11){self.full=!self.full;set_fullscreen(self.full)}
let btn=|x:f32,y:f32,bw:f32,bh:f32|Rect::new(s(x),s(y),s(bw),s(bh));let mid=|y:f32,bw:f32,bh:f32|Rect::new(w/2.-s(bw)/2.,s(y),s(bw),s(bh));
match self.sc{
Sc::Home=>{self.cycle+=dt;if self.cycle>SHOT*4.{self.cycle=0.;self.need((self.world.id+1)%4)}self.cinematic();
let slide=(1.-(self.t/0.9).min(1.)).powi(3)*s(500.);let x=s(70.)-slide;let pulse=1.+(get_time() as f32*2.).sin()*0.012;
for k in(1..5).rev(){text("BLOCK",x+s(k as f32*1.6),s(86.)+s(k as f32*1.6),112.*pulse,c(150,60,0,110));text("VILLAGE",x+s(k as f32*1.6),s(176.)+s(k as f32*1.6),112.*pulse,c(150,60,0,110));}
text("BLOCK",x,s(86.),112.*pulse,WHITE);text("VILLAGE",x,s(176.),112.*pulse,gold());rect(x,s(284.),s(360.)*(self.t/1.4).min(1.),s(4.),gold());
text(MAPS[self.world.id].1,x,s(300.),28.,WHITE);text("Made by Habibig04   |   github.com/Habibig04",x,h-s(84.),18.,LIGHTGRAY);
self.ui.nav(5,&self.pad);let n=format!("PLAYER NAME:  {}",self.st.name);
for(i,l)in["PLAY","VEHICLE DEATHMATCH",&n,"SETTINGS","QUIT"].iter().enumerate(){if self.ui.item(i,Rect::new(s(70.)-(1.-((self.t-i as f32*0.12)/0.7).clamp(0.,1.)).powi(3)*s(520.),s(342.+i as f32*58.),s(380.),s(48.)),l,"","",&self.pad)!=0{match i{0=>self.go(Sc::Map,self.map),1=>{self.go(Sc::Vdm,0);self.vdm=Some(Box::new(vdm::Vdm::new()))}2=>{self.name=self.st.name.clone();self.go(Sc::Name,0)}3=>{self.ret=Sc::Home;self.go(Sc::Set,0)}_=>self.quit=true}return}}
center(if self.pad.connected(){"CONTROLLER READY   Sticks move/look   RT shoot   LT aim   A jump   X reload   Y/LB weapons   RB grenade   BACK scores   START pause"}else{"WASD move   SHIFT sprint   SPACE jump   LMB shoot   RMB aim   R reload   1-6 weapons   G grenade   TAB scores   ESC pause"},h-s(36.),18.,LIGHTGRAY);}
Sc::Vdm=>{let st=&self.st;if let Some(v)=&mut self.vdm{if v.frame(dt,&mut self.g,&self.pad,&self.sfx,(st.sens,st.psens),st.scale){self.vdm=None;self.go(Sc::Home,1)}}}
Sc::Map=>{self.ui.nav(5,&self.pad);if self.ui.sel<4{self.need(self.ui.sel)}self.orbit((self.t/7.).min(1.));self.panel(560.);text("CHOOSE A MAP",s(40.),s(40.),36.,WHITE);
for i in 0..4{if self.ui.item(i,btn(40.,120.+i as f32*104.,480.,88.),MAPS[i].1,MAPS[i].2,"",&self.pad)!=0{self.map=i;self.need(i);self.go(Sc::Mode,self.mode);return}}
if self.ui.item(4,btn(40.,540.,480.,56.),"BACK","","",&self.pad)!=0||self.pad.back(){self.go(Sc::Home,0)}}
Sc::Mode=>{self.orbit(0.8);self.panel(620.);text(MAPS[self.map].1,s(40.),s(36.),34.,gold());self.ui.nav(7,&self.pad);
for i in 0..4{let t=if self.mode==i{format!("> {}",MODES[i].0)}else{MODES[i].0.into()};if self.ui.item(i,btn(40.,90.+i as f32*88.,540.,78.),&t,MODES[i].1,"",&self.pad)!=0{self.mode=i;if i==3&&self.tgt<6{self.tgt=6}}}
let solo=self.mode==2;let v=if solo{format!("< {} MIN >",TIMES[self.time])}else{format!("< {} >",TARGETS[self.tgt])};let d=self.ui.item(4,btn(40.,448.,540.,56.),if solo{"TIME LIMIT"}else{"POINTS TO WIN"},"",&v,&self.pad);
if d!=0{if solo{self.time=(self.time as i32+d).clamp(0,3) as usize}else{self.tgt=(self.tgt as i32+d).clamp(0,7) as usize}}
if self.ui.item(5,btn(40.,520.,540.,56.),"CONTINUE","","",&self.pad)!=0{self.go(Sc::Diff,self.diff);return}
if self.ui.item(6,btn(40.,592.,540.,52.),"BACK","","",&self.pad)!=0||self.pad.back(){self.go(Sc::Map,self.map)}}
Sc::Diff=>{self.orbit(0.8);self.panel(620.);text("DIFFICULTY",s(40.),s(36.),34.,gold());self.ui.nav(5,&self.pad);
for i in 0..4{if self.ui.item(i,btn(40.,130.+i as f32*96.,540.,82.),DIFF[i].0,DIFF[i].1,"",&self.pad)!=0{self.diff=i;self.go(Sc::Load,0);return}}
if self.ui.item(4,btn(40.,520.,540.,52.),"BACK","","",&self.pad)!=0||self.pad.back(){self.go(Sc::Mode,self.mode)}}
Sc::Load=>{if let Some(t)=&self.title{draw_texture_ex(t,0.,0.,WHITE,DrawTextureParams{dest_size:Some(vec2(w,h)),..Default::default()})}rect(0.,0.,w,h,c(5,8,15,170));
center("LOADING",h/5.,56.,WHITE);center(MAPS[self.map].1,h/5.+s(80.),34.,gold());center(MODES[self.mode].0,h/5.+s(128.),24.,LIGHTGRAY);center(&format!("DIFFICULTY  {}",DIFF[self.diff].0),h/2.,30.,c(255,120,120,255));
let k=(self.t/1.6).min(1.);rect(w/2.-s(300.),h*0.6,s(600.),s(22.),c(40,40,50,255));rect(w/2.-s(300.),h*0.6,s(600.)*k,s(22.),c(255,190,60,255));center(TIPS[(get_time()/2.5) as usize%TIPS.len()],h-s(90.),22.,LIGHTGRAY);
if k>=1.{self.need(self.map);self.deploy()}}
Sc::Deploy=>{self.orbit(0.6);rect(0.,0.,w,h,c(0,0,0,150));center("CHOOSE YOUR DROP ZONE",s(30.),40.,WHITE);center("Your team starts on the west side.",s(84.),20.,LIGHTGRAY);
let n=self.spots.len();if n==0{self.msg=("NO DROP ZONES FOUND".into(),3.);self.go(Sc::Home,0);return}self.ui.nav(n,&self.pad);
let(rx,ry,rs)=(s(60.),s(150.),s(480.));rect(rx,ry,rs,rs,c(0,0,0,170));if let Some(t)=self.world.mini{draw_texture_ex(&Texture2D::from_miniquad_texture(t),rx,ry,WHITE,DrawTextureParams{dest_size:Some(vec2(rs,rs)),..Default::default()})}let(mid_,rad)=(self.world.mid,self.world.radius);let m:Vec2=mouse_position().into();let click=is_mouse_button_pressed(MouseButton::Left);let mut pick=None;
for(i,&u_)in self.spots.iter().enumerate(){let p=self.world.pos(u_);let q=vec2(rx+(p.x-mid_.x+rad)/(2.*rad)*rs,ry+(p.z-mid_.z+rad)/(2.*rad)*rs);if m.distance(q)<s(12.){self.ui.sel=i;if click{pick=Some(u_)}}draw_circle(q.x,q.y,s(if self.ui.sel==i{9.}else{6.}),if self.ui.sel==i{gold()}else{c(120,200,255,255)});text(&(i+1).to_string(),q.x+s(9.),q.y-s(9.),16.,WHITE);}
for i in 0..n{if self.ui.item(i,Rect::new(w-s(380.),s(150.+i as f32*46.),s(340.),s(40.)),&format!("DROP ZONE {}",i+1),"","",&self.pad)!=0{pick=Some(self.spots[i])}}
if pick.is_none()&&click&&Rect::new(rx,ry,rs,rs).contains(m){let t=vec2(mid_.x-rad+(m.x-rx)/rs*2.*rad,mid_.z-rad+(m.y-ry)/rs*2.*rad);let wd=&self.world;let d=|u:usize|{let p=wd.pos(u);vec2(p.x,p.z).distance_squared(t)};pick=cand_(wd,self.mode).iter().copied().min_by(|&a,&b|d(a).total_cmp(&d(b)));}
if let Some(u_)=pick{self.start(u_)}else if self.pad.back(){self.go(Sc::Home,0)}}
Sc::Play=>{let lost=self.pad.lost;if is_key_pressed(KeyCode::Escape)||self.pad.hit(START)||lost{if lost{self.msg=("CONTROLLER DISCONNECTED".into(),4.)}self.go(Sc::Pause,0);self.camera();return}
let cmd=self.cmd(dt);if let Some(m)=&mut self.m{m.update(&self.world,dt,&cmd,&self.sfx)}
let p=&mut self.perf;p.0+=dt;p.1+=1;p.2+=dt;p.3-=dt;if p.0>=3.{let fps=p.1 as f32/p.0;p.0=0.;p.1=0;let cap=FPS[self.st.fps];if self.st.auto&&p.3<=0.&&p.2>6.&&fps<40.&&(cap==0||cap>40)&&self.st.q>0{p.3=8.;self.st.q-=1;self.st.scale=QS[self.st.q];self.msg=(format!("PERFORMANCE MODE  {}",QN[self.st.q]),2.5)}}
self.camera();self.hud();if is_key_down(KeyCode::Tab)||self.pad.held(BACK){rect(w/2.-s(380.),s(70.),s(760.),s(580.),c(0,0,0,215));self.table(s(90.),24.)}
if self.m.as_ref().map_or(false,|m|m.over){self.go(Sc::End,0)}}
Sc::Pause=>{self.camera();rect(0.,0.,w,h,c(0,0,0,160));center("PAUSED",h/4.,60.,WHITE);if self.pad.back()||self.pad.hit(START){self.go(Sc::Play,0);return}self.ui.nav(3,&self.pad);
for(i,l)in["RESUME","SETTINGS","QUIT TO MENU"].iter().enumerate(){if self.ui.item(i,mid(360.+i as f32*72.,360.,56.),l,"","",&self.pad)!=0{match i{0=>self.go(Sc::Play,0),1=>{self.ret=Sc::Pause;self.go(Sc::Set,0)}_=>{self.m=None;self.go(Sc::Home,0)}}return}}}
Sc::Set=>{if self.ret==Sc::Pause{self.camera()}else{self.orbit(0.2)}rect(0.,0.,w,h,c(0,0,0,170));center("SETTINGS",s(36.),44.,WHITE);self.ui.nav(15,&self.pad);
let st=&self.st;let on=|b:bool|if b{"ON"}else{"OFF"}.to_string();
let rows=[("MOUSE SENSITIVITY",format!("{:.2}",st.sens)),("CONTROLLER SENSITIVITY",format!("{:.2}",st.psens)),("INVERT CONTROLLER Y",on(st.invert)),("FIELD OF VIEW",st.fov.to_string()),("GRAPHICS PRESET",QN[st.q].into()),("RENDER SCALE",format!("{}%",st.scale)),("FPS LIMIT",if st.fps==0{"VSYNC".into()}else{FPS[st.fps].to_string()}),("MASTER VOLUME",format!("{}%",st.vol)),("VIEW BOBBING",on(st.bob)),("SHOW FPS",on(st.show)),("AUTO PERFORMANCE",on(st.auto)),("FULLSCREEN",on(self.full)),("RESET TO DEFAULTS","A / ENTER".into()),("QUIT GAME","A / ENTER".into()),("BACK","".into())];
for(i,(n,v))in rows.iter().enumerate(){let d=self.ui.item(i,mid(90.+i as f32*40.,660.,36.),n,"",v,&self.pad);if d==0{continue}let f=d as f32;let st=&mut self.st;
match i{0=>st.sens+=0.05*f,1=>st.psens+=0.1*f,2=>st.invert^=true,3=>st.fov+=d,4=>{st.q=(st.q as i32+d).rem_euclid(4) as usize;st.scale=QS[st.q]}5=>st.scale=(st.scale as i32+5*d).max(0) as u32,6=>st.fps=(st.fps as i32+d).rem_euclid(5) as usize,7=>st.vol=(st.vol as i32+5*d).max(0) as u32,8=>st.bob^=true,9=>st.show^=true,10=>st.auto^=true,11=>{self.full^=true;set_fullscreen(self.full)}12=>*st=St{name:st.name.clone(),..Default::default()},13=>self.quit=true,_=>{self.st.save();self.go(self.ret,1);return}}self.st.clamp();}
if self.pad.back(){self.st.save();self.go(self.ret,1)}}
Sc::End=>{self.orbit(0.6);rect(0.,0.,w,h,c(0,0,0,190));if let Some(m)=&self.m{let(t,col)=if m.solo(){(if m.winner==0{"YOU WIN".into()}else{format!("{} WINS",m.name_of(m.winner))},gold())}else if m.winner==0{("BLUE TEAM WINS".into(),c(120,180,255,255))}else{("RED TEAM WINS".into(),c(255,120,120,255))};center(&t,s(30.),56.,col);
center(&if m.solo(){format!("{} KILLS ON THE CLOCK",m.a[m.winner].kills)}else{format!("BLUE {}   -   {} RED",m.score[0],m.score[1])},s(96.),26.,WHITE);}
self.table(s(132.),21.);if self.pad.left(){self.ui.sel=0}if self.pad.right(){self.ui.sel=1}self.ui.nav(2,&self.pad);
if self.ui.item(0,Rect::new(w/2.-s(360.),h-s(100.),s(340.),s(56.)),"PLAY AGAIN","","",&self.pad)!=0{self.deploy();return}
if self.ui.item(1,Rect::new(w/2.+s(20.),h-s(100.),s(340.),s(56.)),"MAIN MENU","","",&self.pad)!=0||self.pad.back(){self.m=None;self.go(Sc::Home,0)}}
Sc::Name=>{clear_background(c(20,25,40,255));center("PLAYER NAME",h/4.,50.,WHITE);
while let Some(ch)=get_char_pressed(){if(ch.is_ascii_alphanumeric()||" _-".contains(ch))&&self.name.len()<12{self.name.push(ch)}}
if is_key_pressed(KeyCode::Backspace)||self.pad.hit(DL){self.name.pop();}
if self.pad.hit(DR)&&self.name.len()<12{self.name.push('A')}
let step=self.pad.hit(DU) as i32-self.pad.hit(DD) as i32;if step!=0{const L:&str="ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_- ";let i=self.name.pop().and_then(|ch|L.find(ch.to_ascii_uppercase())).unwrap_or(0) as i32;self.name.push(L.as_bytes()[(i+step).rem_euclid(L.len() as i32) as usize] as char)}
center(&format!("{}{}",self.name,if get_time().fract()<0.5{"_"}else{" "}),h/2.-s(20.),40.,gold());center("ENTER / A to save    ESC / B to cancel",h/2.+s(60.),20.,LIGHTGRAY);center("Controller: D-pad up/down picks a letter, right adds, left deletes",h/2.+s(90.),18.,GRAY);
if self.pad.ok(){self.st.name=self.name.trim().into();self.st.clamp();self.st.save();self.go(Sc::Home,2)}else if self.pad.back(){self.go(Sc::Home,2)}}}
if self.msg.1>0.{center(&self.msg.0,screen_height()/4.+s(40.),26.,gold())}}}
fn assets()->String{let exe=std::env::current_exe().ok().and_then(|p|p.parent().map(|d|d.to_path_buf())).unwrap_or_default();
[exe.join("assets"),"assets".into(),exe.join("../../assets")].into_iter().find(|p|p.join("ui/title.png").exists()).unwrap_or_else(||exe.join("assets")).to_string_lossy().into_owned()}
fn conf()->Conf{Conf{window_title:"Block Village".into(),window_width:1280,window_height:720,platform:Platform{swap_interval:Some(1),..Default::default()},..Default::default()}}
#[macroquad::main(conf)]
async fn main(){
macroquad::rand::srand(std::time::UNIX_EPOCH.elapsed().map_or(1,|d|d.as_nanos() as u64));prevent_quit();
let chars:Vec<char>=(32u8..127).map(char::from).collect();for f in FS{get_default_font().populate_font_cache(&chars,f);}
clear_background(BLACK);label("Loading...",40.,60.,32.,WHITE);next_frame().await;
let root=assets();let g=Gfx::new();let st=St::load();let title=std::fs::read(format!("{root}/ui/title.png")).ok().map(|b|Texture2D::from_file_with_format(&b,None));let world=World::load(0,&root,&g);
let mut game=Game{sfx:Sfx::new().await,pad:Pad::new(),world,m:None,vdm:None,title,sc:Sc::Home,ret:Sc::Home,ui:Ui{sel:0,moved:false},map:0,mode:0,diff:1,tgt:2,time:1,t:0.,cycle:0.,msg:(String::new(),0.),perf:(0.,0,0.,0.),name:String::new(),spots:vec![],full:false,quit:false,mouse:Vec2::ZERO,sprint:false,root,st,g};
while !game.quit&&!is_quit_requested(){let t=get_time();game.frame(get_frame_time().min(0.05));let cap=FPS[game.st.fps];if cap>0{let left=1./cap as f64-(get_time()-t);if left>0.{std::thread::sleep(std::time::Duration::from_secs_f64(left))}}next_frame().await}
game.st.save();}
fn cand_(w:&World,mode:usize)->Vec<usize>{let ar=arena(w,mode);let side=(mode!=2).then_some(0);w.spawns.iter().copied().filter(|&u|in_arena(w,w.pos(u),ar,side)).collect()}

use crate::gfx::Gfx;
use crate::input::*;
use crate::sim::{Sfx,fwd,frange,BOOM,CLICK,HURT,HIT,KILL};
use crate::{c,center,gold,rect,s,text,width};
use macroquad::prelude::*;
const RUN:f32=3500.;const LINE:f32=240.;const HALF:f32=14.;const INTRO:f32=13.;
#[derive(PartialEq,Clone,Copy)]enum Ph{Intro,Role,Count,Play,Pause,End}
#[derive(Clone)]struct Car{x:f32,d:f32,v:f32,vx:f32,steer:f32,team:usize,hp:f32,max:f32,dead:f32,spin:f32,aim:f32,pitch:f32,cd:f32,lane:f32,think:f32,flash:f32,pace:f32}
struct Heli{p:Vec3,v:Vec3,team:usize,hp:f32,dead:f32,cd:f32,phase:f32,yaw:f32}
struct Msl{p:Vec3,v:Vec3,team:usize,dmg:f32,life:f32,tg:Option<usize>}
pub struct Vdm{ph:Ph,back:Ph,t:f32,role:usize,sel:usize,chase:bool,yaw:f32,pitch:f32,cars:Vec<Car>,helis:Vec<Heli>,msl:Vec<Msl>,parts:Vec<(Vec3,Vec3,f32,f32,Color)>,trc:Vec<(Vec3,Vec3,f32,Color)>,obs:Vec<(f32,f32,bool)>,heat:f32,hot:bool,lock:(Option<usize>,f32),strike:f32,msg:(String,f32),winner:usize,kills:[i32;2],mouse:Vec2,shake:f32,hurt:f32}
fn hash(n:i32)->f32{((n as f32*127.1).sin()*43758.55).rem_euclid(1.)}
fn cpos(c:&Car)->Vec3{vec3(c.x,0.,-c.d)}
fn cyaw(c:&Car)->f32{(c.vx/c.v.max(8.)).atan()}
fn cmat(c:&Car,t:f32)->Mat4{let b=(t*23.+c.x).sin()*0.012*(c.v/30.)+(t*9.+c.d*0.1).sin()*0.008;Mat4::from_translation(cpos(c)+Vec3::Y*b)*Mat4::from_rotation_y(-cyaw(c))*Mat4::from_rotation_z(c.steer*c.v*0.0016)}
fn h(x:u32)->Color{c((x>>16) as u8,(x>>8) as u8,x as u8,255)}
fn ray_box(o:Vec3,d:Vec3,lo:Vec3,hi:Vec3)->Option<f32>{let(a,b)=((lo-o)/d,(hi-o)/d);let(n,f)=(a.min(b).max_element(),a.max(b).min_element());(f>=n.max(0.)).then_some(n.max(0.))}
impl Vdm{
pub fn new()->Vdm{
let mut cars=vec![];for i in 0..8{let team=i%2;let x=[-5.,5.,-10.,10.,-3.,3.,-9.,9.][i];let max=if i==0{1600.}else{900.};cars.push(Car{x,d:[14.,10.,0.,-4.,28.,24.,-18.,-22.][i],v:20.,vx:0.,steer:0.,team,hp:max,max,dead:0.,spin:0.,aim:0.,pitch:0.,cd:frange(0.,1.),lane:x,pace:frange(26.,31.),think:0.,flash:0.});}
let helis=(0..3).map(|i|Heli{p:vec3(i as f32*20.-20.,22.,-60.-i as f32*30.),v:Vec3::ZERO,team:(i>0) as usize,hp:420.,dead:0.,cd:frange(4.,9.),phase:i as f32*2.1,yaw:0.}).collect();
let obs=(0..90).map(|k|(hash(k*7+3)*22.-11.,LINE+180.+k as f32*36.+hash(k*13)*20.,hash(k*31)>0.5)).collect();
Vdm{ph:Ph::Intro,back:Ph::Play,t:0.,role:1,sel:1,chase:false,yaw:0.,pitch:0.,cars,helis,msl:vec![],parts:vec![],trc:vec![],obs,heat:0.,hot:false,lock:(None,0.),strike:0.,msg:(String::new(),0.),winner:0,kills:[0;2],mouse:Vec2::ZERO,shake:0.,hurt:0.}}
fn go(&mut self,p:Ph){self.ph=p;self.t=0.;let g=p==Ph::Play||p==Ph::Count;set_cursor_grab(g);show_mouse(!g);self.mouse=mouse_position().into();}
fn boom(&mut self,p:Vec3,n:i32,s:&Sfx){let me=cpos(&self.cars[0]);let d=p.distance(me);s.play(BOOM,(1.-d/140.).max(0.));self.shake=self.shake.max((1.-d/40.).max(0.));for i in 0..n{if self.parts.len()>1400{break}let v=vec3(frange(-9.,9.),frange(2.,13.),frange(-9.,9.));self.parts.push((p,v,frange(0.4,1.3),frange(0.2,0.8),h([0xffcc44,0xff7a1a,0xd8341a,0x444448,0x222226][i as usize%5])))}}
fn hurt_car(&mut self,i:usize,dmg:f32,by:usize,s:&Sfx){let c=&mut self.cars[i];if c.dead>0.||c.team==by{return}c.hp-=dmg;if i==0{self.hurt=self.hurt.max(if dmg>20.{0.5}else{0.12});if dmg>20.{s.play(HURT,0.8)}}if c.hp<=0.{c.hp=0.;c.dead=5.;let p=cpos(c)+Vec3::Y;let t=c.team;self.kills[1-t]+=1;self.boom(p,70,s);s.play(KILL,0.8);self.msg=(if i==0{"YOUR HUMVEE WAS DESTROYED".into()}else{format!("{} HUMVEE DESTROYED",["BLUE","RED"][t])},2.5);}}
fn hurt_heli(&mut self,i:usize,dmg:f32,by:usize,s:&Sfx){let x=&mut self.helis[i];if x.dead>0.||x.team==by{return}x.hp-=dmg;if x.hp<=0.{x.dead=18.;let p=x.p;let t=x.team;self.boom(p,90,s);self.msg=(format!("{} HELICOPTER DOWN",["BLUE","RED"][t]),2.5);}}
fn target_pos(&self,t:usize)->Option<Vec3>{if t<8{(self.cars[t].dead<=0.).then(||cpos(&self.cars[t])+Vec3::Y*1.4)}else{(self.helis[t-8].dead<=0.).then(||self.helis[t-8].p)}}
fn ray(&self,o:Vec3,d:Vec3,team:usize,max:f32)->(f32,Option<usize>){let(mut best,mut hit)=(max,None);
if d.y< -0.001{best=best.min(-o.y/d.y)}
for(i,c)in self.cars.iter().enumerate(){if c.team==team||c.dead>0.{continue}let p=cpos(c);if let Some(t)=ray_box(o,d,p+vec3(-1.7,0.2,-2.9),p+vec3(1.7,3.4,2.9)){if t<best{best=t;hit=Some(i)}}}
for(i,x)in self.helis.iter().enumerate(){if x.team==team||x.dead>0.{continue}if let Some(t)=ray_box(o,d,x.p-vec3(2.8,1.8,2.8),x.p+vec3(2.8,1.8,2.8)){if t<best{best=t;hit=Some(8+i)}}}(best,hit)}
fn eye(&self)->(Vec3,Vec3){let k=&self.cars[0];let m=cmat(k,get_time() as f32);let look=fwd(self.yaw+cyaw(k),self.pitch);
if self.chase{return(cpos(k)+vec3(-self.yaw.sin()*11.,(6.-self.pitch*6.).max(1.5),self.yaw.cos()*11.),look)}
if self.role==0{(m.transform_point3(vec3(-0.62,2.14,0.3)),look)}else{let pivot=m.transform_point3(vec3(0.,2.62,0.1)+Quat::from_rotation_y(-self.yaw)*vec3(0.,0.82,-0.55));(pivot-look*1.45+Vec3::Y*0.42,look)}}
fn sim(&mut self,dt:f32,pad:&Pad,sfx:&Sfx,sens:(f32,f32)){
let now:Vec2=mouse_position().into();let md=now-self.mouse;self.mouse=now;
self.yaw+=md.x*0.0022*sens.0+pad.r.x*2.8*sens.1*dt;self.pitch=(self.pitch-md.y*0.0022*sens.0+pad.r.y*1.9*sens.1*dt).clamp(-0.6,0.9);
if self.role==0&&!self.chase{self.yaw=self.yaw.clamp(-1.9,1.9)}
if is_key_pressed(KeyCode::F)||pad.hit(Y){self.role^=1;self.yaw=0.;self.pitch=0.;sfx.play(CLICK,1.);self.msg=(["YOU ARE DRIVING","YOU ARE ON THE GUN"][self.role].into(),1.5)}
if is_key_pressed(KeyCode::V)||pad.hit(BACK){self.chase^=true}
let k=|x|is_key_down(x);let pd=self.cars[0].d;
for i in 0..8{let player=i==0&&self.role==0;
if self.cars[i].dead>0.{let c=&mut self.cars[i];c.dead-=dt;c.v*=(1.-dt*1.5).max(0.);c.d+=c.v*dt;if c.dead<=0.{c.hp=c.max;c.v=24.;c.d-=15.;c.x=c.lane;}continue}
let(gas,turn);
if player{let mut g_=(k(KeyCode::W) as i32-k(KeyCode::S) as i32) as f32;if pad.held(RT){g_=1.}if pad.held(LT){g_=-1.}gas=g_;turn=((k(KeyCode::D) as i32-k(KeyCode::A) as i32) as f32+pad.l.x).clamp(-1.,1.);}
else{let(x,d,lane)=(self.cars[i].x,self.cars[i].d,self.cars[i].lane);self.cars[i].think-=dt;if self.cars[i].think<=0.{self.cars[i].think=frange(1.,3.);self.cars[i].lane=(lane+frange(-5.,5.)).clamp(-11.,11.)}
let mut want=self.cars[i].lane;if let Some(o)=self.obs.iter().find(|o|o.1>d&&o.1<d+35.&&(o.0-x).abs()<3.5){want=if o.0>0.{o.0-6.}else{o.0+6.}}turn=((want-x)*0.3).clamp(-1.,1.);
let target=self.cars[i].pace+((pd-d)*0.09).clamp(-7.,7.);let target=target.min(34.);gas=((target-self.cars[i].v)*0.3).clamp(-1.,1.);}
let c=&mut self.cars[i];c.steer+=(turn-c.steer)*(6.*dt).min(1.);c.v=(c.v+(if gas>0.{13.*gas}else{24.*gas})*dt-(if gas==0.{3.}else{0.})*dt).clamp(8.,if gas>0.{36.}else{c.v.max(8.)});
c.vx=c.steer*c.v.min(24.)*0.5;c.x+=c.vx*dt;c.d+=c.v*dt;c.spin+=c.v*dt/0.55;c.flash-=dt;c.cd-=dt;
if c.x.abs()>HALF-1.8{c.x=c.x.clamp(-HALF+1.8,HALF-1.8);c.v*=1.-dt*0.8;let p=vec3(c.x+c.x.signum()*1.6,0.6,-c.d);self.parts.push((p,vec3(-c.x.signum()*3.,frange(1.,4.),frange(2.,8.)),0.3,0.1,h(0xffdd66)));c.hp-=dt*25.;}
let(x,d,team)=(c.x,c.d,c.team);if let Some(j)=self.obs.iter().position(|o|(o.0-x).abs()<2.5&&(o.1-d).abs()<3.2){let o=self.obs.remove(j);self.cars[i].v*=0.45;let p=vec3(o.0,0.8,-o.1);for _ in 0..18{self.parts.push((p,vec3(frange(-6.,6.),frange(2.,8.),frange(-14.,-3.)),0.8,frange(0.2,0.45),h(0xc8c4b8)))}if i==0{self.shake=0.8;sfx.play(BOOM,0.4)}self.hurt_car(i,70.,1-team,sfx);}}
for i in 0..8{for j in i+1..8{let(dx,dd)=(self.cars[i].x-self.cars[j].x,self.cars[i].d-self.cars[j].d);if dx.abs()<3.&&dd.abs()<5.6&&self.cars[i].dead<=0.&&self.cars[j].dead<=0.{if (dx.abs()/3.)>(dd.abs()/5.6){let p=(3.-dx.abs())*0.5*if dx<0.{-1.}else{1.};self.cars[i].x+=p;self.cars[j].x-=p;}else{let p=(5.6-dd.abs())*0.5*if dd<0.{-1.}else{1.};self.cars[i].d+=p;self.cars[j].d-=p;let v=(self.cars[i].v+self.cars[j].v)*0.5;self.cars[i].v=v;self.cars[j].v=v;}}}}
for i in 0..8{let c=&self.cars[i];if c.dead>0.{continue}let from=cpos(c)+vec3(0.,3.5,0.);let(team,yc)=(c.team,cyaw(c));
if i==0&&self.role==1{self.cars[0].aim=self.yaw;self.cars[0].pitch=self.pitch;continue}
let best=(0..11).filter(|&t|{let tt=if t<8{self.cars[t].team}else{self.helis[t-8].team};tt!=team}).filter_map(|t|self.target_pos(t).map(|p|(t,p,p.distance(from)*if t>=8{1.4}else{1.}))).filter(|x|x.2<100.).min_by(|a,b|a.2.total_cmp(&b.2));
let Some((t,p,dist))=best else{continue};if dist<60.&&frange(0.,1.)<dt*3.{let side=if (p.x-from.x)>0.{1.45}else{-1.45};self.trc.push((cpos(&self.cars[i])+vec3(side,2.3,0.9),p+vec3(frange(-1.,1.),frange(-0.8,0.8),frange(-1.,1.)),0.06,h(0xfff0a0)));if frange(0.,1.)<0.4{if t<8{self.hurt_car(t,3.,team,sfx)}else{self.hurt_heli(t-8,3.,team,sfx)}}}let d=(p-from).normalize();let c=&mut self.cars[i];c.aim=d.x.atan2(-d.z)-yc;c.pitch=d.y.asin();
if c.cd<=0.{c.cd=frange(0.1,0.16)+if hash((self.t*2.) as i32+i as i32)>0.6{0.5}else{0.};c.flash=0.05;let hit=frange(0.,1.)<0.75-dist/220.;let end=if hit{p+vec3(frange(-1.,1.),frange(-0.6,0.6),0.)}else{p+vec3(frange(-4.,4.),frange(-2.,3.),frange(-4.,4.))};
self.trc.push((from+d*1.6,end,0.07,h(if team==0{0xaaddff}else{0xffaa66})));if i==0{sfx.play(0,0.25)}if hit{if t<8{self.hurt_car(t,5.,team,sfx)}else{self.hurt_heli(t-8,5.,team,sfx)}}}}
self.heat=(self.heat-dt*0.38).max(0.);if self.heat<0.3{self.hot=false}
let(eye,look)=self.eye();
if self.role==1&&self.cars[0].dead<=0.&&(is_mouse_button_down(MouseButton::Left)||pad.held(RT))&&!self.hot&&self.cars[0].cd<=0.{self.cars[0].cd=0.085;self.cars[0].flash=0.05;self.heat+=0.035;if self.heat>=1.{self.hot=true;self.msg=("GUN OVERHEATED".into(),1.5)}self.shake=self.shake.max(0.12);sfx.play(0,0.7);
let dir=(look+vec3(frange(-0.008,0.008),frange(-0.008,0.008),frange(-0.008,0.008))).normalize();let(t,hit)=self.ray(eye,dir,0,300.);let end=eye+dir*t;let muzzle=cmat(&self.cars[0],get_time() as f32).transform_point3(vec3(0.,3.45,0.1))+fwd(self.yaw+cyaw(&self.cars[0]),self.pitch)*2.;self.trc.push((muzzle,end,0.06,h(0xffee99)));
if let Some(j)=hit{sfx.play(HIT,0.6);if j<8{self.hurt_car(j,17.,0,sfx)}else{self.hurt_heli(j-8,15.,0,sfx)}}for _ in 0..3{self.parts.push((end,vec3(frange(-3.,3.),frange(0.,4.),frange(-3.,3.)),0.25,0.12,h(0xffd070)))}}
self.strike-=dt;let lasing=is_mouse_button_down(MouseButton::Right)||pad.held(RB)||(self.role==1&&pad.held(LT));
let aim=if lasing{(0..11).filter(|&t|if t<8{self.cars[t].team==1}else{self.helis[t-8].team==1}).filter_map(|t|self.target_pos(t).map(|p|(t,look.angle_between((p-eye).normalize())-(2.5/p.distance(eye)).atan()))).filter(|x|x.1<0.05).min_by(|a,b|a.1.total_cmp(&b.1)).map(|x|x.0)}else{None};
if aim.is_some()&&aim==self.lock.0{self.lock.1+=dt/1.1}else{self.lock=(aim,0.)}
if self.lock.1>=1.&&self.strike<=0.{if self.helis[0].dead<=0.{let p=self.helis[0].p;for o in [-2.2f32,2.2]{self.msl.push(Msl{p:p+vec3(o,-1.,0.),v:vec3(o*8.,6.,-30.),team:0,dmg:330.,life:6.,tg:self.lock.0});}self.strike=8.;self.lock.1=0.;sfx.play(1,0.9);self.msg=("AIR STRIKE INBOUND".into(),2.)}else{self.msg=("NO FRIENDLY HELICOPTER YET".into(),1.)}}
let lead=self.cars[0].clone();
for i in 0..3{let x=&mut self.helis[i];if x.dead>0.{x.dead-=dt;x.p.y=(x.p.y-dt*9.).max(1.);x.yaw+=dt*7.;x.p.z-=dt*18.;if x.p.y>1.5&&self.parts.len()<1400{self.parts.push((x.p,vec3(frange(-1.,1.),3.,frange(-1.,1.)),0.9,0.7,h(0x333338)))}if x.dead<=0.{x.hp=420.;x.p=vec3(0.,40.,-lead.d+60.);}continue}
let a=get_time() as f32*0.33+x.phase;let goal=vec3(a.sin()*(if x.team==0{18.}else{30.}),if x.team==0{15.}else{17.}+(a*2.3).sin()*3.,-lead.d-25.+a.cos()*(if x.team==0{14.}else{45.}));let acc=(goal-x.p)*1.4-(x.v-vec3(0.,0.,-lead.v))*1.8;x.v+=acc*dt;x.p+=x.v*dt;x.cd-=dt;
let team=x.team;if team==1&&x.cd<=0.{x.cd=frange(6.,10.);let p=x.p;let vs:Vec<usize>=(0..8).filter(|&j|self.cars[j].team==0&&self.cars[j].dead<=0.&&(self.cars[j].d-lead.d).abs()<80.).collect();if !vs.is_empty(){let j=vs[macroquad::rand::gen_range(0,vs.len())];let c=&self.cars[j];let tg=vec3(c.x+c.vx*0.5,0.5,-(c.d+c.v*1.4));self.msl.push(Msl{p,v:(tg-p)/1.4,team:1,dmg:170.,life:1.4,tg:None});}}
let yaw=if team==1{let d=cpos(&lead)-self.helis[i].p;d.x.atan2(-d.z)}else{let v=self.helis[i].v;(v.x*0.03).atan()};let y=&mut self.helis[i].yaw;*y+=((yaw-*y+9.4248).rem_euclid(6.2832)-3.1416)*(2.*dt).min(1.);}
let mut m=std::mem::take(&mut self.msl);m.retain_mut(|r|{r.life-=dt;let goal=r.tg.and_then(|t|self.target_pos(t));if let Some(g)=goal{let want=(g-r.p).normalize()*95.;r.v+=(want-r.v)*(5.*dt).min(1.);}r.p+=r.v*dt;if self.parts.len()<1400{self.parts.push((r.p,vec3(frange(-1.,1.),frange(0.,1.5),frange(-1.,1.)),0.5,0.35,h(0xb8b8bc)))}
let near=goal.map_or(false,|g|g.distance(r.p)<3.);if !near&&r.life>0.&&r.p.y>0.4{return true}
self.boom(r.p,40,sfx);for j in 0..8{let d=(cpos(&self.cars[j])+Vec3::Y).distance(r.p);if d<6.{self.hurt_car(j,r.dmg*(1.-d/9.),r.team,sfx)}}for j in 0..3{if self.helis[j].p.distance(r.p)<6.{self.hurt_heli(j,r.dmg,r.team,sfx)}}false});self.msl=m;
if let Some(w)=self.cars.iter().find(|c|c.d>=LINE+RUN){self.winner=w.team;self.go(Ph::End)}}
fn soldier(&self,g:&Gfx,m:Mat4,team:usize,aim:f32,flash:bool){let shirt=h(if team==0{0x2f66cc}else{0xc23a34});let gear=h(0x3c4030);let skin=h(0xd9a982);
g.cube(m,vec3(0.,0.35,0.),vec3(0.52,0.7,0.3),shirt);g.cube(m,vec3(0.,0.38,0.),vec3(0.56,0.4,0.36),gear);for x in[-0.14,0.14]{g.cube(m,vec3(x,0.25,-0.2),vec3(0.14,0.18,0.07),h(0x2a2d22));g.cube(m,vec3(x*0.6,0.93,-0.185),vec3(0.07,0.05,0.02),h(0x1c1c28))}
g.cube(m,vec3(0.,0.9,0.),vec3(0.36,0.36,0.36),skin);g.cube(m,vec3(0.,1.1,0.),vec3(0.44,0.16,0.44),gear);g.cube(m,vec3(0.,1.02,-0.21),vec3(0.46,0.06,0.08),gear);
let arm=m*Mat4::from_translation(vec3(0.,0.6,0.))*Mat4::from_rotation_x(aim);for x in[-0.34,0.34]{g.cube(arm,vec3(x,0.,-0.18),vec3(0.17,0.17,0.46),shirt);g.cube(arm,vec3(x*0.55,-0.02,-0.45),vec3(0.14,0.13,0.14),skin)}
g.cube(arm,vec3(0.06,0.04,-0.55),vec3(0.09,0.13,0.75),h(0x222228));g.cube(arm,vec3(0.06,-0.1,-0.5),vec3(0.07,0.18,0.1),h(0x222228));if flash{g.cube(arm,vec3(0.06,0.04,-1.02),Vec3::splat(0.22),h(0xffcc55))}}
fn humvee(&self,g:&Gfx,i:usize,eye:Vec3){let k=&self.cars[i];let t=get_time() as f32;let m=cmat(k,t);let far=cpos(k).distance(eye)>160.;let me=i==0&&!self.chase&&self.ph!=Ph::Intro&&self.ph!=Ph::Role;
let wreck=k.dead>0.;let(body,dark,trim)=if wreck{(h(0x2a2826),h(0x1a1918),h(0x222020))}else if k.team==0{(h(0x7d7a55),h(0x55533a),h(0x2f66cc))}else{(h(0x8a6f4a),h(0x5e4a31),h(0xc23a34))};
let tyre=h(0x17171a);let steel=h(0x8b9096);let black=h(0x222226);let b=|x:f32,y:f32,z:f32,w:f32,hh:f32,l:f32,col:Color|g.cube(m,vec3(x,y,z),vec3(w,hh,l),col);
for x in[-1.55,1.55]{for z in[-1.85,1.8]{let w=m*Mat4::from_translation(vec3(x,0.62,z))*Mat4::from_rotation_y(if z<0.{-k.steer*0.35}else{0.});let r=w*Mat4::from_rotation_x(-k.spin);
g.cube(r,Vec3::ZERO,vec3(0.48,1.2,0.62),tyre);g.cube(r,Vec3::ZERO,vec3(0.48,0.62,1.2),tyre);if !far{g.cube(r*Mat4::from_rotation_x(0.785),Vec3::ZERO,vec3(0.46,0.98,0.98),tyre);g.cube(r,vec3(x.signum()*0.26,0.,0.),vec3(0.06,0.62,0.16),steel);g.cube(r,vec3(x.signum()*0.26,0.,0.),vec3(0.06,0.16,0.62),steel);g.cube(r,vec3(x.signum()*0.3,0.,0.),vec3(0.06,0.22,0.22),dark);
b(x*0.93,1.33,z,0.5,0.14,1.55,dark);b(x*0.93,1.18,z-0.78,0.5,0.3,0.12,dark);b(x*0.93,1.18,z+0.78,0.5,0.3,0.12,dark);}}}
b(0.,0.72,0.,2.5,0.3,5.3,black);
for x in[-1.34,1.34]{b(x,1.22,0.3,0.14,0.75,2.9,body);b(x,1.22,-1.55,0.14,0.55,0.9,body)}
b(0.,0.95,0.3,2.6,0.14,2.9,dark);b(0.,1.46,-1.95,2.75,0.16,1.6,body);b(0.,1.57,-1.95,1.2,0.07,1.3,dark);for x in[-0.9,0.9]{b(x,1.57,-1.95,0.35,0.06,1.0,dark)}
b(0.,1.12,-2.72,2.5,0.6,0.12,body);if !far{for n in 0..7{b(-0.6+n as f32*0.2,1.14,-2.8,0.09,0.44,0.06,black)}for x in[-0.98,0.98]{b(x,1.22,-2.8,0.34,0.26,0.07,h(0xfff2b8));b(x,0.98,-2.8,0.24,0.12,0.06,h(0xff9a22));b(x*0.55,0.82,-2.98,0.12,0.2,0.18,steel)}b(0.,0.88,-2.92,0.6,0.22,0.24,black);}
b(0.,0.72,-2.82,2.9,0.26,0.24,black);b(0.,0.72,2.82,2.9,0.26,0.24,black);
for x in[-1.34,1.34]{b(x,2.05,-1.12,0.14,1.0,0.14,body);b(x,2.05,0.2,0.14,1.0,0.16,body);b(x,2.05,1.72,0.14,1.0,0.14,body);b(x,2.5,0.3,0.16,0.14,2.95,body)}
b(0.,2.05,-1.12,0.09,0.9,0.09,dark);b(0.,2.5,-1.12,2.75,0.14,0.14,body);b(0.,1.58,-1.12,2.75,0.1,0.14,dark);
for x in[-0.98,0.98]{b(x,2.55,0.3,0.76,0.12,2.9,body)}b(0.,2.55,-0.8,1.2,0.12,0.7,body);b(0.,2.55,1.25,1.2,0.12,1.0,body);
b(0.,1.75,2.15,2.75,0.12,0.9,body);b(0.,1.4,2.62,2.75,0.8,0.12,body);b(0.,2.2,1.85,2.6,0.7,0.1,dark);
for x in[-1.43,1.43]{b(x,1.3,-0.45,0.04,0.16,1.0,trim);if !far{b(x,1.45,-0.05,0.07,0.08,0.22,black);b(x,1.45,1.2,0.07,0.08,0.22,black);b(x,1.2,0.22,0.02,0.7,0.04,black);b(x*1.18,1.95,-1.1,0.26,0.4,0.12,black);b(x*1.08,1.85,-1.12,0.3,0.05,0.05,black);}}
if !far{for n in[-0.22,0.22]{b(n,1.4,2.78,0.34,0.5,0.22,h(0x3f4a2c))}let sp=m*Mat4::from_translation(vec3(0.75,1.55,2.82));g.cube(sp,Vec3::ZERO,vec3(1.0,0.62,0.36),tyre);g.cube(sp,Vec3::ZERO,vec3(0.62,1.0,0.36),tyre);g.cube(sp,Vec3::ZERO,vec3(0.3,0.3,0.42),steel);
let an=m*Mat4::from_translation(vec3(-1.15,2.6,1.6))*Mat4::from_rotation_x(0.25+(t*7.+k.x).sin()*0.05);g.cube(an,vec3(0.,0.9,0.),vec3(0.03,1.8,0.03),black);g.cube(an,vec3(0.,1.7,0.22),vec3(0.03,0.28,0.45),trim);}
if !far{let wheel=m*Mat4::from_translation(vec3(-0.62,1.62,-0.7))*Mat4::from_rotation_x(-0.45)*Mat4::from_rotation_z(-k.steer*2.2);
for n in 0..16{let a=n as f32*0.3927;g.cube(wheel*Mat4::from_translation(vec3(a.cos()*0.27,a.sin()*0.27,0.))*Mat4::from_rotation_z(a),Vec3::ZERO,vec3(0.055,0.12,0.055),black)}g.cube(wheel,Vec3::ZERO,vec3(0.52,0.05,0.04),black);g.cube(wheel,vec3(0.,-0.13,0.),vec3(0.05,0.26,0.04),black);g.cube(wheel,Vec3::ZERO,vec3(0.13,0.11,0.07),dark);
if me&&self.role==0{for x in[-0.27,0.27]{g.cube(wheel,vec3(x,0.02,0.05),vec3(0.11,0.13,0.11),h(0xd9a982));b(-0.62+x*1.25,1.42,-0.34,0.11,0.11,0.55,h(0x2f66cc));}}
b(0.,1.5,-0.98,2.6,0.2,0.26,black);b(0.,1.32,-0.93,2.6,0.2,0.2,dark);b(-0.62,1.63,-0.99,0.62,0.09,0.2,black);
for(x,v)in[(-0.8,k.v/40.),(-0.45,0.35+k.v/80.+(t*30.).sin()*0.02)]{b(x,1.51,-0.84,0.24,0.2,0.015,h(0x101418));for n in 0..6{let a=-2.2+n as f32*0.88;b(x+a.sin()*0.09,1.51+a.cos()*0.075,-0.83,0.014,0.014,0.01,h(0x9fe8a0))}let a=-2.2+v*4.4;g.cube(m*Mat4::from_translation(vec3(x,1.5,-0.82))*Mat4::from_rotation_z(-a),vec3(0.,0.04,0.),vec3(0.014,0.085,0.008),h(0xff5533));}
b(0.12,1.46,-0.84,0.42,0.2,0.04,h(0x34382c));b(0.12,1.5,-0.815,0.26,0.06,0.01,h(if (t*3.) as i32%5==0{0x1d6040}else{0x49e08a}));for n in 0..4{b(-0.02+n as f32*0.09,1.41,-0.81,0.035,0.035,0.02,steel)}for n in 0..3{b(0.55+n as f32*0.11,1.49,-0.84,0.05,0.09,0.03,if n==1&&k.hp<k.max*0.35&&(t*6.) as i32%2==0{RED}else{h(0xc8b040)})}
b(0.05,1.18,0.0,0.4,0.42,1.7,dark);b(0.05,1.46,-0.35,0.08,0.22,0.08,black);b(0.05,1.6,-0.35,0.13,0.11,0.13,black);b(0.05,1.43,0.25,0.3,0.1,0.5,h(0x3c4030));
for x in[-0.72,0.72]{for z in[0.45,1.5]{b(x,1.22,z,0.7,0.16,0.6,h(0x3a3d30));b(x,1.62,z+0.32,0.7,0.75,0.14,h(0x3a3d30));b(x,2.08,z+0.32,0.36,0.2,0.12,h(0x2a2d22))}}
b(0.,2.36,-0.92,0.5,0.14,0.04,black);b(0.,2.36,-0.89,0.44,0.09,0.01,h(0x7ba8c8));b(1.25,1.3,0.9,0.16,0.42,0.22,h(0xb02a22));b(-1.22,1.75,1.1,0.1,0.12,0.9,black);}
if wreck{if self.ph==Ph::Play{for n in 0..5{let a=(t*1.3+n as f32*0.2).fract();b((n as f32-2.)*0.4,2.4+a*3.,(n as f32).sin(),0.5*(1.-a),0.6*(1.-a),0.5*(1.-a),h(if n%2==0{0xff7a1a}else{0x333336}))}}return}
if !(me&&self.role==0){self.soldier(g,m*Mat4::from_translation(vec3(-0.62,1.25,0.25))*Mat4::from_scale(Vec3::splat(0.85)),k.team,0.1,false);}
if !far{self.soldier(g,m*Mat4::from_translation(vec3(0.72,1.25,0.3))*Mat4::from_scale(Vec3::splat(0.85)),k.team,0.,false);}
let lean=(t*1.7+k.x).sin()*0.12;for(x,z,ph)in[(-1.45f32,1.15f32,0.),(1.45,0.75,1.9)]{if me&&x<0.&&self.role==0{continue}let foe=self.cars.iter().filter(|o|o.team!=k.team&&o.dead<=0.).min_by(|a,b|cpos(a).distance_squared(cpos(k)).total_cmp(&cpos(b).distance_squared(cpos(k))));
let d=foe.map_or(Vec3::X*x,|o|cpos(o)-cpos(k));let yaw=if d.x*x>0.{d.x.atan2(-d.z)}else{(x.signum()*0.35).atan2(1.)};let fire=(t*11.+ph+k.d).sin()>0.9&&d.length()<60.&&d.x*x>0.;
self.soldier(g,m*Mat4::from_translation(vec3(x,1.55,z))*Mat4::from_rotation_y(-yaw)*Mat4::from_rotation_z(lean*x.signum()),k.team,0.,fire);}
let pivot=m*Mat4::from_translation(vec3(0.,2.62,0.1));for n in 0..16{let a=n as f32*0.3927;g.cube(pivot*Mat4::from_translation(vec3(a.cos()*0.68,0.04,a.sin()*0.68))*Mat4::from_rotation_y(-a),Vec3::ZERO,vec3(0.12,0.14,0.29),black)}
let tur=pivot*Mat4::from_rotation_y(-k.aim);for x in[-0.55,0.55]{let low=if me&&self.role==1{0.2}else{0.};g.cube(tur,vec3(x,0.62-low,-0.62),vec3(0.5,0.6-low,0.09),body);g.cube(tur*Mat4::from_translation(vec3(x*1.55,0.55,-0.3))*Mat4::from_rotation_y(-x),Vec3::ZERO,vec3(0.08,0.55,0.55),dark)}g.cube(tur,vec3(0.,0.4,-0.6),vec3(0.12,0.7,0.12),black);
let gun=tur*Mat4::from_translation(vec3(0.,0.82,-0.55))*Mat4::from_rotation_x(k.pitch);let kick=if k.flash>0.{0.05}else{0.};g.cube(gun,vec3(0.,0.,kick),vec3(0.22,0.24,0.8),black);g.cube(gun,vec3(0.,0.03,-0.9+kick),vec3(0.09,0.09,1.1),h(0x35353c));g.cube(gun,vec3(0.,0.03,-1.5+kick),vec3(0.14,0.14,0.14),black);g.cube(gun,vec3(0.,0.17,-0.3),vec3(0.04,0.14,0.04),steel);g.cube(gun,vec3(-0.27,-0.05,0.05),vec3(0.26,0.28,0.34),h(0x3f4a2c));g.cube(gun,vec3(-0.11,0.09,0.0),vec3(0.18,0.05,0.12),h(0xd0a840));for x in[-0.09,0.09]{g.cube(gun,vec3(x,-0.02,0.5),vec3(0.05,0.2,0.09),dark)}
if k.flash>0.{g.cube(gun,vec3(0.,0.03,-1.72),vec3(0.34,0.34,0.3),h(0xffc94d));g.cube(gun,vec3(0.,0.03,-1.92),vec3(0.14,0.14,0.3),WHITE);}
if me&&self.role==1{for x in[-0.11,0.11]{g.cube(gun,vec3(x,-0.02,0.56),vec3(0.11,0.13,0.11),h(0xd9a982));g.cube(gun,vec3(x*1.9,-0.16,0.72),vec3(0.11,0.11,0.26),h(0x2f66cc));}}else{self.soldier(g,tur*Mat4::from_translation(vec3(0.,-0.05,0.15)),k.team,k.pitch,false);}}
fn heli(&self,g:&Gfx,x:&Heli){let t=get_time() as f32;let tilt=vec2(x.v.x,x.v.z);let m=Mat4::from_translation(x.p)*Mat4::from_rotation_y(-x.yaw)*Mat4::from_rotation_x(if x.dead>0.{0.5}else{-0.12})*Mat4::from_rotation_z(-tilt.x*0.012)*Mat4::from_scale(Vec3::splat(1.35));
let(body,dark)=if x.dead>0.{(h(0x2a2826),h(0x1a1918))}else if x.team==0{(h(0x4a5a46),h(0x333f31))}else{(h(0x55504c),h(0x38332f))};let trim=h(if x.team==0{0x3a80e0}else{0xd23c32});let black=h(0x1c1c20);let glass=h(0x86c4e8);
let b=|a:f32,y:f32,z:f32,w:f32,hh:f32,l:f32,col:Color|g.cube(m,vec3(a,y,z),vec3(w,hh,l),col);
b(0.,0.,0.,1.7,1.3,2.6,body);b(0.,-0.15,-1.7,1.4,0.95,0.9,body);b(0.,0.22,-1.62,1.3,0.55,0.78,glass);b(0.,0.22,-1.62,0.08,0.58,0.8,dark);b(0.,-0.35,-2.3,0.9,0.5,0.5,body);b(0.,-0.05,-2.12,0.85,0.4,0.35,glass);b(0.,-0.7,-2.45,0.34,0.3,0.34,black);b(0.,-0.75,-2.85,0.1,0.1,0.7,black);
b(0.,0.82,0.15,1.1,0.42,1.7,dark);for a in[-0.55,0.55]{b(a,0.82,-0.6,0.3,0.3,0.2,black);b(a,0.8,1.1,0.34,0.3,0.4,black);b(a*1.58,0.05,0.2,0.05,0.85,0.95,black);b(a*1.6,0.45,-0.55,0.04,0.24,0.6,glass);
b(a*1.3,-1.25,-0.1,0.12,0.12,3.4,black);b(a*1.15,-0.92,-0.8,0.1,0.65,0.1,black);b(a*1.15,-0.92,0.7,0.1,0.65,0.1,black);
b(a*2.4,-0.35,0.1,1.1,0.12,0.6,dark);b(a*3.2,-0.55,0.0,0.44,0.44,1.2,black);for n in[-0.1,0.1]{b(a*3.2+n,-0.55,-0.63,0.1,0.1,0.08,h(0xd05030))}}
b(0.,0.2,2.3,0.6,0.55,2.0,body);b(0.,0.3,3.9,0.34,0.34,1.4,dark);b(0.,0.95,4.55,0.14,1.3,0.55,body);b(0.,1.45,4.6,0.16,0.3,0.57,trim);b(0.,0.3,4.0,1.9,0.08,0.45,dark);b(0.,0.02,2.0,0.64,0.14,1.0,trim);
let tr=m*Mat4::from_translation(vec3(0.22,0.95,4.55))*Mat4::from_rotation_x(t*38.);g.cube(tr,Vec3::ZERO,vec3(0.05,1.7,0.14),black);g.cube(tr,Vec3::ZERO,vec3(0.05,0.14,1.7),black);
b(0.,1.2,0.15,0.2,0.4,0.2,black);let r=m*Mat4::from_translation(vec3(0.,1.42,0.15))*Mat4::from_rotation_y(if x.dead>0.{t*6.}else{t*29.});g.cube(r,Vec3::ZERO,vec3(0.42,0.16,0.42),dark);for n in 0..4{let q=r*Mat4::from_rotation_y(n as f32*1.5708);g.cube(q,vec3(0.,0.,2.6),vec3(0.28,0.04,4.8),black);g.cube(q,vec3(0.,0.,4.8),vec3(0.3,0.05,0.4),h(0xe8c040));}
b(0.,-0.75,0.6,0.14,0.1,0.14,if (t*3.+x.phase) as i32%2==0{RED}else{h(0x401010)});self.soldier(g,m*Mat4::from_translation(vec3(0.85,-0.55,0.3))*Mat4::from_rotation_y(-1.57)*Mat4::from_scale(Vec3::splat(0.6)),x.team,0.3,(t*13.+x.phase).sin()>0.85);}
fn highway(&self,g:&Gfx,eye:Vec3){let t=get_time() as f32;let cur=(-eye.z/20.) as i32;let id=Mat4::IDENTITY;let b=|x:f32,y:f32,z:f32,w:f32,hh:f32,l:f32,col:u32|g.cube(id,vec3(x,y,z),vec3(w,hh,l),h(col));
for n in cur-6..cur+22{let z=-(n as f32*20.+10.);b(0.,-0.55,z,HALF*2.+1.,1.,20.,if n&1==0{0x44464c}else{0x414348});for side in[-1.,1.]{b(side*97.,-0.7,z,165.,1.,20.,if n&1==0{0xc9ab6c}else{0xc3a566});
b(side*(HALF-0.6),-0.02,z,0.28,0.08,20.,0xf0e8d0);b(side*0.25,-0.02,z,0.18,0.08,20.,0xf2b824);for q in 0..2{b(side*7.,-0.02,z-5.+q as f32*10.,0.24,0.08,4.5,0xf0f0f0)}
b(side*(HALF+0.4),0.75,z,0.25,0.42,20.,0xaab0b8);for q in 0..4{b(side*(HALF+0.55),0.35,z-7.5+q as f32*5.,0.2,0.7,0.2,0x6a7078)}
let r=hash(n*2+(side>0.) as i32*977);let x=side*(HALF+8.+hash(n*5+side as i32)*20.);
if r<0.22{let hh=5.+hash(n*11)*14.;b(x+side*4.,hh/2.,z,8.,hh,11.,[0x9a7a62,0x7d848f,0xb5a58a,0x8a5a4a][(n&3) as usize]);for f in 0..(hh/3.) as i32{for q in -1..2{b(x+side*4.-side*4.05,2.+f as f32*3.,z+q as f32*3.2,0.1,1.3,1.6,if hash(n+f*3+q)>0.7{0xffe690}else{0x35506e})}}b(x+side*4.,hh+0.3,z,8.4,0.6,11.4,0x4a4a50);}
else if r<0.45{for q in 0..3{let q=q as f32;b(x,1.2+q*1.6,z,6.-q*1.7,2.0,7.-q*2.,0xb0764a);}}
else if r<0.65{b(x,2.,z,0.6,4.,0.6,0x3f8a44);b(x+0.8,2.6,z,1.1,0.45,0.45,0x3f8a44);b(x+1.3,3.3,z,0.45,1.4,0.45,0x3f8a44);b(x-0.7,1.9,z,0.9,0.4,0.4,0x3f8a44);}
if n%3==0{b(side*(HALF+2.),4.,z,0.25,8.,0.25,0x55585e);b(side*(HALF+0.9),8.,z,2.4,0.18,0.18,0x55585e);b(side*(HALF-0.1),7.85,z,0.7,0.2,0.35,0xfff4c0);}}
if n>0&&n%22==0{for x in[-HALF-2.,HALF+2.]{b(x,4.,z,2.,8.,3.,0x8c8a84)}b(0.,8.6,z,HALF*2.+10.,1.4,7.,0x9a988f);b(0.,9.6,z+3.3,HALF*2.+10.,0.6,0.3,0x6a6860);for q in -6..7{b(q as f32*2.4,7.85,z+3.55,1.2,0.3,0.06,if q&1==0{0xf2b824}else{0x222222});}}
else if n%10==5{for x in[-HALF-1.,HALF+1.]{b(x,4.,z,0.4,8.,0.4,0x6a7078)}b(0.,8.,z,HALF*2.+2.,0.3,0.3,0x6a7078);b(6.,7.2,z,8.,2.,0.2,0x1d7a44);b(6.,7.2,z+0.12,7.4,0.15,0.04,0xf0f0f0);for q in 0..5{b(3.6+q as f32*1.2,7.6,z+0.12,0.7,0.4,0.04,0xf0f0f0);}}}
for(d,col)in[(LINE,0x2f66ccu32),(LINE+RUN,0xf2b824)]{if (-eye.z-d).abs()<420.{for x in[-HALF-0.8,HALF+0.8]{b(x,5.,-d,1.4,10.,1.4,col)}for q in 0..30{for y in 0..2{b(-HALF+0.5+q as f32*0.97,9.4+y as f32*0.9,-d,0.97,0.9,0.5,if (q+y)&1==0{0xf4f4f4}else{0x141414});}}}}
for o in self.obs.iter().filter(|o|(o.1+eye.z).abs()<260.){if o.2{b(o.0,0.55,-o.1,2.6,1.1,0.8,0xc8c4b8);b(o.0,1.15,-o.1,2.2,0.2,0.5,0xe8702a);}else{for x in[-0.7,0.6]{b(o.0+x,0.7,-o.1,1.0,1.4,1.0,0xd05a2a);b(o.0+x,0.95,-o.1,1.04,0.22,1.04,0xe8e0d0);}}}
for k in 0..14{let a=k as f32*0.45-3.;b(eye.x+a.sin()*310.,4.+hash(k)*22.,eye.z-a.cos()*310.-(t*0.).sin(),55.,8.+hash(k*3)*40.,20.,0x9a8270);}}
fn draw(&self,g:&mut Gfx,eye:Vec3,dir:Vec3,fov:f32,scale:u32){
let(w,hh)=(screen_width(),screen_height());for i in 0..32{let k=i as f32/31.;rect(0.,hh*i as f32/32.,w,hh/32.+1.,Color::new(0.33+0.6*k,0.55+0.27*k,0.86-0.14*k,1.));}
g.fog=[0.87,0.77,0.65,330.];g.begin(scale);g.camera(eye,dir,fov);self.highway(g,eye);
for i in 0..8{if (self.cars[i].d+eye.z).abs()<260.{self.humvee(g,i,eye)}}
for x in &self.helis{self.heli(g,x)}
for r in &self.msl{let m=Mat4::from_rotation_translation(Quat::from_rotation_arc(-Vec3::Z,r.v.normalize_or_zero()),r.p);g.cube(m,Vec3::ZERO,vec3(0.28,0.28,1.3),h(0xd8d8dc));g.cube(m,vec3(0.,0.,-0.75),vec3(0.22,0.22,0.3),RED);g.cube(m,vec3(0.,0.,0.9),Vec3::splat(frange(0.4,0.7)),h(0xffb030));
if r.team==1&&r.tg.is_none(){let tg=r.p+r.v*r.life;let q=Mat4::from_translation(vec3(tg.x,0.08,tg.z))*Mat4::from_rotation_y(get_time() as f32*3.);for n in 0..4{let n=Mat4::from_rotation_y(n as f32*1.5708);g.cube(q*n,vec3(0.,0.,2.6),vec3(2.4,0.08,0.28),RED);}}}
for&(a,b,_,col)in &self.trc{let d=b-a;let l=d.length();if l>0.5{g.cube(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z,d/l),a+d*0.5),Vec3::ZERO,vec3(0.045,0.045,l.min(14.)),col)}}
for&(p,_,life,z,col)in &self.parts{g.cube(Mat4::from_translation(p)*Mat4::from_rotation_y(life*5.),Vec3::ZERO,Vec3::splat(z*(life*2.).min(1.)),col)}
if self.ph==Ph::Play{if let Some(tp)=self.lock.0.and_then(|t|self.target_pos(t)){let from=cpos(&self.cars[0])+vec3(0.3,3.4,0.);let d=tp-from;g.cube(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z,d.normalize_or_zero()),from+d*0.5),Vec3::ZERO,vec3(0.035,0.035,d.length()),h(0xff1020));g.cube(Mat4::from_translation(tp)*Mat4::from_rotation_y(get_time() as f32*9.),Vec3::ZERO,Vec3::splat(0.5),h(0xff1020));}}
g.end();g.fog=[0.,0.,0.,1e9];}
fn button(&mut self,i:usize,r:Rect,label:&str,sub:&str,pad:&Pad)->bool{let m:Vec2=mouse_position().into();let over=r.contains(m);if over&&mouse_delta_position().length_squared()>0.{self.sel=i}let on=self.sel==i;rect(r.x,r.y,r.w,r.h,if on{c(255,190,60,240)}else{c(12,14,22,210)});let col=if on{c(20,20,20,255)}else{WHITE};text(label,r.x+r.w/2.-width(label,30.)/2.,r.y+s(16.),30.,col);if !sub.is_empty(){text(sub,r.x+r.w/2.-width(sub,17.)/2.,r.y+r.h-s(34.),17.,col)}(over&&is_mouse_button_pressed(MouseButton::Left))||(on&&pad.ok())}
pub fn frame(&mut self,dt:f32,g:&mut Gfx,pad:&Pad,sfx:&Sfx,sens:(f32,f32),scale:u32)->bool{
let(w,hh)=(screen_width(),screen_height());self.t+=dt;let t=self.t;
if matches!(self.ph,Ph::Intro|Ph::Play|Ph::End){for q in &mut self.parts{q.2-=dt;q.1.y-=7.*dt;q.0+=q.1*dt;if q.0.y<0.1{q.0.y=0.1;q.1*=0.6}}self.parts.retain(|q|q.2>0.);for q in &mut self.trc{q.2-=dt}self.trc.retain(|q|q.2>0.);self.msg.1-=dt;self.hurt-=dt;self.shake=(self.shake-dt*2.5).max(0.);}
match self.ph{
Ph::Intro=>{for c in &mut self.cars{c.d+=20.*dt;c.v=26.;c.spin+=dt*40.;c.steer=(t*0.8+c.x).sin()*0.15;c.vx=c.steer*6.;c.flash-=dt;}
for(i,x)in self.helis.iter_mut().enumerate(){let i=i as f32;x.p=vec3(-34.+i*24.+(t*0.7+i).sin()*5.,14.+i*2.+(t+i).sin(),-self.cars[0].d-90.+t*11.-i*14.);x.v=vec3((t*0.7+i).cos()*4.,0.,8.);x.yaw=if i>0.{3.14}else{0.};}
if t>6.&&t<9.&&frange(0.,1.)<dt*2.5{let p=vec3(if frange(0.,1.)<0.5{-19.}else{19.},1.,-self.cars[0].d-frange(10.,50.));self.boom(p,45,sfx)}
let p=cpos(&self.cars[0]);let k=(t%3.25)/3.25;let e=k*k*(3.-2.*k);let(eye,at,fov)=match(t/3.25) as i32{0=>(p+vec3(38.-e*16.,30.-e*14.,-70.+e*30.),p+vec3(0.,2.,-22.),62.),1=>(p+vec3(-4.6+e*0.8,0.55,-5.+e*7.),p+vec3(-0.8,1.3,-0.5),55.),2=>{let a=2.4+e*2.6;(p+vec3(a.sin()*9.,4.4-e,a.cos()*9.),p+vec3(0.,2.4,0.),58.)}_=>(p+vec3(-0.62*e,3.6-e*1.56,-9.+e*9.25),p+vec3(-0.62*e,2.-e*0.05,-14.),68.)};
self.draw(g,eye,(at-eye).normalize(),fov,scale);let fade=(1.-(t%3.25)/0.35).clamp(0.,1.).max(((t-INTRO+0.6)/0.6).clamp(0.,1.));rect(0.,0.,w,hh,c(0,0,0,(fade*255.) as u8));rect(0.,0.,w,s(80.),BLACK);rect(0.,hh-s(80.),w,s(80.),BLACK);
let(title,sub)=[("HIGHWAY 66","Two convoys. One road."),("IRON CONVOY","Armoured. Armed. Angry."),("EYES ON THE SKY","Paint targets for air support."),("VEHICLE DEATHMATCH","First Humvee to the finish wins.")][((t/3.25) as usize).min(3)];let slide=(1.-((t%3.25)/0.6).min(1.)).powi(3)*s(400.);center(title,hh-s(170.),58.,gold());text(sub,w/2.-width(sub,22.)/2.+slide,hh-s(112.),22.,WHITE);text("Press ENTER, click or A to skip",w-s(320.),s(30.),18.,GRAY);
if t>=INTRO||(t>0.3&&(pad.ok()||is_key_pressed(KeyCode::Space)||is_mouse_button_pressed(MouseButton::Left)||pad.back())){for(i,c)in self.cars.iter_mut().enumerate(){c.d=LINE+[0.,-4.,-14.,-18.,14.,10.,-30.,-34.][i];c.steer=0.;c.vx=0.;c.x=c.lane;}for(i,x)in self.helis.iter_mut().enumerate(){x.p=vec3(i as f32*22.-22.,19.,-LINE-40.);x.v=Vec3::ZERO;}self.parts.clear();self.go(Ph::Role)}}
Ph::Role=>{let p=cpos(&self.cars[0]);let a=t*0.25+0.7;let eye=p+vec3(a.sin()*10.,4.6,a.cos()*10.);self.draw(g,eye,(p+vec3(0.,1.8,0.)-eye).normalize(),55.,scale);rect(0.,hh-s(250.),w,s(250.),c(0,0,0,170));center("CHOOSE YOUR SEAT",hh-s(235.),40.,WHITE);
if pad.left(){self.sel=0}if pad.right(){self.sel=1}let mut pick=None;for(i,(a,b))in[("DRIVER","Steer the Humvee. Your crew shoots."),("GUNNER","Man the roof gun. Your crew drives.")].iter().enumerate(){if self.button(i,Rect::new(w/2.+s(-430.+i as f32*440.),hh-s(160.),s(420.),s(100.)),a,b,pad){pick=Some(i)}}
center("You can swap seats at any time with F or the Y button",hh-s(40.),18.,LIGHTGRAY);if let Some(i)=pick{self.role=i;self.yaw=0.;self.pitch=0.;self.go(Ph::Count)}else if pad.back(){return true}}
Ph::Count=>{let(eye,dir)=self.eye();self.draw(g,eye,dir,75.,scale);center(&format!("{}",(3.-t).ceil().max(1.)),hh/3.,120.,gold());if t>=3.{self.go(Ph::Play);self.msg=("GO!".into(),1.)}}
Ph::Play=>{if is_key_pressed(KeyCode::Escape)||pad.hit(START)||pad.lost{self.back=Ph::Play;self.sel=0;self.go(Ph::Pause);return false}
self.sim(dt,pad,sfx,sens);if self.ph!=Ph::Play{self.sel=0;return false}
let(mut eye,dir)=self.eye();eye+=vec3((t*61.).sin(),(t*47.).cos(),0.)*self.shake*0.09;self.draw(g,eye,dir,if self.role==0&&!self.chase{80.}else{74.},scale);self.hud(g)}
Ph::Pause=>{let(eye,dir)=self.eye();self.draw(g,eye,dir,75.,scale);rect(0.,0.,w,hh,c(0,0,0,160));center("PAUSED",hh/4.,60.,WHITE);if pad.up()||pad.down(){self.sel^=1}
if self.button(0,Rect::new(w/2.-s(180.),s(340.),s(360.),s(64.)),"RESUME","",pad)||pad.hit(START)||pad.back(){self.go(self.back)}else if self.button(1,Rect::new(w/2.-s(180.),s(420.),s(360.),s(64.)),"QUIT TO MENU","",pad){return true}}
Ph::End=>{let lead=self.cars.iter().filter(|c|c.team==self.winner).map(cpos).fold(Vec3::ZERO,|a,p|if p.z<a.z{p}else{a});for c in &mut self.cars{if c.team==self.winner&&c.dead<=0.{c.d+=12.*dt;c.spin+=dt*22.;}}
let a=t*0.4;let eye=lead+vec3(a.sin()*13.,5.,a.cos()*13.);self.draw(g,eye,(lead+Vec3::Y*2.-eye).normalize(),58.,scale);center(["BLUE CONVOY WINS","RED CONVOY WINS"][self.winner],s(70.),64.,if self.winner==0{c(120,180,255,255)}else{c(255,120,120,255)});center(&format!("HUMVEES DESTROYED    BLUE {}  -  {} RED",self.kills[0],self.kills[1]),s(150.),26.,WHITE);
if pad.left(){self.sel=0}if pad.right(){self.sel=1}if t>1.5{if self.button(0,Rect::new(w/2.-s(370.),hh-s(120.),s(360.),s(64.)),"PLAY AGAIN","",pad){*self=Vdm::new();self.go(Ph::Intro)}else if self.button(1,Rect::new(w/2.+s(10.),hh-s(120.),s(360.),s(64.)),"MAIN MENU","",pad){return true}}}}
false}
fn hud(&self,g:&Gfx){let(w,hh)=(screen_width(),screen_height());let(cx,cy)=(w/2.,hh/2.);let k=&self.cars[0];
if self.hurt>0.{rect(0.,0.,w,hh,c(200,0,0,(self.hurt*110.) as u8))}
if self.role==1||self.lock.0.is_some()||is_mouse_button_down(MouseButton::Right){let col=if self.hot{RED}else{WHITE};draw_circle_lines(cx,cy,s(18.),2.,col);for(x,y)in[(-1.,0.),(1.,0.),(0.,-1.),(0.,1.)]{draw_line(cx+x*s(9.),cy+y*s(9.),cx+x*s(30.),cy+y*s(30.),2.,col)}draw_circle(cx,cy,2.,col);}
if let Some(q)=self.lock.0.and_then(|t|self.target_pos(t)).and_then(|p|g.project(p)){let z=s(60.-28.*self.lock.1.min(1.));draw_rectangle_lines(q.x-z,q.y-z,z*2.,z*2.,3.,RED);let l=if self.lock.1>=1.{"LOCKED".into()}else{format!("LASING {}%",(self.lock.1*100.) as i32)};text(&l,q.x-width(&l,20.)/2.,q.y+z+s(6.),20.,RED);}
for(t,x)in self.helis.iter().enumerate(){if x.dead>0.{continue}if let Some(q)=g.project(x.p+Vec3::Y*3.){let col=if x.team==0{c(90,160,255,255)}else{c(255,80,70,255)};rect(q.x-s(30.),q.y,s(60.)*x.hp/420.,s(5.),col);if t>0{text("HELI",q.x-width("HELI",15.)/2.,q.y-s(16.),15.,col)}}}
for c_ in self.cars.iter().skip(1).filter(|c|c.dead<=0.&&(c.d-k.d).abs()<110.){if let Some(q)=g.project(cpos(c_)+Vec3::Y*4.4){rect(q.x-s(28.),q.y,s(56.),s(6.),c(0,0,0,160));rect(q.x-s(28.),q.y,s(56.)*c_.hp/c_.max,s(6.),if c_.team==0{c(90,160,255,255)}else{c(230,60,60,255)});}}
rect(cx-s(320.),s(14.),s(640.),s(12.),c(0,0,0,170));for(i,c_)in self.cars.iter().enumerate(){let x=cx-s(320.)+((c_.d-LINE)/RUN).clamp(0.,1.)*s(640.);rect(x-s(3.),s(if i==0{6.}else if c_.team==0{10.}else{20.}),s(6.),s(if i==0{28.}else{10.}),if i==0{gold()}else if c_.team==0{c(90,160,255,255)}else{c(240,70,60,255)});}
center(&format!("{}m TO THE FINISH",(LINE+RUN-k.d).max(0.) as i32),s(38.),22.,WHITE);
rect(s(24.),hh-s(56.),s(300.),s(28.),c(0,0,0,160));rect(s(26.),hh-s(54.),s(296.)*k.hp/k.max,s(24.),if k.hp>k.max*0.35{c(70,200,90,255)}else{c(220,50,50,255)});text("HUMVEE ARMOUR",s(28.),hh-s(82.),18.,WHITE);
text(&format!("{}",(k.v*3.6) as i32),w-s(170.),hh-s(90.),56.,WHITE);text("KM/H",w-s(70.),hh-s(66.),22.,LIGHTGRAY);
if self.role==1{rect(cx-s(100.),hh-s(46.),s(200.),s(10.),c(0,0,0,170));rect(cx-s(100.),hh-s(46.),s(200.)*self.heat.min(1.),s(10.),if self.hot{RED}else{gold()});}
let air=if self.helis[0].dead>0.{"AIR SUPPORT DOWN".into()}else if self.strike>0.{format!("AIR SUPPORT IN {}s",self.strike.ceil())}else{"AIR SUPPORT READY".into()};text(&air,s(24.),hh-s(114.),22.,if self.strike<=0.&&self.helis[0].dead<=0.{c(120,255,140,255)}else{LIGHTGRAY});
center(if self.role==0{"DRIVER   W/S gas and brake   A/D steer   hold RMB or RB laser   F/Y swap seat   V/BACK camera"}else{"GUNNER   LMB or RT fire   hold RMB, LT or RB laser   F/Y swap seat   V/BACK camera"},hh-s(24.),15.,LIGHTGRAY);
if self.msg.1>0.{center(&self.msg.0,hh*0.2,34.,gold())}
if k.dead>0.{center(&format!("NEW HUMVEE IN {}",k.dead.ceil()),hh*0.4,44.,WHITE)}}}

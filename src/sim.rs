use crate::world::World;
use macroquad::audio::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range as rnd;
use std::f32::consts::PI;
pub struct Wd{pub name:&'static str,pub dmg:f32,pub rpm:f32,pub mag:i32,pub res:i32,pub reload:f32,pub spread:f32,pub aspread:f32,pub pellets:i32,pub recoil:f32,pub auto:bool,pub range:f32,pub fov:f32,pub hip:Vec3,pub ads:Vec3,pub tip:f32}
macro_rules! wd{($($n:expr,$d:expr,$r:expr,$m:expr,$s:expr,$rl:expr,$sp:expr,$a:expr,$p:expr,$rc:expr,$au:expr,$rg:expr,$fv:expr,$hy:expr,$hz:expr,$ay:expr,$az:expr,$l:expr;)*)=>{[$(Wd{name:$n,dmg:$d,rpm:$r,mag:$m,res:$s,reload:$rl,spread:$sp,aspread:$a,pellets:$p,recoil:$rc,auto:$au,range:$rg,fov:$fv,hip:vec3(0.2,$hy,$hz),ads:vec3(0.,$ay,$az),tip:$l}),*]}}
pub const W:[Wd;6]=wd!("SCAR",24.,600.,30,180,2.1,0.022,0.006,1,1.1,true,120.,48.,-0.19,-0.7,-0.088,-0.6,0.6;"SHOTGUN",11.,70.,8,40,2.6,0.06,0.04,10,4.5,false,50.,52.,-0.19,-0.72,-0.06,-0.62,0.66;"SNIPER",110.,45.,5,25,3.2,0.03,0.0004,1,5.5,false,300.,12.,-0.2,-0.82,-0.11,-0.7,0.92;"TEC-9",14.,900.,32,192,1.7,0.04,0.016,1,0.8,true,60.,54.,-0.17,-0.6,-0.07,-0.52,0.34;"PISTOL",28.,380.,12,96,1.2,0.018,0.006,1,1.3,false,80.,58.,-0.15,-0.55,-0.066,-0.48,0.24;"ROCKET",230.,40.,1,3,2.2,0.008,0.002,1,6.,false,200.,55.,-0.22,-0.8,-0.13,-0.72,0.66;);
pub const RL:usize=5;const SND:[usize;6]=[0,1,2,3,3,1];
pub const DIFF:[(&str,&str,[f32;5]);4]=[("EASY","Slow reactions and loose aim",[0.14,0.9,220.,6.,0.05]),("NORMAL","Balanced opponents",[0.085,0.6,320.,8.,0.035]),("HARD","Fast, flanking and accurate",[0.045,0.38,420.,9.,0.022]),("NIGHTMARE","Relentless, precise and deadly",[0.022,0.2,520.,10.,0.012])];
pub const MODES:[(&str,&str);4]=[("TEAM DEATHMATCH  5 v 5","A tight fight in the middle of the map."),("TEAM DEATHMATCH  10 v 10","A wider battle area with more flanks."),("SINGLE  FREE FOR ALL","Everyone for themselves against the clock."),("MASSIVE WAR  100 v 100","Two armies on the whole map.")];
pub const TARGETS:[i32;8]=[25,50,100,150,200,300,500,1000];pub const TIMES:[i32;4]=[2,5,10,15];
pub fn frange(a:f32,b:f32)->f32{rnd(a,b)}
pub fn gauss()->f32{(rnd(0.,1.)+rnd(0.,1.)+rnd(0.,1.)-1.5f32)*0.8}
pub fn fwd(yaw:f32,p:f32)->Vec3{vec3(p.cos()*yaw.sin(),p.sin(),-p.cos()*yaw.cos())}
pub fn right(yaw:f32)->Vec3{vec3(yaw.cos(),0.,yaw.sin())}
fn flat(v:Vec3)->Vec3{vec3(v.x,0.,v.z)}
fn col(r:u8,g:u8,b:u8)->Color{Color::from_rgba(r,g,b,255)}
pub struct Sfx{s:Vec<Sound>,pub vol:f32}
impl Sfx{
pub async fn new()->Sfx{let mut s=vec![];for(dur,f0,noise,decay,vol)in[(0.14,120.,0.8,18.,0.7),(0.35,70.,0.85,9.,0.9),(0.5,55.,0.7,7.,1.),(0.09,160.,0.85,25.,0.6),(0.05,900.,0.2,30.,0.4),(0.08,1400.,0.1,20.,0.5),(0.2,90.,0.5,12.,0.7),(0.2,300.,0.3,12.,0.5),(0.05,600.,0.5,30.,0.4),(0.9,45.,0.75,5.,1.),(0.15,700.,0.,8.,0.4)]{
let n=(22050.*dur) as u32;let mut w=b"RIFF".to_vec();w.extend((36+n*2).to_le_bytes());w.extend(b"WAVEfmt ");for x in[16u32,0x10001,22050,44100,0x100002]{w.extend(x.to_le_bytes())}w.extend(b"data");w.extend((n*2).to_le_bytes());let mut ph=0f32;
for i in 0..n{let t=i as f32/n as f32;ph+=f0*(1.-0.7*t)/22050.;let v=((ph*PI*2.).sin()*(1.-noise)+rnd(-1.,1.)*noise)*(-t*decay as f32).exp()*vol;w.extend(((v.clamp(-1.,1.)*30000.) as i16).to_le_bytes())}
if let Ok(x)=load_sound_from_bytes(&w).await{s.push(x)}}Sfx{s,vol:0.8}}
pub fn play(&self,i:usize,v:f32){if let Some(s)=self.s.get(i){if v*self.vol>0.01{play_sound(s,PlaySoundParams{looped:false,volume:v*self.vol})}}}}
pub const HIT:usize=4;pub const HEAD:usize=5;pub const HURT:usize=6;pub const KILL:usize=7;pub const CLICK:usize=8;pub const BOOM:usize=9;pub const PICK:usize=10;
#[derive(Default)]pub struct Cmd{pub look:Vec2,pub mv:Vec2,pub fire:bool,pub tap:bool,pub aim:bool,pub jump:bool,pub up:bool,pub sprint:bool,pub reload:bool,pub nade:bool,pub slot:Option<usize>,pub cycle:i32}
#[derive(Default,Clone)]pub struct Actor{pub team:usize,pub kills:i32,pub deaths:i32,pub weapon:usize,pub alive:bool,grounded:bool,pub pos:Vec3,pub vel:Vec3,last:Vec3,wdir:Vec3,pub yaw:f32,pub pitch:f32,pub hp:f32,pub armor:f32,pub nades:i32,pub boost:f32,pub dead_t:f32,pub respawn:f32,pub mag:[i32;6],pub res:[i32;6],pub rocket:bool,base:usize,cd:f32,pub reload:f32,pub ads:f32,pub kick:f32,pub flash:f32,pub bob:f32,pub hurt:f32,pub hit:f32,pub head:f32,target:Option<usize>,seen:Option<Vec3>,seen_t:f32,tt:f32,rt:f32,st:f32,sdir:f32,replan:f32,stuck:f32,wander:f32,bt:f32,by:f32,bp:f32,burst:f32,gcd:f32,path:Vec<usize>,pi:usize,jreq:bool}
impl Actor{pub fn eye(&self)->Vec3{self.pos+vec3(0.,1.62,0.)}}
pub struct Item{pub pos:Vec3,pub kind:usize,pub wait:f32}
pub struct Match{pub mode:usize,pub diff:usize,pub target:i32,pub left:f32,pub a:Vec<Actor>,pub score:[i32;2],pub over:bool,pub winner:usize,pub feed:Vec<(String,f32,bool)>,pub trc:Vec<(Vec3,Vec3,f32)>,pub parts:Vec<(Vec3,Vec3,f32,f32,Color)>,pub name:String,pub items:Vec<Item>,pub drops:Vec<(Vec3,f32)>,pub nades:Vec<(Vec3,Vec3,f32,usize)>,pub booms:Vec<(Vec3,f32)>,pub note:(String,f32),pub arena:f32,drop_t:f32,heard:u32,pub rocket:Option<Vec3>,rocket_t:f32,pub shots:Vec<(Vec3,Vec3,usize,f32)>}
fn ray_box(o:Vec3,d:Vec3,lo:Vec3,hi:Vec3)->Option<f32>{let(mut t0,mut t1)=(0f32,1e30f32);for i in 0..3{if d[i].abs()<1e-8{if o[i]<lo[i]||o[i]>hi[i]{return None}continue}let(a,b)=((lo[i]-o[i])/d[i],(hi[i]-o[i])/d[i]);t0=t0.max(a.min(b));t1=t1.min(a.max(b));if t0>t1{return None}}Some(t0)}
pub fn arena(w:&World,mode:usize)->f32{(w.radius*[0.4,0.55,0.55,0.95][mode]).max(30f32.min(w.radius*0.95))}
pub fn in_arena(w:&World,p:Vec3,a:f32,team:Option<usize>)->bool{let d=p-w.mid;d.x.abs()<=a&&d.z.abs()<=a&&match team{Some(0)=>d.x< -a*0.5,Some(_)=>d.x>a*0.5,None=>true}}
impl Match{
pub fn solo(&self)->bool{self.mode==2}
pub fn name_of(&self,i:usize)->String{if i==0{self.name.clone()}else{format!("BOT {i}")}}
pub fn new(w:&World,mode:usize,diff:usize,target:i32,mins:i32,node:usize,name:String)->Match{
let n=[10,20,16,200][mode];let ar=arena(w,mode);let mut m=Match{mode,diff,target,left:mins as f32*60.,a:vec![],score:[0;2],over:false,winner:0,feed:vec![],trc:vec![],parts:vec![],name,items:vec![],drops:vec![],nades:vec![],booms:vec![],note:(String::new(),0.),arena:ar,drop_t:10.,heard:0,rocket:None,rocket_t:0.,shots:vec![]};
for i in 0..n{m.a.push(Actor{team:if mode==2{i}else{(i>=n/2) as usize},..Default::default()});}
m.place(0,w.pos(node));for i in 1..n{m.spawn(w,i)}
let cand:Vec<usize>=w.spawns.iter().copied().filter(|&u|in_arena(w,w.pos(u),ar,None)).collect();for k in 0..[30,50,45,180][mode]{if let Some(u)=World::pick(&cand){m.items.push(Item{pos:w.pos(u),kind:k%4,wait:0.})}}m.rocket=World::pick(&cand).map(|u|w.pos(u));m}
fn place(&mut self,i:usize,p:Vec3){let o=&self.a[i];let weapon=if i==0{if o.weapon==RL{0}else{o.weapon}}else{[0,0,0,3,0,1,3,4,2,0][i%10]};let mut a=Actor{base:weapon,team:o.team,kills:o.kills,deaths:o.deaths,weapon,tt:frange(0.,0.3),replan:frange(0.,0.5),gcd:frange(8.,30.),wdir:Vec3::X,pos:p,last:p,alive:true,grounded:true,hp:100.,nades:if i==0{3}else{1},yaw:if o.team==0{PI/2.}else{-PI/2.},..Default::default()};for k in 0..RL{a.mag[k]=W[k].mag;a.res[k]=W[k].res}self.a[i]=a;}
fn spawn(&mut self,w:&World,i:usize){let team=self.a[i].team;let side=(!self.solo()).then_some(team);let mut best=None;let mut bs=-1.;let mut tries=0;
for _ in 0..600{let Some(u)=World::pick(&w.spawns)else{break};let p=w.pos(u);if !in_arena(w,p,self.arena,side){continue}
let md=self.a.iter().enumerate().filter(|(j,a)|*j!=i&&a.alive&&a.team!=team).map(|(_,a)|flat(a.pos-p).length()).fold(1e9,f32::min).min(60.);if md>bs{bs=md;best=Some(p)}tries+=1;if tries>=12{break}}
let p=best.or_else(||World::pick(&w.spawns).map(|u|w.pos(u))).unwrap_or(w.mid);self.place(i,p)}
fn burst(&mut self,p:Vec3,n:Vec3,c:Color,k:i32){if self.parts.len()>900{return}for _ in 0..k{self.parts.push((p,n*frange(1.,3.)+vec3(gauss()*2.,gauss()*2.+1.,gauss()*2.),frange(0.3,0.8),frange(0.06,0.14),c))}}
fn damage(&mut self,j:usize,mut d:f32,head:bool,by:usize,how:&str,s:&Sfx){if self.over||!self.a[j].alive{return}if self.a[by].boost>0.{d*=1.5}
let from=self.a[by].pos;let v=&mut self.a[j];let soak=(d*0.5).min(v.armor);v.armor-=soak;v.hp-=d-soak;if j!=0&&v.target.is_none()&&by!=j{v.seen=Some(from);v.seen_t=6.;v.replan=0.}
if j==0{self.a[0].hurt=0.45;s.play(HURT,0.8)}if by==0&&j!=0{self.a[0].hit=0.15;if head{self.a[0].head=0.15}s.play(if head{HEAD}else{HIT},1.)}
if self.a[j].hp>0.{return}let v=&mut self.a[j];v.alive=false;v.hp=0.;v.dead_t=0.;v.respawn=3.;v.deaths+=1;let p=v.pos;if std::mem::take(&mut v.rocket){self.rocket=Some(p)}if by!=j{self.a[by].kills+=1;}
let msg=format!("{}  >  {}{}",self.name_of(by),self.name_of(j),if head{"  [HEADSHOT]"}else{how});if self.a.len()<40||by==0||j==0||rnd(0,4)==0{self.feed.insert(0,(msg,5.,head));self.feed.truncate(6);}
self.burst(p+Vec3::Y,Vec3::Y,col(180,20,20),10);if by==0||j==0{s.play(KILL,0.7)}
if !self.solo()&&self.a[by].team!=self.a[j].team{let t=self.a[by].team;self.score[t]+=1;if self.score[t]>=self.target{self.over=true;self.winner=t}}}
fn shoot(&mut self,w:&World,ai:usize,d:Vec3,range:f32,dmg:f32,trace:bool,s:&Sfx){let o=self.a[ai].eye();let wall=w.raycast(o,d,range).unwrap_or(range);let(mut bt,mut hit)=(wall,None);
for(j,a)in self.a.iter().enumerate(){if j==ai||!a.alive||a.team==self.a[ai].team{continue}let e=a.pos;let rel=e+Vec3::Y-o;let t=rel.dot(d);if t< -1.||t>bt+1.||(rel-d*t).length_squared()>2.25{continue}
for(r,lo,hi,h)in[(0.22,1.6,2.0,true),(0.38,0.,1.6,false)]{if let Some(t)=ray_box(o,d,e+vec3(-r,lo,-r),e+vec3(r,hi,r)){if t<bt{bt=t;hit=Some((j,h))}}}}
let p=o+d*bt;let r=right(self.a[ai].yaw);let muzzle=o+d*0.9+r*0.14-r.cross(d)*0.1;
if let Some((j,h))=hit{let fall=1.-0.45*(bt/range).clamp(0.,1.);self.damage(j,dmg*fall*if h{2.5}else{1.},h,ai,"",s);self.burst(p,-d,col(170,20,20),4)}else if wall<range&&ai==0{self.burst(p,Vec3::Y,col(200,200,190),4)}
if trace&&self.trc.len()<300{self.trc.push((muzzle,p,0.06))}}
fn aim_dir(yaw:f32,pitch:f32,sp:f32)->Vec3{let(f,r)=(fwd(yaw,pitch),right(yaw));(f+r*(gauss()*sp)+r.cross(f)*(gauss()*sp)).normalize()}
fn throw(&mut self,i:usize,v:Vec3){let a=&mut self.a[i];if a.nades<1{return}a.nades-=1;let p=a.eye()+fwd(a.yaw,0.)*0.3;self.nades.push((p,v,2.2,i));}
fn explode(&mut self,w:&World,p:Vec3,by:usize,rad:f32,power:f32,how:&str,s:&Sfx){self.booms.push((p,0.35));self.burst(p,Vec3::Y,col(255,150,40),24);self.burst(p,Vec3::Y,col(90,90,90),16);s.play(BOOM,(1.-p.distance(self.a[0].pos)/90.).max(0.));
for j in 0..self.a.len(){let a=&self.a[j];if !a.alive||(j!=by&&a.team==self.a[by].team){continue}let c=a.pos+Vec3::Y;let d=c.distance(p);if d<rad&&(Self::los(w,p+Vec3::Y*0.4,c)||Self::los(w,p+Vec3::Y*0.4,a.eye())){self.damage(j,power*(1.-d/rad),false,by,how,s)}}}
fn fire(&mut self,w:&World,s:&Sfx){let p=&mut self.a[0];let k=p.weapon;let wd=&W[k];p.mag[k]-=1;p.cd+=60./wd.rpm;if k==RL{p.kick=1.;p.flash=0.08;let(y,t)=(p.yaw,p.pitch);self.launch(0,y,t,wd.spread);s.play(SND[k],1.);return}
let sp=(wd.spread+(wd.aspread-wd.spread)*p.ads)*(1.+flat(p.vel).length()*0.08+if p.grounded{0.}else{1.5});let(yaw,pitch)=(p.yaw,p.pitch);
for _ in 0..wd.pellets{self.shoot(w,0,Self::aim_dir(yaw,pitch,sp),wd.range,wd.dmg,wd.pellets==1||rnd(0.,1.)<0.4,s)}
let p=&mut self.a[0];p.pitch=(p.pitch+wd.recoil*0.0045*(1.-0.4*p.ads)).min(1.5);p.yaw+=gauss()*wd.recoil*0.0015;p.kick=1.;p.flash=0.05;s.play(SND[k],1.)}
fn launch(&mut self,i:usize,yaw:f32,pitch:f32,sp:f32){let d=Self::aim_dir(yaw,pitch,sp);let p=self.a[i].eye()+d*0.8;self.shots.push((p,d,i,5.));}
fn swap(&mut self,k:usize,s:&Sfx){let p=&mut self.a[0];if k!=p.weapon&&(k!=RL||p.rocket){p.weapon=k;p.reload=0.;p.cd=0.35;s.play(CLICK,1.)}}
fn player(&mut self,w:&World,dt:f32,c:&Cmd,s:&Sfx){
let p=&mut self.a[0];p.yaw+=c.look.x;p.pitch=(p.pitch+c.look.y).clamp(-1.5,1.5);
let f=vec3(p.yaw.sin(),0.,-p.yaw.cos());let wish=(f*c.mv.y+right(p.yaw)*c.mv.x).clamp_length_max(1.);let sprint=c.sprint&&p.ads<0.1&&c.mv.y>0.;
let spd=(if sprint{8.5}else{5.6})*(1.-0.45*p.ads);let k=((if p.grounded{14.}else{3.})*dt).min(1.);p.vel.x+=(wish.x*spd-p.vel.x)*k;p.vel.z+=(wish.z*spd-p.vel.z)*k;
if w.ladder(p.pos)&&(c.mv.y!=0.||c.up){p.vel=vec3(wish.x*2.5,0.,wish.z*2.5);w.walk(&mut p.pos,&mut p.vel,dt,0.35,1.8,&mut p.grounded);p.vel.y=0.;let ny=p.pos+vec3(0.,if c.mv.y<0.{-3.}else{3.5}*dt,0.);if !w.blocked(ny,0.35,1.8){p.pos=ny}p.grounded=false}
else{if p.grounded&&c.jump{p.vel.y=7.6}w.walk(&mut p.pos,&mut p.vel,dt,0.35,1.8,&mut p.grounded)}
if p.grounded{p.bob+=dt*flat(p.vel).length()*1.6}
if let Some(k)=c.slot{self.swap(k,s)}else if c.cycle!=0{let n=if self.a[0].rocket{6}else{5};let k=(self.a[0].weapon as i32+c.cycle).rem_euclid(n) as usize;self.swap(k,s)}
if c.nade&&self.a[0].nades>0{let a=&self.a[0];let v=fwd(a.yaw,a.pitch)*20.+Vec3::Y*4.;self.throw(0,v);s.play(CLICK,1.)}
let p=&mut self.a[0];let wd=&W[p.weapon];let k=p.weapon;let t=(c.aim&&p.reload<=0.&&!sprint) as i32 as f32;p.ads+=(t-p.ads)*(12.*dt).min(1.);
p.cd=(p.cd-dt).max(-dt);
if p.reload>0.{p.reload-=dt;if p.reload<=0.{let take=(wd.mag-p.mag[k]).min(p.res[k]);p.mag[k]+=take;p.res[k]-=take}}
let trig=if wd.auto{c.fire}else{c.tap};let mut shoot=false;
if trig&&p.reload<=0.&&p.cd<=0.&&!sprint{if p.mag[k]>0{shoot=true}else if p.res[k]>0{p.reload=wd.reload;p.ads=0.;s.play(CLICK,1.)}else{s.play(CLICK,1.);p.cd=0.3}}
if shoot{self.fire(w,s)}
let p=&mut self.a[0];if p.weapon==RL&&p.mag[RL]==0&&p.res[RL]==0{p.rocket=false;p.weapon=0;p.cd=0.5;self.rocket_t=20.}
let p=&mut self.a[0];if c.reload&&p.mag[k]<wd.mag&&p.res[k]>0&&p.reload<=0.{p.reload=wd.reload;p.ads=0.;s.play(CLICK,1.)}}
fn los(w:&World,a:Vec3,b:Vec3)->bool{let d=b-a;let l=d.length();l<0.01||w.raycast(a,d/l,l).map_or(true,|t|t>l-0.3)}
fn bot(&mut self,w:&World,i:usize,dt:f32,s:&Sfx){let[aim,react,rpm,dmg,spread]=DIFF[self.diff].2;
let mut b=std::mem::take(&mut self.a[i]);for t in[&mut b.tt,&mut b.st,&mut b.replan,&mut b.bt,&mut b.rt,&mut b.cd,&mut b.wander,&mut b.gcd,&mut b.seen_t]{*t-=dt}
let k=b.weapon;if b.reload>0.{b.reload-=dt;if b.reload<=0.{if k==RL{let n=b.res[k].min(1);b.res[k]-=n;b.mag[k]=n}else{b.mag[k]=W[k].mag}}}else if b.mag[k]<=0{if k==RL&&b.res[k]<=0{b.rocket=false;b.weapon=b.base;self.rocket_t=20.}else{b.reload=W[k].reload}}
if b.target.map_or(false,|t|!self.a[t].alive){b.target=None;b.seen=None}
if b.tt<=0.{b.tt=frange(0.22,0.38);let range=if k==2{100.}else{65.};let f=fwd(b.yaw,0.);let eye=b.eye();
let mut c:Vec<(f32,usize)>=self.a.iter().enumerate().filter(|(j,a)|*j!=i&&a.alive&&a.team!=b.team).filter_map(|(j,a)|{let d=a.pos-b.pos;let l=d.length();(l<range&&(l<14.||b.target==Some(j)||f.dot(flat(d).normalize_or_zero())> -0.2)).then_some((l,j))}).collect();c.sort_by(|a,b|a.0.total_cmp(&b.0));
let best=c.iter().take(6).find(|&&(_,j)|Self::los(w,eye,self.a[j].eye())||Self::los(w,eye,self.a[j].pos+Vec3::Y)).map(|x|x.1);
if best.is_some()&&best!=b.target{b.rt=react*frange(0.7,1.3)}if best.is_none()&&b.target.is_some(){b.replan=0.}b.target=best}
let(mut want,spd,mut yaw,mut pitch,mut dist)=(Vec3::ZERO,if b.target.is_some(){4.6}else if b.seen_t>0.{5.}else{6.2},b.yaw,0.,1e9);
if let Some(t)=b.target{let o=&self.a[t];b.seen=Some(o.pos);b.seen_t=7.;let lead=o.vel*(dist_time(b.pos,o.pos));let d=o.eye()+flat(lead)-b.eye()-Vec3::Y*0.3;let hd=flat(d).length();dist=d.length();
if b.bt<=0.{b.bt=0.5;let e=aim*(1.+dist/60.);b.by=gauss()*e;b.bp=gauss()*e*0.6}yaw=d.x.atan2(-d.z)+b.by;pitch=d.y.atan2(hd)+b.bp;
if b.st<=0.{b.st=frange(0.5,1.4);b.sdir=if rnd(0,2)==0{-1.}else{1.};if b.grounded&&dist<20.&&self.diff>1&&rnd(0,4)==0{b.jreq=true}}
if hd>0.01{let dir=flat(d)/hd;let pref=[18.,6.,40.,10.,12.,22.][k];let hurt=b.hp<35.||b.reload>0.;let fw=if hurt{-1.}else if hd>pref+6.{1.}else if hd<pref-4.{-0.7}else{0.1};want=(vec3(-dir.z,0.,dir.x)*(0.9*b.sdir)+dir*fw).normalize_or_zero()}
if b.gcd<=0.&&b.nades>0&&dist>9.&&dist<30.&&self.diff>0{b.gcd=frange(20.,40.);let tg=flat(o.pos-b.pos);let t_=(tg.length()/16.).clamp(0.6,1.6);let v=tg/t_+vec3(gauss()*3.,0.,gauss()*3.)+Vec3::Y*((o.pos.y-b.pos.y-1.6)/t_+9.*t_);self.a[i]=b;self.throw(i,v);b=std::mem::take(&mut self.a[i]);}}
else{want=self.follow(w,&mut b);if want.length()>0.01{yaw=want.x.atan2(-want.z)}}
let turn=if b.target.is_some(){6.+self.diff as f32*2.}else{6.}*dt;let diff=|a:f32,c:f32|(c-a+PI).rem_euclid(2.*PI)-PI;b.yaw+=diff(b.yaw,yaw).clamp(-turn,turn);b.pitch+=(pitch-b.pitch).clamp(-turn*0.8,turn*0.8);
let kk=(10.*dt).min(1.);b.vel.x+=(want.x*spd-b.vel.x)*kk;b.vel.z+=(want.z*spd-b.vel.z)*kk;
if(b.jreq||b.stuck>0.5)&&b.grounded{b.vel.y=7.6;b.jreq=false;if b.stuck>1.4{b.stuck=0.;b.replan=0.;b.path.clear();b.sdir= -b.sdir}}
w.walk(&mut b.pos,&mut b.vel,dt,0.35,1.8,&mut b.grounded);let moved=flat(b.pos-b.last).length();b.last=b.pos;b.bob+=moved*2.5;
if want.length()>0.1&&moved<dt*0.8{b.stuck+=dt}else{b.stuck=(b.stuck-dt).max(0.)}
if b.cd<= -0.6{b.burst=0.}
let fire=b.target.is_some()&&b.rt<=0.&&b.cd<=0.&&b.reload<=0.&&b.mag[k]>0&&diff(b.yaw,yaw).abs()<0.14&&(pitch-b.pitch).abs()<0.14&&dist<W[k].range.min(100.)&&(k!=RL||dist>8.);
if fire{let mult=[1.,0.25,0.15,1.6,0.6,0.1][k];b.cd=60./(rpm*mult);b.burst+=1.;if(k==0||k==3)&&b.burst>=frange(4.,9.){b.cd=frange(0.25,0.6);b.burst=0.}b.mag[k]-=1;b.flash=0.05}
let(y,p,pos)=(b.yaw,b.pitch,b.pos);self.a[i]=b;
if fire{let d=pos.distance(self.a[0].pos);if d<45.&&self.heard<3{self.heard+=1;s.play(SND[k],0.4*(1.-d/45.))}
if k==RL{self.launch(i,y,p,spread*0.5);return}
let(n,m,sp)=match k{1=>(6,0.7,spread+0.04),2=>(1,6.,spread*0.3),3=>(1,0.7,spread*1.4),_=>(1,1.,spread)};for _ in 0..n{self.shoot(w,i,Self::aim_dir(y,p,sp),W[k].range,dmg*m,true,s)}}}
fn goal(&self,b:&Actor)->Option<Vec3>{
if let Some(p)=self.rocket{if !b.rocket&&flat(p-b.pos).length()<45.&&b.hp>50.{return Some(p)}}
if b.seen_t>0.&&b.hp>=35.{if let Some(p)=b.seen{if flat(p-b.pos).length()>2.{return Some(p)}}}
let need=if b.hp<60.{Some(0)}else if b.armor<1.&&rnd(0,3)==0{Some(3)}else if b.nades<1{Some(2)}else{None};
let near=|p:Vec3,r:f32|flat(p-b.pos).length()<r;
if let Some(k)=need{if let Some(it)=self.items.iter().filter(|it|it.kind==k&&it.wait<=0.&&near(it.pos,35.)).min_by(|x,y|x.pos.distance_squared(b.pos).total_cmp(&y.pos.distance_squared(b.pos))){return Some(it.pos)}}
if let Some(d)=self.drops.iter().find(|d|near(d.0,60.)&&d.1<15.){return Some(d.0)}
let mut best=None;let mut bd=1e9;for _ in 0..8{let j=rnd(0,self.a.len());let a=&self.a[j];if a.alive&&a.team!=b.team{let d=a.pos.distance(b.pos);if d<bd{bd=d;best=Some(a.pos)}}}
best.map(|p|p+vec3(frange(-10.,10.),0.,frange(-10.,10.)))}
fn follow(&self,w:&World,b:&mut Actor)->Vec3{
if b.replan<=0.||b.pi>=b.path.len(){b.replan=frange(2.,3.5);b.path.clear();b.pi=0;if let Some(h)=w.node_near(b.pos){
let goal=self.goal(b).map(|p|{let d=flat(p-b.pos);if d.length()>45.{vec3(b.pos.x,p.y,b.pos.z)+d.normalize()*40.+right(d.x.atan2(-d.z))*frange(-14.,14.)}else{p}}).and_then(|p|w.node_near(p)).or_else(||World::pick(&w.main));if let Some(g)=goal{b.path=w.path(h,g)}}}
while b.pi<b.path.len()&&flat(w.pos(b.path[b.pi])-b.pos).length()<0.7{b.pi+=1}
if b.pi>=b.path.len(){if b.wander<=0.{b.wander=frange(0.6,1.4);let a=frange(0.,2.*PI);b.wdir=vec3(a.cos(),0.,a.sin())}return b.wdir*0.5}
let n=w.pos(b.path[b.pi]);let d=flat(n-b.pos);if n.y>b.pos.y+0.45&&d.length()<1.6{b.jreq=true}d.normalize_or_zero()}
pub fn standings(&self)->Vec<usize>{let mut o:Vec<usize>=(0..self.a.len()).collect();o.sort_by_key(|&i|(-self.a[i].kills,self.a[i].deaths));o}
fn loot(&mut self,dt:f32,s:&Sfx){
for it in &mut self.items{it.wait-=dt;if it.wait>0.{continue}
for(j,a)in self.a.iter_mut().enumerate(){if !a.alive||a.pos.distance_squared(it.pos)>2.{continue}
let got=match it.kind{0 if a.hp<100.=>{a.hp=(a.hp+50.).min(100.);"+50 HEALTH"}1 if (0..RL).any(|k|a.res[k]<W[k].res)=>{for k in 0..RL{a.res[k]=(a.res[k]+W[k].res/3).min(W[k].res)}"AMMO"}2 if a.nades<5=>{a.nades=(a.nades+2).min(5);"+2 GRENADES"}3 if a.armor<100.=>{a.armor=(a.armor+50.).min(100.);"+50 ARMOR"}_=>continue};
it.wait=25.;if j==0{self.note=(got.into(),2.);s.play(PICK,1.)}break}}
let a=&mut self.a;let note=&mut self.note;self.drops.retain_mut(|d|{d.1=(d.1-dt*9.).max(0.);if d.1>0.{return true}
for(j,a)in a.iter_mut().enumerate(){if a.alive&&a.pos.distance_squared(d.0)<4.{a.hp=100.;a.armor=100.;a.nades=5;a.boost=20.;for k in 0..RL{a.res[k]=W[k].res;a.mag[k]=W[k].mag}if j==0{*note=("CARE PACKAGE: FULL GEAR + 20s DAMAGE BOOST".into(),3.);s.play(PICK,1.)}return false}}true});}
pub fn update(&mut self,w:&World,dt:f32,c:&Cmd,s:&Sfx){self.heard=0;
for t in &mut self.trc{t.2-=dt}self.trc.retain(|t|t.2>0.);for b in &mut self.booms{b.1-=dt}self.booms.retain(|b|b.1>0.);
for q in &mut self.parts{q.2-=dt;q.1.y-=9.*dt;let n=q.0+q.1*dt;if w.solid_at(n){q.1=Vec3::ZERO}else{q.0=n}}self.parts.retain(|q|q.2>0.);
for f in &mut self.feed{f.1-=dt}self.feed.retain(|f|f.1>0.);self.note.1-=dt;if self.over{return}
for i in 0..self.a.len(){let a=&mut self.a[i];a.kick=(a.kick-dt*9.).max(0.);a.flash-=dt;a.hurt-=dt;a.hit-=dt;a.head-=dt;a.boost-=dt;if !a.alive{a.dead_t+=dt;a.respawn-=dt;if a.respawn<=0.{self.spawn(w,i)}}}
if self.a[0].alive{let p=self.a[0].pos;if p.y< -2.||w.blocked(p,0.3,1.7){if let Some(u)=w.node_near(p).or_else(||World::pick(&w.spawns)){self.a[0].pos=w.pos(u);self.a[0].vel=Vec3::ZERO}}self.player(w,dt,c,s)}
for i in 1..self.a.len(){if self.a[i].alive{self.bot(w,i,dt,s)}}
let mut boom=vec![];self.nades.retain_mut(|g|{g.2-=dt;g.1.y-=18.*dt;for ax in 0..3{let mut n=g.0;n[ax]+=g.1[ax]*dt;if w.solid_at(n){g.1[ax]*= -0.35;if ax==1{g.1.x*=0.7;g.1.z*=0.7}}else{g.0=n}}if g.2>0.{true}else{boom.push((g.0,g.3));false}});for(p,by)in boom{self.explode(w,p,by,5.5,150.,"  [GRENADE]",s)}
let mut hits=vec![];let actors=&self.a;self.shots.retain_mut(|r|{r.3-=dt;for _ in 0..4{r.0+=r.1*(42.*dt/4.);if r.3<=0.||w.solid_at(r.0)||actors.iter().enumerate().any(|(j,a)|j!=r.2&&a.alive&&a.team!=actors[r.2].team&&(a.pos+Vec3::Y).distance_squared(r.0)<1.){hits.push((r.0-r.1*0.4,r.2));return false}}true});
for r in &self.shots{if self.parts.len()<900{self.parts.push((r.0-r.1*0.5,-r.1+vec3(gauss(),gauss()+1.,gauss()),0.35,0.16,col(180,180,180)))}}
for(p,by)in hits{self.explode(w,p,by,7.,W[RL].dmg,"  [ROCKET]",s)}
if let Some(p)=&mut self.rocket{p.y=w.ground(*p,0.2,p.y+0.3);}
if let Some(p)=self.rocket{if let Some(j)=(0..self.a.len()).find(|&j|self.a[j].alive&&self.a[j].pos.distance_squared(p)<2.5){let a=&mut self.a[j];a.rocket=true;a.weapon=RL;a.mag[RL]=1;a.res[RL]=3;a.reload=0.;a.cd=0.6;self.rocket=None;if j==0{self.note=("ROCKET LAUNCHER: 4 ROCKETS".into(),3.);s.play(PICK,1.)}}}
else if self.rocket_t>0.{self.rocket_t-=dt;if self.rocket_t<=0.{let cand:Vec<usize>=(0..300).filter_map(|_|World::pick(&w.spawns)).filter(|&u|in_arena(w,w.pos(u),self.arena,None)).collect();self.rocket=World::pick(&cand).map(|u|w.pos(u));self.note=("THE ROCKET LAUNCHER HAS REAPPEARED".into(),3.)}}
self.drop_t-=dt;if self.drop_t<=0.{self.drop_t=if self.mode==3{12.}else{30.};if self.drops.len()<if self.mode==3{8}else{3}{let cand:Vec<usize>=(0..200).filter_map(|_|World::pick(&w.spawns)).filter(|&u|in_arena(w,w.pos(u),self.arena*0.7,None)).collect();if let Some(u)=World::pick(&cand){self.drops.push((w.pos(u),45.));self.note=("CARE PACKAGE INCOMING".into(),3.)}}}
self.loot(dt,s);
if self.solo(){self.left-=dt;if self.left<=0.{self.left=0.;self.over=true;self.winner=self.standings()[0]}}}}
fn dist_time(a:Vec3,b:Vec3)->f32{(a.distance(b)/300.).min(0.15)}

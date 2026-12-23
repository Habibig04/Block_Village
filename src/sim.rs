use crate::world::World;
use macroquad::audio::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range as rnd;
use std::f32::consts::PI;
pub struct Wd{pub name:&'static str,pub file:&'static str,pub dmg:f32,pub rpm:f32,pub mag:i32,pub res:i32,pub reload:f32,pub spread:f32,pub aspread:f32,pub pellets:i32,pub recoil:f32,pub auto:bool,pub range:f32,pub fov:f32,pub hip:Vec3,pub ads:Vec3,pub len:f32}
macro_rules! wd{($($n:expr,$f:expr,$d:expr,$r:expr,$m:expr,$s:expr,$rl:expr,$sp:expr,$a:expr,$p:expr,$rc:expr,$au:expr,$rg:expr,$fv:expr,$hy:expr,$hz:expr,$ay:expr,$az:expr,$l:expr;)*)=>{[$(Wd{name:$n,file:$f,dmg:$d,rpm:$r,mag:$m,res:$s,reload:$rl,spread:$sp,aspread:$a,pellets:$p,recoil:$rc,auto:$au,range:$rg,fov:$fv,hip:vec3(0.2,$hy,$hz),ads:vec3(0.,$ay,$az),len:$l}),*]}}
pub const W:[Wd;4]=wd!("SCAR","scar",24.,600.,30,180,2.1,0.022,0.006,1,1.1,true,120.,48.,-0.17,-0.62,-0.088,-0.5,0.95;"SHOTGUN","shotgun",11.,70.,8,40,2.6,0.06,0.04,10,4.5,false,50.,52.,-0.17,-0.66,-0.085,-0.52,1.0;"SNIPER","sniper",110.,45.,5,25,3.2,0.03,0.0004,1,5.5,false,300.,12.,-0.19,-0.8,-0.12,-0.7,1.35;"TEC-9","tec9",14.,900.,32,192,1.7,0.04,0.016,1,0.8,true,60.,54.,-0.15,-0.5,-0.07,-0.42,0.55;);
pub const DIFF:[(&str,&str,[f32;5]);4]=[("EASY","Slow reactions and loose aim",[0.16,1.,150.,6.,0.06]),("NORMAL","Balanced opponents",[0.1,0.7,210.,8.,0.04]),("HARD","Fast reactions and tight aim",[0.05,0.45,280.,9.,0.025]),("NIGHTMARE","Relentless, precise and fast",[0.025,0.22,360.,10.,0.012])];
pub const MODES:[(&str,&str);3]=[("TEAM DEATHMATCH  5 v 5","Five against five. First team to the point target wins."),("TEAM DEATHMATCH  10 v 10","Ten against ten. First team to the point target wins."),("SINGLE  FREE FOR ALL","Everyone for themselves. Most kills when time runs out wins.")];
pub const TARGETS:[i32;8]=[25,50,100,150,200,300,400,500];pub const TIMES:[i32;4]=[2,5,10,15];
pub fn frange(a:f32,b:f32)->f32{rnd(a,b)}
pub fn gauss()->f32{(rnd(0.,1.)+rnd(0.,1.)+rnd(0.,1.)-1.5f32)*0.8}
pub fn fwd(yaw:f32,p:f32)->Vec3{vec3(p.cos()*yaw.sin(),p.sin(),-p.cos()*yaw.cos())}
pub fn right(yaw:f32)->Vec3{vec3(yaw.cos(),0.,yaw.sin())}
fn flat(v:Vec3)->Vec3{vec3(v.x,0.,v.z)}
pub struct Sfx{s:Vec<Sound>,pub vol:f32}
impl Sfx{
pub async fn new()->Sfx{let mut s=vec![];for(dur,f0,noise,decay,vol)in[(0.14,120.,0.8,18.,0.7),(0.35,70.,0.85,9.,0.9),(0.5,55.,0.7,7.,1.),(0.09,160.,0.85,25.,0.6),(0.05,900.,0.2,30.,0.4),(0.08,1400.,0.1,20.,0.5),(0.2,90.,0.5,12.,0.7),(0.2,300.,0.3,12.,0.5),(0.05,600.,0.5,30.,0.4)]{
let n=(22050.*dur) as u32;let mut w=b"RIFF".to_vec();w.extend((36+n*2).to_le_bytes());w.extend(b"WAVEfmt ");for x in[16u32,0x10001,22050,44100,0x100002]{w.extend(x.to_le_bytes())}w.extend(b"data");w.extend((n*2).to_le_bytes());let mut ph=0f32;
for i in 0..n{let t=i as f32/n as f32;ph+=f0*(1.-0.7*t)/22050.;let v=((ph*PI*2.).sin()*(1.-noise)+rnd(-1.,1.)*noise)*(-t*decay as f32).exp()*vol;w.extend(((v.clamp(-1.,1.)*30000.) as i16).to_le_bytes())}
if let Ok(x)=load_sound_from_bytes(&w).await{s.push(x)}}Sfx{s,vol:0.8}}
pub fn play(&self,i:usize,v:f32){if let Some(s)=self.s.get(i){if v*self.vol>0.01{play_sound(s,PlaySoundParams{looped:false,volume:v*self.vol})}}}}
pub const HIT:usize=4;pub const HEAD:usize=5;pub const HURT:usize=6;pub const KILL:usize=7;pub const CLICK:usize=8;
#[derive(Default)]pub struct Cmd{pub look:Vec2,pub mv:Vec2,pub fire:bool,pub tap:bool,pub aim:bool,pub jump:bool,pub up:bool,pub sprint:bool,pub reload:bool,pub slot:Option<usize>,pub cycle:i32}
#[derive(Default,Clone)]pub struct Actor{pub team:usize,pub kills:i32,pub deaths:i32,pub weapon:usize,pub alive:bool,grounded:bool,pub pos:Vec3,pub vel:Vec3,last:Vec3,wdir:Vec3,pub yaw:f32,pub pitch:f32,pub hp:f32,pub dead_t:f32,pub respawn:f32,pub mag:[i32;4],pub res:[i32;4],cd:f32,pub reload:f32,pub ads:f32,pub kick:f32,pub flash:f32,pub bob:f32,pub hurt:f32,pub hit:f32,pub head:f32,target:Option<usize>,tt:f32,rt:f32,st:f32,sdir:f32,replan:f32,stuck:f32,wander:f32,bt:f32,by:f32,bp:f32,path:Vec<usize>,pi:usize,jreq:bool}
impl Actor{pub fn eye(&self)->Vec3{self.pos+vec3(0.,1.62,0.)}}
pub struct Match{pub mode:usize,pub diff:usize,pub target:i32,pub left:f32,pub a:Vec<Actor>,pub score:[i32;2],pub over:bool,pub winner:usize,pub feed:Vec<(String,f32,bool)>,pub trc:Vec<(Vec3,Vec3,f32)>,pub parts:Vec<(Vec3,Vec3,f32,f32,Color)>,pub name:String}
fn ray_box(o:Vec3,d:Vec3,lo:Vec3,hi:Vec3)->Option<f32>{let(mut t0,mut t1)=(0f32,1e30f32);for i in 0..3{if d[i].abs()<1e-8{if o[i]<lo[i]||o[i]>hi[i]{return None}continue}let(a,b)=((lo[i]-o[i])/d[i],(hi[i]-o[i])/d[i]);t0=t0.max(a.min(b));t1=t1.min(a.max(b));if t0>t1{return None}}Some(t0)}
impl Match{
pub fn solo(&self)->bool{self.mode==2}
pub fn name_of(&self,i:usize)->String{if i==0{self.name.clone()}else{format!("BOT {i}")}}
pub fn new(w:&World,mode:usize,diff:usize,target:i32,mins:i32,node:usize,name:String)->Match{
let n=if mode==0{10}else if mode==1{20}else{10};let mut m=Match{mode,diff,target,left:mins as f32*60.,a:vec![],score:[0;2],over:false,winner:0,feed:vec![],trc:vec![],parts:vec![],name};
for i in 0..n{let mut a=Actor{team:if mode==2{i}else{(i>=n/2) as usize},replan:frange(0.,2.),tt:frange(0.,0.3),wdir:Vec3::X,..Default::default()};if let Some(u)=World::pick(&w.spawns){a.pos=w.pos(u)}m.a.push(a);}
m.place(0,w.pos(node));for i in 1..n{if m.solo(){m.spawn(w,i)}else{let p=m.far(w,i);m.place(i,p)}}m}
fn far(&self,w:&World,i:usize)->Vec3{let from=self.a[0].pos;let ally=self.a[i].team==self.a[0].team;let mut best=self.a[i].pos;let mut bs=-1e9;
for _ in 0..if ally{400}else{40}{let Some(u)=World::pick(if ally{&w.main}else{&w.spawns})else{break};let p=w.pos(u);let d=flat(p-from).length();if(ally&&d<8.)||(!ally&&!w.inner(p)){continue}let s=if ally{1000.-(d-25.).abs()}else{d};if s>bs{bs=s;best=p}}best}
fn place(&mut self,i:usize,p:Vec3){let o=&self.a[i];let mut a=Actor{team:o.team,kills:o.kills,deaths:o.deaths,weapon:o.weapon,replan:0.,tt:frange(0.,0.3),wdir:Vec3::X,pos:p,last:p,alive:true,grounded:true,hp:100.,yaw:frange(-PI,PI),..Default::default()};for k in 0..4{a.mag[k]=W[k].mag;a.res[k]=W[k].res}self.a[i]=a;}
fn spawn(&mut self,w:&World,i:usize){let mut best=self.a[i].pos;let mut bs=-1.;for _ in 0..40{let Some(u)=World::pick(&w.spawns)else{break};let p=w.pos(u);if !w.inner(p){continue}
let md=self.a.iter().enumerate().filter(|(j,a)|*j!=i&&a.alive&&a.team!=self.a[i].team).map(|(_,a)|flat(a.pos-p).length()).fold(1e9,f32::min);if md>bs{bs=md;best=p}}self.place(i,best)}
fn burst(&mut self,p:Vec3,n:Vec3,c:Color,k:i32){for _ in 0..k{self.parts.push((p,n*frange(1.,3.)+vec3(gauss()*2.,gauss()*2.+1.,gauss()*2.),frange(0.3,0.8),frange(0.06,0.14),c))}}
fn damage(&mut self,j:usize,d:f32,head:bool,by:usize,s:&Sfx){if self.over||!self.a[j].alive{return}self.a[j].hp-=d;
if j==0{self.a[0].hurt=0.45;s.play(HURT,0.8)}if by==0{self.a[0].hit=0.15;if head{self.a[0].head=0.15}s.play(if head{HEAD}else{HIT},1.)}
if self.a[j].hp>0.{return}let v=&mut self.a[j];v.alive=false;v.hp=0.;v.dead_t=0.;v.respawn=3.;v.deaths+=1;let p=v.pos;self.a[by].kills+=1;
let msg=format!("{}  >  {}{}",self.name_of(by),self.name_of(j),if head{"  [HEADSHOT]"}else{""});self.feed.insert(0,(msg,6.,head));self.feed.truncate(6);
self.burst(p+Vec3::Y,Vec3::Y,Color::from_rgba(180,20,20,255),14);if by==0||j==0{s.play(KILL,0.7)}
if !self.solo(){let t=self.a[by].team;self.score[t]+=1;if self.score[t]>=self.target{self.over=true;self.winner=t}}}
fn shoot(&mut self,w:&World,ai:usize,d:Vec3,range:f32,dmg:f32,trace:bool,s:&Sfx){let o=self.a[ai].eye();let wall=w.raycast(o,d,range).unwrap_or(range);let(mut bt,mut hit)=(wall,None);
for(j,a)in self.a.iter().enumerate(){if j==ai||!a.alive||a.team==self.a[ai].team{continue}let e=a.pos;
for(r,lo,hi,h)in[(0.22,1.6,2.0,true),(0.38,0.,1.6,false)]{if let Some(t)=ray_box(o,d,e+vec3(-r,lo,-r),e+vec3(r,hi,r)){if t<bt{bt=t;hit=Some((j,h))}}}}
let p=o+d*bt;let r=right(self.a[ai].yaw);let muzzle=o+d*0.9+r*0.14-r.cross(d)*0.1;
if let Some((j,h))=hit{let fall=1.-0.45*(bt/range).clamp(0.,1.);self.damage(j,dmg*fall*if h{2.5}else{1.},h,ai,s);self.burst(p,-d,Color::from_rgba(170,20,20,255),6)}else if wall<range{self.burst(p,Vec3::Y,Color::from_rgba(200,200,190,255),4)}
if trace{self.trc.push((muzzle,p,0.06))}}
fn aim_dir(yaw:f32,pitch:f32,sp:f32)->Vec3{let(f,r)=(fwd(yaw,pitch),right(yaw));(f+r*(gauss()*sp)+r.cross(f)*(gauss()*sp)).normalize()}
fn fire(&mut self,w:&World,s:&Sfx){let p=&mut self.a[0];let k=p.weapon;let wd=&W[k];p.mag[k]-=1;p.cd+=60./wd.rpm;
let sp=(wd.spread+(wd.aspread-wd.spread)*p.ads)*(1.+flat(p.vel).length()*0.08+if p.grounded{0.}else{1.5});let(yaw,pitch)=(p.yaw,p.pitch);
for _ in 0..wd.pellets{self.shoot(w,0,Self::aim_dir(yaw,pitch,sp),wd.range,wd.dmg,wd.pellets==1||rnd(0.,1.)<0.4,s)}
let p=&mut self.a[0];p.pitch=(p.pitch+wd.recoil*0.0045*(1.-0.4*p.ads)).min(1.5);p.yaw+=gauss()*wd.recoil*0.0015;p.kick=1.;p.flash=0.05;s.play(k,1.)}
fn swap(&mut self,k:usize,s:&Sfx){let p=&mut self.a[0];if k!=p.weapon{p.weapon=k;p.reload=0.;p.cd=0.35;s.play(CLICK,1.)}}
fn player(&mut self,w:&World,dt:f32,c:&Cmd,s:&Sfx){
let p=&mut self.a[0];p.yaw+=c.look.x;p.pitch=(p.pitch+c.look.y).clamp(-1.5,1.5);
let f=vec3(p.yaw.sin(),0.,-p.yaw.cos());let wish=(f*c.mv.y+right(p.yaw)*c.mv.x).clamp_length_max(1.);let sprint=c.sprint&&p.ads<0.1&&c.mv.y>0.;
let spd=(if sprint{8.}else{5.4})*(1.-0.45*p.ads);let k=((if p.grounded{14.}else{3.})*dt).min(1.);p.vel.x+=(wish.x*spd-p.vel.x)*k;p.vel.z+=(wish.z*spd-p.vel.z)*k;
if w.ladder(p.pos)&&(c.mv.y!=0.||c.up){p.vel=vec3(wish.x*2.5,0.,wish.z*2.5);w.walk(&mut p.pos,&mut p.vel,dt,0.35,1.8,&mut p.grounded);p.vel.y=0.;let ny=p.pos+vec3(0.,if c.mv.y<0.{-3.}else{3.5}*dt,0.);if !w.blocked(ny,0.35,1.8){p.pos=ny}p.grounded=false}
else{if p.grounded&&c.jump{p.vel.y=7.6}w.walk(&mut p.pos,&mut p.vel,dt,0.35,1.8,&mut p.grounded)}
if p.grounded{p.bob+=dt*flat(p.vel).length()*1.6}
if let Some(k)=c.slot{self.swap(k,s)}else if c.cycle!=0{let k=(self.a[0].weapon as i32+c.cycle).rem_euclid(4) as usize;self.swap(k,s)}
let p=&mut self.a[0];let wd=&W[p.weapon];let k=p.weapon;let t=(c.aim&&p.reload<=0.&&!sprint) as i32 as f32;p.ads+=(t-p.ads)*(12.*dt).min(1.);
p.cd=(p.cd-dt).max(-dt);
if p.reload>0.{p.reload-=dt;if p.reload<=0.{let take=(wd.mag-p.mag[k]).min(p.res[k]);p.mag[k]+=take;p.res[k]-=take}}
let trig=if wd.auto{c.fire}else{c.tap};let mut shoot=false;
if trig&&p.reload<=0.&&p.cd<=0.&&!sprint{if p.mag[k]>0{p.cd=p.cd.max(-dt);shoot=true}else if p.res[k]>0{p.reload=wd.reload;p.ads=0.;s.play(CLICK,1.)}else{s.play(CLICK,1.);p.cd=0.3}}
if shoot{self.fire(w,s)}
let p=&mut self.a[0];if c.reload&&p.mag[k]<wd.mag&&p.res[k]>0&&p.reload<=0.{p.reload=wd.reload;p.ads=0.;s.play(CLICK,1.)}}
fn los(w:&World,a:Vec3,b:Vec3)->bool{let d=b-a;let l=d.length();l<0.01||w.raycast(a,d/l,l).map_or(true,|t|t>l-0.3)}
fn bot(&mut self,w:&World,i:usize,dt:f32,s:&Sfx){let[aim,react,rpm,dmg,spread]=DIFF[self.diff].2;
let mut b=std::mem::take(&mut self.a[i]);for t in[&mut b.tt,&mut b.st,&mut b.replan,&mut b.bt,&mut b.rt,&mut b.cd,&mut b.wander]{*t-=dt}
if b.target.map_or(false,|t|!self.a[t].alive){b.target=None}
if b.tt<=0.{b.tt=0.3;let mut best=None;let mut bd=70.;for(j,a)in self.a.iter().enumerate(){if j==i||!a.alive||a.team==b.team{continue}let d=b.eye().distance(a.eye());if d<bd&&Self::los(w,b.eye(),a.eye()){bd=d;best=Some(j)}}if best.is_some()&&best!=b.target{b.rt=react*frange(0.7,1.3)}b.target=best}
let(mut want,mut spd,mut yaw,mut pitch,mut dist)=(Vec3::ZERO,3.8,b.yaw,0.,1e9);
if let Some(t)=b.target{let d=self.a[t].eye()-b.eye();let hd=flat(d).length();dist=d.length();if b.bt<=0.{b.bt=0.6;b.by=gauss()*aim;b.bp=gauss()*aim*0.6}yaw=d.x.atan2(-d.z)+b.by;pitch=d.y.atan2(hd)+b.bp;
if b.st<=0.{b.st=frange(0.9,1.9);b.sdir=if rnd(0,2)==0{-1.}else{1.}}if hd>0.01{let dir=flat(d)/hd;want=vec3(-dir.z,0.,dir.x)*(0.9*b.sdir)+dir*if hd>16.{1.}else if hd<8.{-0.7}else{0.25}}spd=4.3}
else{want=Self::follow(w,&mut b);if want.length()>0.01{yaw=want.x.atan2(-want.z)}}
let turn=if b.target.is_some(){9.}else{5.}*dt;let diff=|a:f32,c:f32|(c-a+PI).rem_euclid(2.*PI)-PI;b.yaw+=diff(b.yaw,yaw).clamp(-turn,turn);b.pitch+=(pitch-b.pitch).clamp(-turn*0.8,turn*0.8);
let k=(10.*dt).min(1.);b.vel.x+=(want.x*spd-b.vel.x)*k;b.vel.z+=(want.z*spd-b.vel.z)*k;
if(b.jreq||b.stuck>1.2)&&b.grounded{b.vel.y=7.6;if b.stuck>1.2{b.stuck=0.;b.replan=0.;b.path.clear()}}b.jreq=false;
w.walk(&mut b.pos,&mut b.vel,dt,0.35,1.8,&mut b.grounded);let moved=flat(b.pos-b.last).length();b.last=b.pos;b.bob+=moved*2.5;
if want.length()>0.1&&moved<dt*0.5{b.stuck+=dt}else{b.stuck=(b.stuck-dt).max(0.)}
let fire=b.target.is_some()&&b.rt<=0.&&b.cd<=0.&&diff(b.yaw,yaw).abs()<0.14&&(pitch-b.pitch).abs()<0.14&&dist<65.;
if fire{b.cd=60./rpm}let(y,p,pos)=(b.yaw,b.pitch,b.pos);self.a[i]=b;
if fire{self.a[i].flash=0.05;s.play(0,0.4*(1.-pos.distance(self.a[0].pos)/60.).max(0.));self.shoot(w,i,Self::aim_dir(y,p,spread),W[0].range,dmg,true,s)}}
fn follow(w:&World,b:&mut Actor)->Vec3{
if b.replan<=0.||b.pi>=b.path.len(){b.replan=2.5;b.path.clear();b.pi=0;if let Some(h)=w.node_near(b.pos){if let Some(g)=(0..24).filter_map(|_|World::pick(&w.main)).find(|&u|w.pos(u).distance(b.pos)>14.){b.path=w.path(h,g)}}}
while b.pi<b.path.len()&&flat(w.pos(b.path[b.pi])-b.pos).length()<0.7{b.pi+=1}
if b.pi>=b.path.len(){if b.wander<=0.{b.wander=frange(1.5,3.);let a=frange(0.,2.*PI);b.wdir=vec3(a.cos(),0.,a.sin())}return b.wdir*0.5}
let n=w.pos(b.path[b.pi]);let d=flat(n-b.pos);if n.y>b.pos.y+0.45&&d.length()<1.6{b.jreq=true}d.normalize_or_zero()}
pub fn standings(&self)->Vec<usize>{let mut o:Vec<usize>=(0..self.a.len()).collect();o.sort_by_key(|&i|(-self.a[i].kills,self.a[i].deaths));o}
pub fn update(&mut self,w:&World,dt:f32,c:&Cmd,s:&Sfx){
for t in &mut self.trc{t.2-=dt}self.trc.retain(|t|t.2>0.);
for q in &mut self.parts{q.2-=dt;q.1.y-=9.*dt;let n=q.0+q.1*dt;if w.raycast(q.0,(n-q.0).normalize_or_zero(),q.0.distance(n)).is_some(){q.1=Vec3::ZERO}else{q.0=n}}self.parts.retain(|q|q.2>0.);
for f in &mut self.feed{f.1-=dt}self.feed.retain(|f|f.1>0.);if self.over{return}
for i in 0..self.a.len(){let a=&mut self.a[i];for t in[&mut a.kick]{*t=(*t-dt*9.).max(0.)}a.flash-=dt;a.hurt-=dt;a.hit-=dt;a.head-=dt;if !a.alive{a.dead_t+=dt;a.respawn-=dt;if a.respawn<=0.{self.spawn(w,i)}}}
if self.a[0].alive{let p=self.a[0].pos;if p.y< -2.||w.blocked(p,0.3,1.7){self.spawn_keep(w)}self.player(w,dt,c,s)}
for i in 1..self.a.len(){if self.a[i].alive{self.bot(w,i,dt,s)}}
if self.solo(){self.left-=dt;if self.left<=0.{self.left=0.;self.over=true;self.winner=self.standings()[0]}}}
fn spawn_keep(&mut self,w:&World){if let Some(u)=w.node_near(self.a[0].pos).or_else(||World::pick(&w.spawns)){self.a[0].pos=w.pos(u);self.a[0].vel=Vec3::ZERO}}}

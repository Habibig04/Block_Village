use crate::gfx::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range as rnd;
use std::{cmp::Reverse,collections::BinaryHeap};
pub const MAPS:[(&str,&str,&str);4]=[("village1","OAKVALE VILLAGE","Oak houses, cobble walls and stone paths"),("desert","SANDSTONE DESERT","Cacti and terracotta mesas"),("snow","FROSTVALE","Spruce forests and frozen outposts"),("beach","CORAL BEACH","Open sand, palms and shallow pools")];
const K:usize=3;const SOLID:u8=1;const CLIMB:u8=2;const WET:u8=4;
struct Chunk{m:Gm,alpha:bool,c:Vec3,r:f32}
#[derive(Default)]pub struct World{pub id:usize,cell:f32,org:Vec3,n:[i32;3],v:Vec<u8>,chunks:Vec<Chunk>,texs:Tex,pub mid:Vec3,pub radius:f32,gw:i32,gh:i32,cnt:Vec<u8>,lvl:Vec<f32>,pub main:Vec<usize>,pub spawns:Vec<usize>}
#[derive(Default)]struct Tex(Vec<macroquad::miniquad::TextureId>);
impl Drop for Tex{fn drop(&mut self){for t in &self.0{ctx().delete_texture(*t)}}}
struct Rd<'a>(&'a[u8]);
impl<'a> Rd<'a>{fn take(&mut self,n:usize)->Option<&'a[u8]>{if n>self.0.len(){return None}let(a,b)=self.0.split_at(n);self.0=b;Some(a)}fn u(&mut self)->Option<u32>{Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))}fn f(&mut self)->Option<f32>{Some(f32::from_bits(self.u()?))}fn v(&mut self)->Option<Vec3>{Some(vec3(self.f()?,self.f()?,self.f()?))}}
impl World{
pub fn load(id:usize,root:&str,g:&Gfx)->World{let mut w=Self::from_file(id,root).unwrap_or_else(||Self::generate(id,g));w.id=id;w.radius=(w.n[0].max(w.n[2]) as f32*w.cell)*0.5;w.mid=w.org+vec3(w.n[0] as f32,w.n[1] as f32,w.n[2] as f32)*w.cell*0.5;w.nav();w}
fn from_file(id:usize,root:&str)->Option<World>{
let dir=format!("{root}/maps/{}",MAPS[id].0);let data=std::fs::read(format!("{dir}/map.vmap")).ok()?;let mut r=Rd(&data);
if r.take(4)?!=b"VMAP"||r.u()?!=3{return None}
let mut w=World{cell:r.f()?,org:r.v()?,..Default::default()};w.n=[r.u()? as i32,r.u()? as i32,r.u()? as i32];if w.n.iter().any(|&x|x<1||x>4096)||!(w.cell>0.){return None}
let mut al=vec![];for _ in 0..r.u()?{let l=r.u()?;let name=String::from_utf8_lossy(r.take(l as usize)?).into_owned();al.push(r.take(1)?[0]!=0);w.texs.0.push(png(&format!("{dir}/{name}")).unwrap_or_else(||texture(1,1,&[160,160,160,255],false)));}
for _ in 0..r.u()?{let t=r.u()? as usize;let(a,b)=(r.v()?,r.v()?);let(nv,ni)=(r.u()? as usize,r.u()? as usize);if t>=al.len()||ni%3!=0{return None}
let v:Vec<Vt>=r.take(nv.checked_mul(24)?)?.chunks_exact(24).map(|p|{let f=|o:usize|f32::from_le_bytes(p[o..o+4].try_into().unwrap());Vt{p:[f(0),f(4),f(8)],u:[f(12),f(16)],c:p[20..24].try_into().unwrap()}}).collect();
let i:Vec<u32>=r.take(ni.checked_mul(4)?)?.chunks_exact(4).map(|c|u32::from_le_bytes(c.try_into().unwrap())).collect();if i.iter().any(|&x|x as usize>=nv){return None}
w.chunks.push(Chunk{m:Gm::new(&v,&i,w.texs.0[t]),alpha:al[t],c:(a+b)*0.5,r:(b-a).length()*0.5});}
let len=(w.n[0] as usize)*(w.n[1] as usize)*(w.n[2] as usize);w.v=vec![0;len];
for flag in [SOLID,CLIMB,WET]{let l=r.u()? as usize;let b=r.take(l)?;if flag==SOLID&&l*8<len{return None}for i in 0..len.min(l*8){if b[i>>3]>>(i&7)&1!=0{w.v[i]|=flag}}}
Some(w)}
fn generate(id:usize,g:&Gfx)->World{
const S:i32=96;const H:i32=16;
let mut w=World{cell:1.,n:[S,H,S],v:vec![0;(S*H*S) as usize],..Default::default()};let mut col=vec![0u32;w.v.len()];
macroquad::rand::srand(1234+id as u64*77);
let(ground,wall,roof,wood,leaf,path)=[(0x5a9e3c,0x8a8a86,0xb08a4e,0x6b4a2b,0x2f7a2a,0xa79c86),(0xd9c27e,0xc99b5f,0xb5623c,0x7d5a36,0x4f8f3a,0xbfa46a),(0xe8eef4,0x7d7f86,0xdfe8f2,0x54391f,0x2c5c46,0xb9c2cc),(0xe6d59a,0xc9b08a,0xa8743f,0x8a6236,0x3f9a44,0xcdbb86)][id];
let mut set=|x:i32,y:i32,z:i32,c:u32,f:u8|{if x>=0&&y>=0&&z>=0&&x<S&&y<H&&z<S{let i=((y*S+z)*S+x) as usize;w.v[i]=f;col[i]=c;}};
for z in 0..S{for x in 0..S{let p=(x-48).abs()<3||(z-48).abs()<3;set(x,0,z,if p{path}else{ground},SOLID);if x==0||z==0||x==S-1||z==S-1{for y in 1..4{set(x,y,z,wall,SOLID)}}}}
let mut used:Vec<(i32,i32,i32,i32)>=vec![];
let place=|sx:i32,sz:i32,used:&mut Vec<(i32,i32,i32,i32)>|->Option<(i32,i32)>{for _ in 0..200{let(x,z)=(rnd(3,S-3-sx),rnd(3,S-3-sz));let road=(x<52&&x+sx>44)||(z<52&&z+sz>44);if !road&&used.iter().all(|&(a,b,c,d)|x>a+c+1||a>x+sx+1||z>b+d+1||b>z+sz+1){used.push((x,z,sx,sz));return Some((x,z))}}None};
for _ in 0..[16,8,10,7][id]{let(sx,sz)=(rnd(6,10),rnd(6,10));let Some((x,z))=place(sx,sz,&mut used)else{continue};
for dx in 0..sx{for dz in 0..sz{let edge=dx==0||dz==0||dx==sx-1||dz==sz-1;let corner=(dx==0||dx==sx-1)&&(dz==0||dz==sz-1);
if edge{for y in 1..4{let door=y<3&&((dx==sx/2&&(dz==0||dz==sz-1))||(dz==sz/2&&dx==0));let window=y==2&&!corner&&(dx%3==2&&(dz==0||dz==sz-1)||dz%3==2&&dx==sx-1);if !door&&!window{set(x+dx,y,z+dz,if corner{wood}else{wall},SOLID)}}}
set(x+dx,4,z+dz,roof,SOLID);if dx>0&&dz>0&&dx<sx-1&&dz<sz-1&&id!=1{set(x+dx,5,z+dz,roof,SOLID)}}}
for k in 0..3{for y in 1..=k+1{set(x+sx,y,z+k,wood,SOLID)}}set(x+sx,4,z+3,wood,SOLID);for y in 1..4{set(x+sx,y,z+3,wood,SOLID)}}
if id==1{for _ in 0..6{let Some((x,z))=place(9,9,&mut used)else{continue};for l in 0..3{for dx in l*2..9-l{for dz in l..9-l{set(x+dx,1+l,z+dz,if l%2==0{0xb5623c}else{0xd08a4a},SOLID)}}}}}
if id==3{for _ in 0..7{let Some((x,z))=place(8,7,&mut used)else{continue};for dx in 0..8{for dz in 0..7{set(x+dx,0,z+dz,0x3b8fd0,SOLID);set(x+dx,1,z+dz,0,WET)}}}}
for _ in 0..[45,35,60,30][id]{let Some((x,z))=place(3,3,&mut used)else{continue};let(x,z)=(x+1,z+1);
if id==1{for y in 1..rnd(3,6){set(x,y,z,leaf,SOLID)}}else{let h=rnd(4,7);for y in 1..h{set(x,y,z,wood,SOLID)}for dy in -1..2{let r:i32=if dy==1{0}else if id==3&&dy<0{0}else{1};for dx in -r..=r{for dz in -r..=r{if dy>-1||dx!=0||dz!=0{set(x+dx,h+dy,z+dz,leaf,SOLID)}}}}if id==3{for(dx,dz)in[(2,0),(-2,0),(0,2),(0,-2)]{set(x+dx,h-1,z+dz,leaf,SOLID);set(x+dx/2,h,z+dz/2,leaf,SOLID)}}}}
for _ in 0..90{let(x,z,a)=(rnd(3,S-7),rnd(3,S-7),rnd(0,3));if used.iter().any(|&(p,q,c,d)|x<p+c+2&&x+4>p&&z<q+d+2&&z+4>q){continue}
for k in 0..if a==2{1}else{rnd(2,5)}{let(px,pz)=if a==0{(x+k,z)}else{(x,z+k)};set(px,1,pz,if a==2{wood}else{wall},SOLID);}}
macroquad::rand::srand((get_time()*1e6) as u64^std::time::UNIX_EPOCH.elapsed().map_or(1,|d|d.as_nanos() as u64));
for cz in 0..6{for cx in 0..6{let(mut v,mut i)=(vec![],vec![]);let(mut lo,mut hi)=(Vec3::splat(1e9),Vec3::splat(-1e9));
for y in 0..H{for z in cz*16..cz*16+16{for x in cx*16..cx*16+16{let k=((y*S+z)*S+x) as usize;let c=col[k];if c==0&&w.v[k]!=WET{continue}
let wet=w.v[k]==WET;let c=if wet{0x3fa0e0}else{c};let h=0.93+((x*7+y*13+z*31).rem_euclid(11)) as f32*0.012;
for(mut p,d,s)in faces(vec3(x as f32,y as f32,z as f32),if wet{vec3(1.,0.15,1.)}else{Vec3::ONE}){let(a,b,e)=(x+d[0],y+d[1],z+d[2]);if a<0||b<0||e<0||a>=S||e>=S||(wet&&d[1]!=1){continue}if b<H&&w.v[((b*S+e)*S+a) as usize]&SOLID!=0&&!wet{continue}
let m=|q:u32|((c>>q&255) as f32*s*h).min(255.) as u8;quad(&mut v,&mut i,p,[m(16),m(8),m(0),255]);for q in p.iter_mut(){lo=lo.min(*q);hi=hi.max(*q);}}}}}
if !i.is_empty(){w.chunks.push(Chunk{m:Gm::new(&v,&i,g.noise),alpha:false,c:(lo+hi)*0.5,r:(hi-lo).length()*0.5})}}}
w}
pub fn draw(&self,g:&Gfx,eye:Vec3,f:Vec3,dist:f32){for al in[false,true]{for c in self.chunks.iter().filter(|c|c.alpha==al){let d=c.c-eye;let l=d.length();if l-c.r>dist||(l>c.r&&d.dot(f)< -c.r-2.){continue}g.draw(&c.m,Mat4::IDENTITY,WHITE);}}}
fn ix(&self,p:f32,a:usize)->i32{((p-self.org[a])/self.cell).floor() as i32}
fn at(&self,x:i32,y:i32,z:i32)->Option<u8>{let[nx,ny,nz]=self.n;(x>=0&&y>=0&&z>=0&&x<nx&&y<ny&&z<nz).then(||self.v[(y as usize*nz as usize+z as usize)*nx as usize+x as usize])}
pub fn solid(&self,x:i32,y:i32,z:i32)->bool{if y<0{return true}if y>=self.n[1]{return false}self.at(x,y,z).map_or(true,|v|v&SOLID!=0)}
fn columns(&self,x:f32,z:f32,r:f32,mut f:impl FnMut(i32,i32)->bool)->bool{for iz in self.ix(z-r,2)..=self.ix(z+r,2){for ix in self.ix(x-r,0)..=self.ix(x+r,0){let(bx,bz)=(self.org.x+ix as f32*self.cell,self.org.z+iz as f32*self.cell);let(dx,dz)=(x-x.clamp(bx,bx+self.cell),z-z.clamp(bz,bz+self.cell));if dx*dx+dz*dz<r*r&&f(ix,iz){return true}}}false}
pub fn blocked(&self,p:Vec3,r:f32,h:f32)->bool{let(a,b)=(self.ix(p.y+0.05,1),self.ix(p.y+h-0.05,1));self.columns(p.x,p.z,r,|x,z|(a..=b).any(|y|self.solid(x,y,z)))}
pub fn ground(&self,p:Vec3,r:f32,from:f32)->f32{let top=self.ix(from,1).min(self.n[1]-1);let mut g=self.org.y-1000.;self.columns(p.x,p.z,r,|x,z|{if let Some(y)=(0..=top).rev().find(|&y|self.solid(x,y,z)){g=f32::max(g,self.org.y+(y+1) as f32*self.cell)}false});g}
pub fn ladder(&self,p:Vec3)->bool{let(a,b)=(self.ix(p.y+0.2,1),self.ix(p.y+1.6,1));self.columns(p.x,p.z,0.6,|x,z|(a..=b).any(|y|self.at(x,y,z).map_or(false,|v|v&CLIMB!=0)))}
fn wet(&self,x:f32,top:f32,z:f32)->bool{(self.ix(top+0.05,1)..=self.ix(top+1.8,1)).any(|y|self.at(self.ix(x,0),y,self.ix(z,2)).map_or(false,|v|v&WET!=0))}
pub fn raycast(&self,o:Vec3,d:Vec3,max:f32)->Option<f32>{
let mut i=[self.ix(o.x,0),self.ix(o.y,1),self.ix(o.z,2)];if self.solid(i[0],i[1],i[2]){return Some(0.)}
let(mut tm,mut td,mut s)=([1e30f32;3],[1e30f32;3],[1;3]);for a in 0..3{if d[a]<0.{s[a]=-1}if d[a].abs()>1e-7{tm[a]=(self.org[a]+(i[a]+(s[a]>0) as i32) as f32*self.cell-o[a])/d[a];td[a]=self.cell/d[a].abs();}}
for _ in 0..4096{let a=if tm[0]<tm[1]&&tm[0]<tm[2]{0}else if tm[1]<tm[2]{1}else{2};let t=tm[a];tm[a]+=td[a];i[a]+=s[a];if t>max{break}if self.solid(i[0],i[1],i[2]){return Some(t)}}None}
fn axis(&self,p:&mut Vec3,d:f32,a:usize,r:f32,h:f32){if d.abs()<1e-7{return}let mut q=*p;q[a]+=d;
for k in[0,2]{q[k]=q[k].max(self.org[k]+0.6).min(self.org[k]+self.n[k] as f32*self.cell-0.6);}
if !self.blocked(q,r,h){*p=q;return}let g=self.ground(q,r,p.y+0.55);if g>p.y+0.02&&g<=p.y+0.55&&!self.blocked(vec3(q.x,g+0.02,q.z),r,h){*p=vec3(q.x,g,q.z)}}
pub fn walk(&self,p:&mut Vec3,v:&mut Vec3,dt:f32,r:f32,h:f32,grounded:&mut bool){self.axis(p,v.x*dt,0,r,h);self.axis(p,v.z*dt,2,r,h);v.y-=24.*dt;let ny=p.y+v.y*dt;
if v.y>0.{if self.blocked(vec3(p.x,ny,p.z),r,h){v.y=0.}else{p.y=ny}*grounded=false}else{let g=self.ground(*p,r,p.y+0.3);if ny<=g{p.y=g;v.y=0.;*grounded=true}else{p.y=ny;*grounded=false}}}
fn near(&self,u:usize)->Vec<usize>{let c=(u/K) as i32;let(x,z)=(c%self.gw,c/self.gw);let mut o=vec![];for(dx,dz)in[(1,0),(-1,0),(0,1),(0,-1)]{let(a,b)=(x+dx,z+dz);if a<0||b<0||a>=self.gw||b>=self.gh{continue}let nc=(b*self.gw+a) as usize;for k in 0..self.cnt[nc] as usize{let v=nc*K+k;if(self.lvl[v]-self.lvl[u]).abs()<=1.1{o.push(v)}}}o}
pub fn pos(&self,u:usize)->Vec3{let c=(u/K) as i32;vec3(self.org.x+(c%self.gw) as f32+0.5,self.lvl[u],self.org.z+(c/self.gw) as f32+0.5)}
fn nav(&mut self){self.gw=(self.n[0] as f32*self.cell).ceil() as i32;self.gh=(self.n[2] as f32*self.cell).ceil() as i32;let cells=(self.gw*self.gh) as usize;self.cnt=vec![0;cells];self.lvl=vec![0.;cells*K];
for c in 0..cells{let(cx,cz)=(self.org.x+(c as i32%self.gw) as f32+0.5,self.org.z+(c as i32/self.gw) as f32+0.5);let(x,z)=(self.ix(cx,0),self.ix(cz,2));let mut n=0;
if x<0||z<0||x>=self.n[0]||z>=self.n[2]{continue}
for y in 0..self.n[1]-1{if n>=K{break}if !self.solid(x,y,z)||self.solid(x,y+1,z){continue}let top=self.org.y+(y+1) as f32*self.cell;if !self.blocked(vec3(cx,top+0.02,cz),0.3,1.75)&&!self.wet(cx,top,cz){self.lvl[c*K+n]=top;n+=1}}self.cnt[c]=n as u8;}
let mut seen=vec![false;cells*K];let mut best:Vec<usize>=vec![];for s in 0..cells*K{if s%K>=self.cnt[s/K] as usize||seen[s]{continue}seen[s]=true;let(mut st,mut got)=(vec![s],vec![]);while let Some(u)=st.pop(){got.push(u);for v in self.near(u){if !seen[v]{seen[v]=true;st.push(v)}}}if got.len()>best.len(){best=got}}
best.sort_unstable();self.main=best;let mut h=[0;64];let b=|w:&World,u:usize|((w.lvl[u]-w.org.y)*2.).floor() as usize;for &u in &self.main{let k=b(self,u);if k<64{h[k]+=1}}
let top=(2..64).filter(|&k|h[k]>=200).max_by_key(|&k|h[k]);self.spawns=self.main.iter().copied().filter(|&u|top.map_or(true,|k|b(self,u)==k)).collect();}
pub fn pick(v:&[usize])->Option<usize>{(!v.is_empty()).then(||v[rnd(0,v.len())])}
pub fn inner(&self,p:Vec3)->bool{(p.x-self.mid.x).abs()<=self.radius*0.8&&(p.z-self.mid.z).abs()<=self.radius*0.8}
pub fn node_near(&self,p:Vec3)->Option<usize>{let(x,z)=((p.x-self.org.x).floor() as i32,(p.z-self.org.z).floor() as i32);
for r in 0..=3{let mut best=None;let mut bd=1e9;for dz in -r..=r{for dx in -r..=r{let(a,b)=(x+dx,z+dz);if(r>0&&dx.abs()!=r&&dz.abs()!=r)||a<0||b<0||a>=self.gw||b>=self.gh{continue}let c=(b*self.gw+a) as usize;for k in 0..self.cnt[c] as usize{let u=c*K+k;let d=(self.lvl[u]-p.y).abs();if d<bd&&self.main.binary_search(&u).is_ok(){bd=d;best=Some(u)}}}}if best.is_some(){return best}}None}
pub fn path(&self,from:usize,to:usize)->Vec<usize>{let n=self.lvl.len();let(mut g,mut par,mut done)=(vec![1e9f32;n],vec![usize::MAX;n],vec![false;n]);let h=|u:usize|{let d=self.pos(u)-self.pos(to);d.x.abs()+d.z.abs()};
let mut q=BinaryHeap::new();g[from]=0.;q.push(Reverse((h(from).to_bits(),from)));let(mut best,mut bh,mut ex)=(from,h(from),0);
while let Some(Reverse((_,u)))=q.pop(){if done[u]{continue}done[u]=true;ex+=1;if u==to{best=u;break}if h(u)<bh{bh=h(u);best=u}if ex>=6000{break}
for v in self.near(u){let ng=g[u]+1.+(self.lvl[v]-self.lvl[u]).abs()*0.5;if !done[v]&&ng<g[v]{g[v]=ng;par[v]=u;q.push(Reverse(((ng+h(v)).to_bits(),v)))}}}
let mut out=vec![best];while par[best]!=usize::MAX{best=par[best];out.push(best)}out.reverse();out}}

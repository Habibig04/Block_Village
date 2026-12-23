use gilrs::{Axis,Button,EventType,GamepadId,Gilrs};
use macroquad::prelude::*;
pub const A:u32=1;pub const B:u32=2;pub const X:u32=4;pub const Y:u32=8;pub const LB:u32=16;pub const RB:u32=32;pub const BACK:u32=64;pub const START:u32=128;pub const L3:u32=256;pub const DU:u32=512;pub const DD:u32=1024;pub const DL:u32=2048;pub const DR:u32=4096;pub const RT:u32=8192;pub const LT:u32=16384;const SU:u32=1<<15;const SD:u32=1<<16;const SL:u32=1<<17;const SR:u32=1<<18;
pub struct Pad{g:Option<Gilrs>,id:Option<GamepadId>,now:u32,prev:u32,pub l:Vec2,pub r:Vec2,pub lost:bool}
fn dead(v:Vec2)->Vec2{let l=v.length();if l<0.18{Vec2::ZERO}else{v/l*((l-0.18)/0.77).min(1.)}}
impl Pad{
pub fn new()->Pad{Pad{g:Gilrs::new().ok(),id:None,now:0,prev:0,l:Vec2::ZERO,r:Vec2::ZERO,lost:false}}
pub fn poll(&mut self){self.prev=self.now;self.now=0;self.l=Vec2::ZERO;self.r=Vec2::ZERO;self.lost=false;let Some(g)=&mut self.g else{return};
while let Some(e)=g.next_event(){match e.event{EventType::Disconnected=>if self.id==Some(e.id){self.id=None;self.lost=true},EventType::ButtonPressed(..)|EventType::Connected=>self.id=Some(e.id),_=>{}}}
if self.id.is_none(){self.id=g.gamepads().next().map(|(i,_)|i)}
let Some(p)=self.id.and_then(|i|g.connected_gamepad(i))else{return};
for(k,b)in[Button::South,Button::East,Button::West,Button::North,Button::LeftTrigger,Button::RightTrigger,Button::Select,Button::Start,Button::LeftThumb,Button::DPadUp,Button::DPadDown,Button::DPadLeft,Button::DPadRight].iter().enumerate(){if p.is_pressed(*b){self.now|=1<<k}}
for(m,b)in[(RT,Button::RightTrigger2),(LT,Button::LeftTrigger2)]{if p.button_data(b).map_or(false,|d|d.value()>0.3){self.now|=m}}
self.l=dead(vec2(p.value(Axis::LeftStickX),p.value(Axis::LeftStickY)));self.r=dead(vec2(p.value(Axis::RightStickX),p.value(Axis::RightStickY)));
for(c,m)in[(self.l.y>0.6,SU),(self.l.y< -0.6,SD),(self.l.x< -0.6,SL),(self.l.x>0.6,SR)]{if c{self.now|=m}}}
pub fn held(&self,m:u32)->bool{self.now&m!=0}
pub fn hit(&self,m:u32)->bool{self.now&!self.prev&m!=0}
pub fn connected(&self)->bool{self.id.is_some()}
pub fn up(&self)->bool{self.hit(DU|SU)||is_key_pressed(KeyCode::Up)||is_key_pressed(KeyCode::W)}
pub fn down(&self)->bool{self.hit(DD|SD)||is_key_pressed(KeyCode::Down)||is_key_pressed(KeyCode::S)}
pub fn left(&self)->bool{self.hit(DL|SL)||is_key_pressed(KeyCode::Left)||is_key_pressed(KeyCode::A)}
pub fn right(&self)->bool{self.hit(DR|SR)||is_key_pressed(KeyCode::Right)||is_key_pressed(KeyCode::D)}
pub fn ok(&self)->bool{self.hit(A)||is_key_pressed(KeyCode::Enter)}
pub fn back(&self)->bool{self.hit(B)||is_key_pressed(KeyCode::Escape)}}

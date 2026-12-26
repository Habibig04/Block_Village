use macroquad::miniquad as mq;
use macroquad::prelude::*;
#[repr(C)]#[derive(Clone,Copy)]pub struct Vt{pub p:[f32;3],pub u:[f32;2],pub c:[u8;4]}
#[repr(C)]struct Un{m:Mat4,t:[f32;4],f:[f32;4]}
const CAP:usize=4000;
pub struct Gm{vb:mq::BufferId,ib:mq::BufferId,pub tex:mq::TextureId,n:i32}
pub fn ctx()->&'static mut dyn mq::RenderingBackend{unsafe{get_internal_gl().quad_context}}
impl Gm{
pub fn new(v:&[Vt],i:&[u32],tex:mq::TextureId)->Gm{let c=ctx();Gm{vb:c.new_buffer(mq::BufferType::VertexBuffer,mq::BufferUsage::Immutable,mq::BufferSource::slice(v)),ib:c.new_buffer(mq::BufferType::IndexBuffer,mq::BufferUsage::Immutable,mq::BufferSource::slice(i)),tex,n:i.len() as i32}}}
impl Drop for Gm{fn drop(&mut self){let c=ctx();c.delete_buffer(self.vb);c.delete_buffer(self.ib);}}
pub fn texture(w:u32,h:u32,d:&[u8],repeat:bool)->mq::TextureId{let c=ctx();let t=c.new_texture_from_rgba8(w as u16,h as u16,d);c.texture_set_filter(t,mq::FilterMode::Nearest,mq::MipmapFilterMode::None);if repeat&&w.is_power_of_two()&&h.is_power_of_two(){c.texture_set_wrap(t,mq::TextureWrap::Repeat,mq::TextureWrap::Repeat)}t}
pub fn png(path:&str)->Option<mq::TextureId>{let i=Image::from_file_with_format(&std::fs::read(path).ok()?,None).ok()?;Some(texture(i.width as u32,i.height as u32,&i.bytes,true))}
pub fn quad(v:&mut Vec<Vt>,i:&mut Vec<u32>,p:[Vec3;4],c:[u8;4]){let b=v.len() as u32;for(k,q)in p.iter().enumerate(){v.push(Vt{p:q.to_array(),u:[[0.,0.],[1.,0.],[1.,1.],[0.,1.]][k],c})}i.extend([0,1,2,0,2,3].map(|x|b+x));}
pub fn faces(o:Vec3,s:Vec3)->[([Vec3;4],[i32;3],f32);6]{let p=|x:f32,y:f32,z:f32|o+s*vec3(x,y,z);[([p(0.,1.,0.),p(1.,1.,0.),p(1.,1.,1.),p(0.,1.,1.)],[0,1,0],1.),([p(0.,0.,0.),p(1.,0.,0.),p(1.,0.,1.),p(0.,0.,1.)],[0,-1,0],0.5),([p(1.,1.,0.),p(1.,1.,1.),p(1.,0.,1.),p(1.,0.,0.)],[1,0,0],0.8),([p(0.,1.,1.),p(0.,1.,0.),p(0.,0.,0.),p(0.,0.,1.)],[-1,0,0],0.8),([p(1.,1.,1.),p(0.,1.,1.),p(0.,0.,1.),p(1.,0.,1.)],[0,0,1],0.68),([p(0.,1.,0.),p(1.,1.,0.),p(1.,0.,0.),p(0.,0.,0.)],[0,0,-1],0.68)]}
pub struct Gfx{pipe:mq::Pipeline,pub noise:mq::TextureId,cube:Gm,rt:Option<RenderTarget>,pub vp:Mat4,pub fog:[f32;4],batch:std::cell::RefCell<Vec<Vt>>,dy:mq::BufferId,di:mq::BufferId,unit:Vec<Vec<(Vec3,Vec3)>>}
impl Gfx{
pub fn new()->Gfx{let c=ctx();
let sh=c.new_shader(mq::ShaderSource::Glsl{vertex:"#version 100\nattribute vec3 p;attribute vec2 u;attribute vec4 c;uniform mat4 m;uniform vec4 t;uniform mediump vec4 f;varying lowp vec2 v;varying lowp vec4 k;varying mediump float g;void main(){gl_Position=m*vec4(p,1.0);v=u;k=c/255.0*t;g=clamp((gl_Position.w-f.w*0.45)/(f.w*0.55),0.0,1.0);}",fragment:"#version 100\nprecision mediump float;varying lowp vec2 v;varying lowp vec4 k;varying mediump float g;uniform mediump vec4 f;uniform sampler2D s;void main(){vec4 o=texture2D(s,v)*k;if(o.a<0.1)discard;gl_FragColor=vec4(mix(o.rgb,f.rgb,g),o.a);}"},mq::ShaderMeta{images:vec!["s".into()],uniforms:mq::UniformBlockLayout{uniforms:vec![mq::UniformDesc::new("m",mq::UniformType::Mat4),mq::UniformDesc::new("t",mq::UniformType::Float4),mq::UniformDesc::new("f",mq::UniformType::Float4)]}}).expect("shader");
let pipe=c.new_pipeline(&[mq::BufferLayout::default()],&[mq::VertexAttribute::new("p",mq::VertexFormat::Float3),mq::VertexAttribute::new("u",mq::VertexFormat::Float2),mq::VertexAttribute::new("c",mq::VertexFormat::Byte4)],sh,mq::PipelineParams{depth_test:mq::Comparison::LessOrEqual,depth_write:true,..Default::default()});
let white=texture(1,1,&[255;4],false);let noise=white;
let(mut v,mut i)=(vec![],vec![]);for(p,_,s)in faces(Vec3::splat(-0.5),Vec3::ONE){let g=(255.*s) as u8;quad(&mut v,&mut i,p,[g,g,g,255])}
let ix:Vec<u32>=(0..CAP as u32*6).flat_map(|k|[0,1,2,0,2,3].map(|x|k*4+x)).collect();let di=c.new_buffer(mq::BufferType::IndexBuffer,mq::BufferUsage::Immutable,mq::BufferSource::slice(&ix));let dy=c.new_buffer(mq::BufferType::VertexBuffer,mq::BufferUsage::Stream,mq::BufferSource::empty::<Vt>(CAP*24));
Gfx{pipe,noise,cube:Gm::new(&v,&i,white),rt:None,vp:Mat4::IDENTITY,fog:[0.,0.,0.,1e9],batch:Default::default(),dy,di,unit:units()}}
pub fn begin(&mut self,scale:u32){let(w,h)=((screen_width() as u32*scale/100).max(320),(screen_height() as u32*scale/100).max(240));
if self.rt.as_ref().map_or(true,|r|r.texture.width() as u32!=w||r.texture.height() as u32!=h){let r=render_target_ex(w,h,RenderTargetParams{sample_count:1,depth:true});r.texture.set_filter(FilterMode::Linear);self.rt=Some(r);}
unsafe{get_internal_gl().flush()}let c=ctx();c.begin_pass(Some(self.rt.as_ref().unwrap().render_pass.raw_miniquad_id()),mq::PassAction::clear_color(0.,0.,0.,0.));c.apply_pipeline(&self.pipe);}
pub fn camera(&mut self,eye:Vec3,dir:Vec3,fov:f32){self.vp=Mat4::perspective_rh_gl(fov.to_radians(),screen_width()/screen_height().max(1.),0.05,1200.)*Mat4::look_at_rh(eye,eye+dir,Vec3::Y);}
pub fn flush(&self){let mut b=self.batch.borrow_mut();if b.is_empty(){return}let c=ctx();c.buffer_update(self.dy,mq::BufferSource::slice(&b));c.apply_bindings_from_slice(&[self.dy],self.di,&[self.cube.tex]);c.apply_uniforms(mq::UniformsSource::table(&Un{m:self.vp,t:[1.;4],f:self.fog}));c.draw(0,(b.len()/4*6) as i32,1);b.clear();}
pub fn clear_depth(&self){self.flush();let c=ctx();c.clear(None,Some(1.),None);}
pub fn draw(&self,g:&Gm,model:Mat4,t:Color){let c=ctx();c.apply_bindings_from_slice(&[g.vb],g.ib,&[g.tex]);c.apply_uniforms(mq::UniformsSource::table(&Un{m:self.vp*model,t:[t.r,t.g,t.b,t.a],f:self.fog}));c.draw(0,g.n,1);}
pub fn add(&self,out:&mut Vec<Vt>,shape:usize,m:Mat4,c:Color){let nm=m.inverse().transpose();for &(p,n)in &self.unit[shape]{let n=nm.transform_vector3(n).normalize_or_zero();let d=n.dot(vec3(0.45,0.78,0.43)).max(0.);let k=if c.a<1.{vec3(1.,1.,1.)}else{vec3(0.44+0.66*d,0.45+0.61*d,0.52+0.48*d)+Vec3::splat(0.07*n.y)};
out.push(Vt{p:m.transform_point3(p).to_array(),u:[0.5,0.5],c:[(c.r*k.x*255.).min(255.) as u8,(c.g*k.y*255.).min(255.) as u8,(c.b*k.z*255.).min(255.) as u8,255]})}}
pub fn put(&self,shape:usize,m:Mat4,c:Color){if self.batch.borrow().len()+self.unit[shape].len()>CAP*24{self.flush()}self.add(&mut self.batch.borrow_mut(),shape,m,c)}
pub fn cube(&self,m:Mat4,at:Vec3,size:Vec3,c:Color){self.put(BOX,m*Mat4::from_translation(at)*Mat4::from_scale(size),c)}
pub fn bake(&self,v:&[Vt])->Gm{let i:Vec<u32>=(0..v.len() as u32/4).flat_map(|k|[0,1,2,0,2,3].map(|x|k*4+x)).collect();Gm::new(v,&i,self.noise)}
pub fn ball(&self,p:Vec3,size:Vec3,c:Color){self.put(BALL,Mat4::from_translation(p)*Mat4::from_scale(size),c)}
pub fn limb(&self,m:Mat4,a:Vec3,b:Vec3,r:f32,end:f32,c:Color){let d=b-a;let l=d.length().max(0.001);let q=Quat::from_rotation_arc(Vec3::Y,d/l);self.put(if end<0.85{TAPER}else{TUBE},m*Mat4::from_scale_rotation_translation(vec3(r*2.,l,r*2.),q,a+d*0.5),c);self.put(BALL,m*Mat4::from_scale_rotation_translation(Vec3::splat(r*2.*end),q,b),c);}
pub fn human(&self,m:Mat4,l:&Look,walk:f32,go:f32,aim:f32,crouch:f32,gun:bool,flash:bool){
let col=|x:u32|Color::from_rgba((x>>16) as u8,(x>>8) as u8,x as u8,255);let(cloth,vest,skin,hair)=(col(l.cloth),col(l.vest),col(l.skin),col(l.hair));let boot=col(0x2b231d);let metal=col(0x26282b);
let legs=crouch<1.5;let crouch=if legs{crouch}else{0.};let hip=0.95-crouch*0.42;for x in[-1f32,1.]{if !legs{break}let a=(walk+if x>0.{3.14}else{0.}).sin()*go;let h=vec3(x*0.11,hip,0.);let knee=vec3(x*0.13,hip*0.52,-a*0.22-crouch*0.34);let foot=vec3(x*0.14,0.09+a.max(0.)*0.12,-a*0.38+crouch*0.08);
self.limb(m,h,knee,0.095,0.82,cloth);self.limb(m,knee,foot,0.078,0.8,cloth);self.put(BALL,m*Mat4::from_translation(foot+vec3(0.,-0.02,-0.06))*Mat4::from_scale(vec3(0.16,0.13,0.3)),boot);}
let lean=Mat4::from_translation(vec3(0.,hip,0.))*Mat4::from_rotation_x(-crouch*0.35);let t=m*lean;
self.put(BALL,t*Mat4::from_scale(vec3(0.36,0.24,0.26)),cloth);self.limb(t,vec3(0.,0.02,0.),vec3(0.,0.46,0.),0.17,1.1,cloth);self.put(BALL,t*Mat4::from_translation(vec3(0.,0.33,-0.02))*Mat4::from_scale(vec3(0.43,0.46,0.32)),vest);
self.put(TUBE,t*Mat4::from_translation(vec3(0.,0.06,0.))*Mat4::from_scale(vec3(0.37,0.07,0.29)),boot);for x in[-0.1,0.,0.1]{self.put(BALL,t*Mat4::from_translation(vec3(x,0.2,-0.17))*Mat4::from_scale(vec3(0.09,0.14,0.07)),vest)}
self.limb(t,vec3(0.,0.5,0.),vec3(0.,0.62,0.),0.055,1.,skin);let hd=t*Mat4::from_translation(vec3(0.,0.73,0.))*Mat4::from_rotation_x(aim*0.4);
self.put(BALL,hd*Mat4::from_scale(vec3(0.23,0.28,0.25)),skin);for x in[-0.047,0.047]{self.put(BALL,hd*Mat4::from_translation(vec3(x,0.02,-0.115))*Mat4::from_scale(vec3(0.035,0.022,0.02)),col(0x1b1714))}self.put(BALL,hd*Mat4::from_translation(vec3(0.,-0.025,-0.125))*Mat4::from_scale(vec3(0.04,0.06,0.04)),skin);
if l.helmet{self.put(BALL,hd*Mat4::from_translation(vec3(0.,0.085,0.015))*Mat4::from_scale(vec3(0.3,0.2,0.31)),hair);self.put(TUBE,hd*Mat4::from_translation(vec3(0.,0.07,0.01))*Mat4::from_scale(vec3(0.31,0.035,0.33)),hair);}else{self.put(BALL,hd*Mat4::from_translation(vec3(0.,0.07,0.025))*Mat4::from_scale(vec3(0.26,0.19,0.27)),hair);}
if gun{let g=t*Mat4::from_translation(vec3(0.,0.38,0.))*Mat4::from_rotation_x(aim);for(sh,el,ha)in[(vec3(0.23,0.06,0.),vec3(0.29,-0.14,-0.06),vec3(0.09,-0.06,-0.24)),(vec3(-0.23,0.06,0.),vec3(-0.2,-0.14,-0.28),vec3(0.05,-0.03,-0.52))]{self.limb(g,sh,el,0.068,0.85,cloth);self.limb(g,el,ha,0.052,0.8,cloth);self.put(BALL,g*Mat4::from_translation(ha)*Mat4::from_scale(Vec3::splat(0.085)),skin);}
self.cube(g,vec3(0.07,0.,-0.36),vec3(0.06,0.11,0.42),metal);self.limb(g,vec3(0.07,0.02,-0.55),vec3(0.07,0.02,-0.9),0.018,1.,metal);self.cube(g,vec3(0.07,-0.12,-0.34),vec3(0.045,0.17,0.08),metal);self.cube(g,vec3(0.07,-0.02,-0.09),vec3(0.05,0.1,0.18),vest);
if flash{self.ball(g.transform_point3(vec3(0.07,0.02,-0.98)),Vec3::splat(0.2),Color::new(1.,0.82,0.35,0.99))}}
else{for x in[-1f32,1.]{let a=(walk+if x>0.{0.}else{3.14}).sin()*go*0.28;let sh=vec3(x*0.23,0.44,0.);let el=vec3(x*0.29,0.16,a*0.5);let ha=vec3(x*0.3,-0.1,a);self.limb(t,sh,el,0.068,0.85,cloth);self.limb(t,el,ha,0.05,0.8,cloth);self.put(BALL,t*Mat4::from_translation(ha+vec3(0.,-0.04,0.))*Mat4::from_scale(vec3(0.08,0.11,0.08)),skin);}}}
pub fn end(&self){self.flush();ctx().end_render_pass();draw_texture_ex(&self.rt.as_ref().unwrap().texture,0.,0.,WHITE,DrawTextureParams{dest_size:Some(vec2(screen_width(),screen_height())),flip_y:true,..Default::default()});}
pub fn project(&self,p:Vec3)->Option<Vec2>{let q=self.vp*p.extend(1.);(q.w>0.1).then(||vec2((q.x/q.w+1.)*0.5*screen_width(),(1.-q.y/q.w)*0.5*screen_height()))}}

pub const BOX:usize=0;pub const BALL:usize=1;pub const TUBE:usize=2;pub const CONE:usize=3;pub const TAPER:usize=4;pub const ROOF:usize=5;
pub struct Look{pub cloth:u32,pub vest:u32,pub skin:u32,pub hair:u32,pub helmet:bool}
fn units()->Vec<Vec<(Vec3,Vec3)>>{
let mut bx=vec![];for(p,d,_)in faces(Vec3::splat(-0.5),Vec3::ONE){for q in p{bx.push((q,vec3(d[0] as f32,d[1] as f32,d[2] as f32)))}}
let mut ball=vec![];let at=|i:i32,j:i32|{let(a,b)=(i as f32/10.*6.28319,j as f32/6.*3.14159);vec3(b.sin()*a.cos(),b.cos(),b.sin()*a.sin())};for j in 0..6{for i in 0..10{for(x,y)in[(i,j),(i+1,j),(i+1,j+1),(i,j+1)]{let n=at(x,y);ball.push((n*0.5,n))}}}
let tube=|top:f32|{let mut v=vec![];let at=|i:i32|{let a=i as f32/10.*6.28319;vec3(a.cos()*0.5,0.,a.sin()*0.5)};for i in 0..10{let(a,b)=(at(i),at(i+1));let n=|p:Vec3|vec3(p.x*2.,(1.-top)*0.5,p.z*2.).normalize();let lo=Vec3::Y*-0.5;let hi=Vec3::Y*0.5;v.extend([(a+lo,n(a)),(b+lo,n(b)),(b*top+hi,n(b)),(a*top+hi,n(a))]);v.extend([(hi,Vec3::Y),(a*top+hi,Vec3::Y),(b*top+hi,Vec3::Y),(hi,Vec3::Y)]);v.extend([(lo,-Vec3::Y),(a+lo,-Vec3::Y),(b+lo,-Vec3::Y),(lo,-Vec3::Y)]);}v};
let p=|x:f32,y:f32,z:f32|vec3(x,y,z);let mut roof=vec![];for(q,n)in[([p(-0.5,-0.5,-0.5),p(-0.5,-0.5,0.5),p(0.,0.5,0.5),p(0.,0.5,-0.5)],p(-1.,0.5,0.)),([p(0.5,-0.5,-0.5),p(0.5,-0.5,0.5),p(0.,0.5,0.5),p(0.,0.5,-0.5)],p(1.,0.5,0.)),([p(-0.5,-0.5,0.5),p(0.5,-0.5,0.5),p(0.,0.5,0.5),p(0.,0.5,0.5)],p(0.,0.,1.)),([p(-0.5,-0.5,-0.5),p(0.5,-0.5,-0.5),p(0.,0.5,-0.5),p(0.,0.5,-0.5)],p(0.,0.,-1.))]{for x in q{roof.push((x,n))}}
vec![bx,ball,tube(1.),tube(0.),tube(0.7),roof]}

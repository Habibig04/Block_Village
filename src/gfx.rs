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
pub struct Gfx{pipe:mq::Pipeline,pub noise:mq::TextureId,cube:Gm,rt:Option<RenderTarget>,pub vp:Mat4,pub fog:[f32;4],batch:std::cell::RefCell<Vec<Vt>>,dy:mq::BufferId,di:mq::BufferId}
impl Gfx{
pub fn new()->Gfx{let c=ctx();
let sh=c.new_shader(mq::ShaderSource::Glsl{vertex:"#version 100\nattribute vec3 p;attribute vec2 u;attribute vec4 c;uniform mat4 m;uniform vec4 t;uniform mediump vec4 f;varying lowp vec2 v;varying lowp vec4 k;varying mediump float g;void main(){gl_Position=m*vec4(p,1.0);v=u;k=c/255.0*t;g=clamp((gl_Position.w-f.w*0.45)/(f.w*0.55),0.0,1.0);}",fragment:"#version 100\nprecision mediump float;varying lowp vec2 v;varying lowp vec4 k;varying mediump float g;uniform mediump vec4 f;uniform sampler2D s;void main(){vec4 o=texture2D(s,v)*k;if(o.a<0.1)discard;gl_FragColor=vec4(mix(o.rgb,f.rgb,g),o.a);}"},mq::ShaderMeta{images:vec!["s".into()],uniforms:mq::UniformBlockLayout{uniforms:vec![mq::UniformDesc::new("m",mq::UniformType::Mat4),mq::UniformDesc::new("t",mq::UniformType::Float4),mq::UniformDesc::new("f",mq::UniformType::Float4)]}}).expect("shader");
let pipe=c.new_pipeline(&[mq::BufferLayout::default()],&[mq::VertexAttribute::new("p",mq::VertexFormat::Float3),mq::VertexAttribute::new("u",mq::VertexFormat::Float2),mq::VertexAttribute::new("c",mq::VertexFormat::Byte4)],sh,mq::PipelineParams{depth_test:mq::Comparison::LessOrEqual,depth_write:true,..Default::default()});
let white=texture(1,1,&[255;4],false);let mut px=vec![];for y in 0..16u32{for x in 0..16u32{let h=(x*73+y*151+x*y*37)%29;let g=if x==0||y==0{205}else{226+h as u8};px.extend([g,g,g,255])}}let noise=texture(16,16,&px,false);
let(mut v,mut i)=(vec![],vec![]);for(p,_,s)in faces(Vec3::splat(-0.5),Vec3::ONE){let g=(255.*s) as u8;quad(&mut v,&mut i,p,[g,g,g,255])}
let ix:Vec<u32>=(0..CAP as u32*6).flat_map(|k|[0,1,2,0,2,3].map(|x|k*4+x)).collect();let di=c.new_buffer(mq::BufferType::IndexBuffer,mq::BufferUsage::Immutable,mq::BufferSource::slice(&ix));let dy=c.new_buffer(mq::BufferType::VertexBuffer,mq::BufferUsage::Stream,mq::BufferSource::empty::<Vt>(CAP*24));
Gfx{pipe,noise,cube:Gm::new(&v,&i,white),rt:None,vp:Mat4::IDENTITY,fog:[0.,0.,0.,1e9],batch:Default::default(),dy,di}}
pub fn begin(&mut self,scale:u32){let(w,h)=((screen_width() as u32*scale/100).max(320),(screen_height() as u32*scale/100).max(240));
if self.rt.as_ref().map_or(true,|r|r.texture.width() as u32!=w||r.texture.height() as u32!=h){let r=render_target_ex(w,h,RenderTargetParams{sample_count:1,depth:true});r.texture.set_filter(FilterMode::Linear);self.rt=Some(r);}
unsafe{get_internal_gl().flush()}let c=ctx();c.begin_pass(Some(self.rt.as_ref().unwrap().render_pass.raw_miniquad_id()),mq::PassAction::clear_color(0.,0.,0.,0.));c.apply_pipeline(&self.pipe);}
pub fn camera(&mut self,eye:Vec3,dir:Vec3,fov:f32){self.vp=Mat4::perspective_rh_gl(fov.to_radians(),screen_width()/screen_height().max(1.),0.05,1200.)*Mat4::look_at_rh(eye,eye+dir,Vec3::Y);}
pub fn flush(&self){let mut b=self.batch.borrow_mut();if b.is_empty(){return}let c=ctx();c.buffer_update(self.dy,mq::BufferSource::slice(&b));c.apply_bindings_from_slice(&[self.dy],self.di,&[self.cube.tex]);c.apply_uniforms(mq::UniformsSource::table(&Un{m:self.vp,t:[1.;4],f:self.fog}));c.draw(0,(b.len()/4*6) as i32,1);b.clear();}
pub fn clear_depth(&self){self.flush();let c=ctx();c.clear(None,Some(1.),None);}
pub fn draw(&self,g:&Gm,model:Mat4,t:Color){let c=ctx();c.apply_bindings_from_slice(&[g.vb],g.ib,&[g.tex]);c.apply_uniforms(mq::UniformsSource::table(&Un{m:self.vp*model,t:[t.r,t.g,t.b,t.a],f:self.fog}));c.draw(0,g.n,1);}
pub fn cube(&self,m:Mat4,at:Vec3,size:Vec3,c:Color){if self.batch.borrow().len()>=CAP*24{self.flush()}
let x=m.transform_vector3(Vec3::X*size.x);let y=m.transform_vector3(Vec3::Y*size.y);let z=m.transform_vector3(Vec3::Z*size.z);let o=m.transform_point3(at)-(x+y+z)*0.5;let mut b=self.batch.borrow_mut();
let p=[o,o+x,o+y,o+x+y,o+z,o+x+z,o+y+z,o+x+y+z];
for(q,sh)in[([2,3,7,6],1.),([0,1,5,4],0.5),([3,7,5,1],0.8),([6,2,0,4],0.8),([7,6,4,5],0.68),([2,3,1,0],0.68f32)]{let col=[(c.r*sh*255.) as u8,(c.g*sh*255.) as u8,(c.b*sh*255.) as u8,(c.a*255.) as u8];for k in q{b.push(Vt{p:p[k].to_array(),u:[0.5,0.5],c:col})}}}
pub fn end(&self){self.flush();ctx().end_render_pass();draw_texture_ex(&self.rt.as_ref().unwrap().texture,0.,0.,WHITE,DrawTextureParams{dest_size:Some(vec2(screen_width(),screen_height())),flip_y:true,..Default::default()});}
pub fn project(&self,p:Vec3)->Option<Vec2>{let q=self.vp*p.extend(1.);(q.w>0.1).then(||vec2((q.x/q.w+1.)*0.5*screen_width(),(1.-q.y/q.w)*0.5*screen_height()))}}

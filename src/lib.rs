pub mod scene; use glam::*; use scene::*; use wgpu::*;
pub const HDR:TextureFormat=TextureFormat::Rg11b10Ufloat; const DEP:TextureFormat=TextureFormat::Depth32Float; pub const SH:u32=2048;
#[repr(C)] #[derive(Clone,Copy,bytemuck::Pod,bytemuck::Zeroable)] struct Gl{vp:[f32;16],inv:[f32;16],cam:[f32;4],sun:[f32;4],sunc:[f32;4],zen:[f32;4],hor:[f32;4],casc:[[f32;16];3],split:[f32;4],px:[f32;4]}
#[repr(C)] #[derive(Clone,Copy,bytemuck::Pod,bytemuck::Zeroable)] struct Po{inv:[f32;16],vp:[f32;16],a:[f32;4],sun:[f32;4]}
#[derive(Clone,Copy)] pub struct Cam{pub p:Vec3,pub f:Vec3,pub up:Vec3,pub fov:f32}
#[derive(Clone,Copy,Default,Debug)] pub struct Stat{pub draws:u32,pub tris:u64,pub sdraws:u32,pub stris:u64}
struct Targets{w:u32,h:u32,ow:u32,oh:u32,ms:TextureView,dep:TextureView,hdr:TextureView,mips:Vec<TextureView>,ao:TextureView}
pub struct Renderer{pub d:Device,pub q:Queue,scene:Scene,gb:Buffer,g:BindGroup,cb:[(Buffer,BindGroup);3],pipes:[RenderPipeline;3],sky:RenderPipeline,shp:[RenderPipeline;2],shv:[TextureView;3],post_l:BindGroupLayout,pb:Buffer,down:RenderPipeline,up:RenderPipeline,fin:RenderPipeline,smp:Sampler,t:Option<Targets>,pub hour:f32,pub exposure:f32,g_sh:BindGroup,aop:RenderPipeline,aol:BindGroupLayout,white:TextureView,ad:Option<Adapter>,quadro:u64,desl:bool,velha:[(Mat4,Vec3);3]}
fn planes(m:Mat4)->[Vec4;5]{let r=[m.row(0),m.row(1),m.row(2),m.row(3)];[r[3]+r[0],r[3]-r[0],r[3]+r[1],r[3]-r[1],r[3]-r[2]].map(|p|p/p.truncate().length().max(1e-9))}
fn inside(p:&[Vec4],c:Vec3,r:f32)->bool{p.iter().all(|p|p.truncate().dot(c)+p.w>-r)}
pub fn device(inst:&Instance,surf:Option<&Surface>)->(Adapter,Device,Queue){
 let a=pollster::block_on(inst.request_adapter(&RequestAdapterOptions{power_preference:PowerPreference::HighPerformance,compatible_surface:surf,..Default::default()})).expect("sem placa de video compativel");
 let l=a.limits(); let(d,q)=pollster::block_on(a.request_device(&DeviceDescriptor{required_features:Features::TEXTURE_COMPRESSION_BC|Features::RG11B10UFLOAT_RENDERABLE,required_limits:Limits{max_buffer_size:l.max_buffer_size.min(1<<30),..Limits::default()},memory_hints:MemoryHints::MemoryUsage,..Default::default()})).unwrap();(a,d,q)}
impl Renderer{
 pub fn new(d:Device,q:Queue,scene:Scene,out:TextureFormat)->Self{
  let sm=d.create_shader_module(ShaderModuleDescriptor{label:None,source:ShaderSource::Wgsl(include_str!("shader.wgsl").into())});
  let pm=d.create_shader_module(ShaderModuleDescriptor{label:None,source:ShaderSource::Wgsl(include_str!("post.wgsl").into())});
  let smp=d.create_sampler(&SamplerDescriptor{address_mode_u:AddressMode::Repeat,address_mode_v:AddressMode::Repeat,mag_filter:FilterMode::Linear,min_filter:FilterMode::Linear,mipmap_filter:MipmapFilterMode::Linear,anisotropy_clamp:8,..Default::default()});
  let shs=d.create_sampler(&SamplerDescriptor{mag_filter:FilterMode::Linear,min_filter:FilterMode::Linear,compare:Some(CompareFunction::LessEqual),..Default::default()});
  let sht=d.create_texture(&TextureDescriptor{label:None,size:Extent3d{width:SH,height:SH,depth_or_array_layers:3},mip_level_count:1,sample_count:1,dimension:TextureDimension::D2,format:DEP,usage:TextureUsages::RENDER_ATTACHMENT|TextureUsages::TEXTURE_BINDING,view_formats:&[]});
  let shv=std::array::from_fn(|i|sht.create_view(&TextureViewDescriptor{dimension:Some(TextureViewDimension::D2),base_array_layer:i as u32,array_layer_count:Some(1),..Default::default()}));
  let ub=|n:u64|d.create_buffer(&BufferDescriptor{label:None,size:n,usage:BufferUsages::UNIFORM|BufferUsages::COPY_DST,mapped_at_creation:false});
  let ul=|b,v|BindGroupLayoutEntry{binding:b,visibility:v,ty:BindingType::Buffer{ty:BufferBindingType::Uniform,has_dynamic_offset:false,min_binding_size:None},count:None};
  let fs=ShaderStages::FRAGMENT;
  let gl=d.create_bind_group_layout(&BindGroupLayoutDescriptor{label:None,entries:&[ul(0,ShaderStages::VERTEX_FRAGMENT),BindGroupLayoutEntry{binding:1,visibility:fs,ty:BindingType::Sampler(SamplerBindingType::Filtering),count:None},BindGroupLayoutEntry{binding:2,visibility:fs,ty:BindingType::Sampler(SamplerBindingType::Comparison),count:None},BindGroupLayoutEntry{binding:3,visibility:fs,ty:BindingType::Texture{sample_type:TextureSampleType::Depth,view_dimension:TextureViewDimension::D2Array,multisampled:false},count:None}]});
  let gb=ub(size_of::<Gl>()as u64);
  let g=d.create_bind_group(&BindGroupDescriptor{label:None,layout:&gl,entries:&[BindGroupEntry{binding:0,resource:gb.as_entire_binding()},BindGroupEntry{binding:1,resource:BindingResource::Sampler(&smp)},BindGroupEntry{binding:2,resource:BindingResource::Sampler(&shs)},BindGroupEntry{binding:3,resource:BindingResource::TextureView(&sht.create_view(&TextureViewDescriptor{dimension:Some(TextureViewDimension::D2Array),..Default::default()}))}]});
  // na passada de sombra o mapa de sombra nao pode estar ligado: grupo 0 proprio
  let dummy=d.create_texture(&TextureDescriptor{label:None,size:Extent3d{width:1,height:1,depth_or_array_layers:3},mip_level_count:1,sample_count:1,dimension:TextureDimension::D2,format:DEP,usage:TextureUsages::TEXTURE_BINDING|TextureUsages::RENDER_ATTACHMENT,view_formats:&[]});
  let g_sh=d.create_bind_group(&BindGroupDescriptor{label:None,layout:&gl,entries:&[BindGroupEntry{binding:0,resource:gb.as_entire_binding()},BindGroupEntry{binding:1,resource:BindingResource::Sampler(&smp)},BindGroupEntry{binding:2,resource:BindingResource::Sampler(&shs)},BindGroupEntry{binding:3,resource:BindingResource::TextureView(&dummy.create_view(&TextureViewDescriptor{dimension:Some(TextureViewDimension::D2Array),..Default::default()}))}]});
  let cl=d.create_bind_group_layout(&BindGroupLayoutDescriptor{label:None,entries:&[ul(0,ShaderStages::VERTEX)]});
  let cb=std::array::from_fn(|_|{let b=ub(64);let g=d.create_bind_group(&BindGroupDescriptor{label:None,layout:&cl,entries:&[BindGroupEntry{binding:0,resource:b.as_entire_binding()}]});(b,g)});
  let ml=mat_layout(&d); let pl=d.create_pipeline_layout(&PipelineLayoutDescriptor{label:None,bind_group_layouts:&[Some(&gl),Some(&ml)],immediate_size:0});
  let sl=d.create_pipeline_layout(&PipelineLayoutDescriptor{label:None,bind_group_layouts:&[Some(&gl),Some(&ml),Some(&cl)],immediate_size:0});
  let at=vertex_attr_array![0=>Float32x3,1=>Snorm8x4,2=>Float32x2,3=>Snorm8x4];
  let vb=[Some(VertexBufferLayout{array_stride:28,step_mode:VertexStepMode::Vertex,attributes:&at})];
  let geo=|layout:&PipelineLayout,ve:&str,fe:Option<&str>,cull:Option<Face>,blend:bool,a2c:bool,shadow:bool|d.create_render_pipeline(&RenderPipelineDescriptor{label:fe,layout:Some(layout),vertex:VertexState{module:&sm,entry_point:Some(ve),compilation_options:Default::default(),buffers:&vb},
   primitive:PrimitiveState{cull_mode:cull,front_face:FrontFace::Ccw,..Default::default()},
   depth_stencil:Some(DepthStencilState{format:DEP,depth_write_enabled:Some(!blend),depth_compare:Some(if shadow{CompareFunction::Less}else{CompareFunction::GreaterEqual}),stencil:Default::default(),bias:if shadow{DepthBiasState{constant:2,slope_scale:2.,clamp:0.}}else{Default::default()}}),
   multisample:MultisampleState{count:if shadow{1}else{4},mask:!0,alpha_to_coverage_enabled:a2c},
   fragment:fe.map(|e|FragmentState{module:&sm,entry_point:Some(e),compilation_options:Default::default(),targets:if shadow{&[]}else if blend{const{&[Some(ColorTargetState{format:HDR,blend:Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),write_mask:ColorWrites::ALL})]}}else{const{&[Some(ColorTargetState{format:HDR,blend:None,write_mask:ColorWrites::ALL})]}}}),multiview_mask:None,cache:None});
  let pipes=[geo(&pl,"vs",Some("fs"),Some(Face::Back),false,false,false),geo(&pl,"vs",Some("fs_test"),None,false,true,false),geo(&pl,"vs",Some("fs_blend"),Some(Face::Back),true,false,false)];
  let shp=[geo(&sl,"vs_sh",None,None,false,false,true),geo(&sl,"vs_sh",Some("fs_sh"),None,false,false,true)];
  let full=|m:&ShaderModule,l:&PipelineLayout,ve,fe,f:TextureFormat,sky:bool,add:bool|d.create_render_pipeline(&RenderPipelineDescriptor{label:Some(fe),layout:Some(l),vertex:VertexState{module:m,entry_point:Some(ve),compilation_options:Default::default(),buffers:&[]},primitive:Default::default(),
   depth_stencil:sky.then(||DepthStencilState{format:DEP,depth_write_enabled:Some(false),depth_compare:Some(CompareFunction::Equal),stencil:Default::default(),bias:Default::default()}),multisample:MultisampleState{count:if sky{4}else{1},..Default::default()},
   fragment:Some(FragmentState{module:m,entry_point:Some(fe),compilation_options:Default::default(),targets:&[Some(ColorTargetState{format:f,blend:add.then_some(BlendState{color:BlendComponent{src_factor:BlendFactor::One,dst_factor:BlendFactor::One,operation:BlendOperation::Add},alpha:BlendComponent::REPLACE}),write_mask:ColorWrites::ALL})]}),multiview_mask:None,cache:None});
  let gp=d.create_pipeline_layout(&PipelineLayoutDescriptor{label:None,bind_group_layouts:&[Some(&gl)],immediate_size:0});
  let sky=full(&sm,&gp,"vs_full","fs_sky",HDR,true,false);
  let tx=|b|BindGroupLayoutEntry{binding:b,visibility:fs,ty:BindingType::Texture{sample_type:TextureSampleType::Float{filterable:true},view_dimension:TextureViewDimension::D2,multisampled:false},count:None};
  let post_l=d.create_bind_group_layout(&BindGroupLayoutDescriptor{label:None,entries:&[ul(0,fs),BindGroupLayoutEntry{binding:1,visibility:fs,ty:BindingType::Sampler(SamplerBindingType::Filtering),count:None},tx(2),tx(3),tx(4)]});
  let aol=d.create_bind_group_layout(&BindGroupLayoutDescriptor{label:None,entries:&[BindGroupLayoutEntry{binding:0,visibility:fs,ty:BindingType::Texture{sample_type:TextureSampleType::Depth,view_dimension:TextureViewDimension::D2,multisampled:true},count:None}]});let apl=d.create_pipeline_layout(&PipelineLayoutDescriptor{label:None,bind_group_layouts:&[Some(&post_l),Some(&aol)],immediate_size:0});let aop=full(&pm,&apl,"vs","aof",TextureFormat::R8Unorm,false,false);let white=d.create_texture(&TextureDescriptor{label:None,size:Extent3d{width:1,height:1,depth_or_array_layers:1},mip_level_count:1,sample_count:1,dimension:TextureDimension::D2,format:TextureFormat::R8Unorm,usage:TextureUsages::TEXTURE_BINDING,view_formats:&[]}).create_view(&Default::default());
  let pp=d.create_pipeline_layout(&PipelineLayoutDescriptor{label:None,bind_group_layouts:&[Some(&post_l)],immediate_size:0});
  let(down,up,fin)=(full(&pm,&pp,"vs","down",HDR,false,false),full(&pm,&pp,"vs","up",HDR,false,true),full(&pm,&pp,"vs","fin",out,false,false));
  let cs=d.create_sampler(&SamplerDescriptor{mag_filter:FilterMode::Linear,min_filter:FilterMode::Linear,..Default::default()});
  let pb=ub(size_of::<Po>()as u64); let _=&g_sh;
  let mut r=Renderer{scene,gb,g,cb,pipes,sky,shp,shv,post_l,pb,down,up,fin,smp:cs,t:None,hour:16.6,exposure:1.0,d,q,g_sh,aop,aol,white,ad:None,quadro:0,desl:std::env::var_os("SP_B").is_some(),velha:[(Mat4::IDENTITY,Vec3::ZERO);3]};r.t=None;r}
 pub fn set_adapter(&mut self,a:Adapter){self.ad=Some(a)} pub fn adapter(&self)->&Adapter{self.ad.as_ref().unwrap()}
 pub fn scene(&self)->&Scene{&self.scene}
 fn targets(&mut self,ow:u32,oh:u32,scale:f32){let(w,h)=(((ow as f32*scale)as u32).max(8),((oh as f32*scale)as u32).max(8)); if self.t.as_ref().is_some_and(|t|(t.w,t.h,t.ow,t.oh)==(w,h,ow,oh)){return}
  let mk=|w:u32,h:u32,f,s,u|self.d.create_texture(&TextureDescriptor{label:None,size:Extent3d{width:w.max(1),height:h.max(1),depth_or_array_layers:1},mip_level_count:1,sample_count:s,dimension:TextureDimension::D2,format:f,usage:u,view_formats:&[]}).create_view(&Default::default());
  let ra=TextureUsages::RENDER_ATTACHMENT; let rt=ra|TextureUsages::TEXTURE_BINDING;
  self.t=Some(Targets{w,h,ow,oh,ms:mk(w,h,HDR,4,ra|TextureUsages::TRANSIENT_ATTACHMENT),dep:mk(w,h,DEP,4,rt),hdr:mk(w,h,HDR,1,rt),mips:(1..7).map(|i|mk(w>>i,h>>i,HDR,1,rt)).collect(),ao:mk(w/2,h/2,TextureFormat::R8Unorm,1,rt)})}
 fn sun(&self)->(Vec3,Vec3,Vec3,Vec3){let a=(self.hour-12.)/12.*std::f32::consts::PI; let dir=vec3(-a.sin()*0.92,a.cos()*0.86,-0.42).normalize(); let e=dir.y.max(0.02);
  let air=1./(e+0.06); let col=vec3((-0.055*air).exp(),(-0.13*air).exp(),(-0.30*air).exp())*13.; let day=smooth(-0.02,0.25,dir.y);
  let zen=vec3(0.13,0.33,0.88)*lerp(0.35,1.15,day); let hor=vec3(0.80,0.92,1.10)*lerp(0.8,1.2,day); let warm=1.-smooth(0.05,0.55,dir.y); (dir,col,zen,hor*Vec3::ONE.lerp(vec3(1.18,0.93,0.70),warm))}
 pub fn draw(&mut self,cam:Cam,out:&TextureView,ow:u32,oh:u32,scale:f32)->Stat{
  self.targets(ow,oh,scale); let mut st=Stat::default();
  let proj=Mat4::perspective_infinite_reverse_rh(cam.fov,ow as f32/oh as f32,0.15); let view=Mat4::look_to_rh(Vec3::ZERO,cam.f,cam.up); let vp=proj*view;
  let(sun,sunc,zen,hor)=self.sun(); let split=[28.,110.,420.]; let mut casc=[Mat4::IDENTITY;3]; let fr=self.quadro; self.quadro+=1;
  // as sombras de longe nao precisam ser refeitas em todo quadro: a media a cada 2, a longe a cada 4
  let nova=[true,fr<2||fr%2==0,fr<2||fr%4==1];
  let lv=Mat4::look_to_rh(Vec3::ZERO,-sun,if sun.y.abs()>0.95{Vec3::X}else{Vec3::Y});
  for i in 0..3{if !nova[i]{let(m,p0)=self.velha[i];casc[i]=m*Mat4::from_translation(cam.p-p0);continue} let r=split[i]; let ctr=cam.f*r*0.58; let wc=lv.transform_vector3(ctr+cam.p); let tx=2.*r/SH as f32; let sn=vec3((wc.x/tx).floor()*tx,(wc.y/tx).floor()*tx,wc.z)-lv.transform_vector3(cam.p);
   casc[i]=Mat4::orthographic_rh(sn.x-r,sn.x+r,sn.y-r,sn.y+r,-sn.z-900.,-sn.z+r+60.)*lv; self.velha[i]=(casc[i],cam.p); self.q.write_buffer(&self.cb[i].0,0,bytemuck::bytes_of(&casc[i].to_cols_array()))}
  let t=self.t.as_ref().unwrap(); let v4=|v:Vec3,w:f32|[v.x,v.y,v.z,w];
  self.q.write_buffer(&self.gb,0,bytemuck::bytes_of(&Gl{vp:vp.to_cols_array(),inv:vp.inverse().to_cols_array(),cam:v4(cam.p,1.),sun:v4(sun,0.),sunc:v4(sunc,0.),zen:v4(zen,0.),hor:v4(hor,1.),casc:casc.map(|c|c.to_cols_array()),split:[split[0],split[1],split[2],0.],px:[t.w as f32,t.h as f32,0.00016,0.]}));
  self.q.write_buffer(&self.pb,0,bytemuck::bytes_of(&Po{inv:vp.inverse().to_cols_array(),vp:vp.to_cols_array(),a:[self.exposure*0.95,if scale<0.99{0.55}else{0.25},t.h as f32/(2.*(cam.fov*0.5).tan()),0.],sun:v4(sun,0.)}));
  let mut e=self.d.create_command_encoder(&Default::default());
  let s=&self.scene; let lod=|m:&Mesh,k:f32|{let d=(m.c-cam.p).length();(m.lod.1<=0.||d*k<m.lod.1)&&d>=m.lod.0};
  for i in 0..3{if !nova[i]{continue} let pl=planes(casc[i]); let mut p=e.begin_render_pass(&RenderPassDescriptor{label:Some("sombra"),color_attachments:&[],depth_stencil_attachment:Some(RenderPassDepthStencilAttachment{view:&self.shv[i],depth_ops:Some(Operations{load:LoadOp::Clear(1.),store:StoreOp::Store}),stencil_ops:None}),..Default::default()});
   p.set_bind_group(0,&self.g_sh,&[]); p.set_bind_group(2,&self.cb[i].1,&[]); let(mut cg,mut cm,mut cp)=(!0,!0,!0);
   for m in &s.meshes{if !m.cast||!lod(m,1.)||m.r*2.<split[i]*[0.006,0.014,0.022][i]||!inside(&pl[..4],m.c-cam.p,m.r){continue}
    let k=(m.pass==Pass::Test)as usize; if cp!=k{p.set_pipeline(&self.shp[k]);cp=k} if cg!=m.geo{let g=&s.geos[m.geo as usize];if !self.desl{p.set_vertex_buffer(0,g.v.slice(..));}p.set_index_buffer(g.i.slice(..),IndexFormat::Uint16);cg=m.geo} if cm!=m.mat{p.set_bind_group(1,&s.mats[m.mat as usize],&[]);cm=m.mat}
    if self.desl{p.set_vertex_buffer(0,s.geos[m.geo as usize].v.slice(m.base as u64*28..));p.draw_indexed(m.first..m.first+m.count,0,0..1)}else{p.draw_indexed(m.first..m.first+m.count,m.base,0..1)};st.sdraws+=1;st.stris+=m.count as u64/3}}
  {let pl=planes(vp); let pxf=oh as f32/(cam.fov*0.5).tan(); let mut p=e.begin_render_pass(&RenderPassDescriptor{label:Some("cena"),color_attachments:&[Some(RenderPassColorAttachment{view:&t.ms,depth_slice:None,resolve_target:Some(&t.hdr),ops:Operations{load:LoadOp::Clear(Color::BLACK),store:StoreOp::Discard}})],depth_stencil_attachment:Some(RenderPassDepthStencilAttachment{view:&t.dep,depth_ops:Some(Operations{load:LoadOp::Clear(0.),store:StoreOp::Store}),stencil_ops:None}),..Default::default()});
   p.set_bind_group(0,&self.g,&[]); let mut blend=vec![]; let(mut cg,mut cm,mut cp)=(!0,!0,!0);
   macro_rules! dr{($m:expr)=>{{let m:&Mesh=$m;let k=m.pass as usize; if cp!=k{p.set_pipeline(&self.pipes[k]);cp=k} if cg!=m.geo{let g=&s.geos[m.geo as usize];if !self.desl{p.set_vertex_buffer(0,g.v.slice(..));}p.set_index_buffer(g.i.slice(..),IndexFormat::Uint16);cg=m.geo} if cm!=m.mat{p.set_bind_group(1,&s.mats[m.mat as usize],&[]);cm=m.mat}
    if self.desl{p.set_vertex_buffer(0,s.geos[m.geo as usize].v.slice(m.base as u64*28..));p.draw_indexed(m.first..m.first+m.count,0,0..1)}else{p.draw_indexed(m.first..m.first+m.count,m.base,0..1)};st.draws+=1;st.tris+=m.count as u64/3}}}
   for m in &s.meshes{let c=m.c-cam.p; if !lod(m,1.)||!inside(&pl[..4],c,m.r)||m.r/c.length().max(1.)*pxf<1.5{continue} if m.pass==Pass::Blend{blend.push((c.length(),m));continue} dr!(m)}
   p.set_pipeline(&self.sky);p.draw(0..3,0..1);cp=!0; blend.sort_by(|a,b|b.0.total_cmp(&a.0)); for(_,m)in blend{dr!(m)}}
  let bg=|a:&TextureView,b:&TextureView,ao:&TextureView|self.d.create_bind_group(&BindGroupDescriptor{label:None,layout:&self.post_l,entries:&[BindGroupEntry{binding:0,resource:self.pb.as_entire_binding()},BindGroupEntry{binding:1,resource:BindingResource::Sampler(&self.smp)},BindGroupEntry{binding:2,resource:BindingResource::TextureView(a)},BindGroupEntry{binding:3,resource:BindingResource::TextureView(b)},BindGroupEntry{binding:4,resource:BindingResource::TextureView(ao)}]});
  {let g=bg(&t.hdr,&t.hdr,&self.white);let dg=self.d.create_bind_group(&BindGroupDescriptor{label:None,layout:&self.aol,entries:&[BindGroupEntry{binding:0,resource:BindingResource::TextureView(&t.dep)}]});let mut p=e.begin_render_pass(&RenderPassDescriptor{color_attachments:&[Some(RenderPassColorAttachment{view:&t.ao,depth_slice:None,resolve_target:None,ops:Operations{load:LoadOp::Clear(Color::WHITE),store:StoreOp::Store}})],..Default::default()});p.set_pipeline(&self.aop);p.set_bind_group(0,&g,&[]);p.set_bind_group(1,&dg,&[]);p.draw(0..3,0..1)}
  let mut pass=|pi:&RenderPipeline,dst:&TextureView,a:&TextureView,b:&TextureView,keep:bool|{let g=bg(a,b,if std::ptr::eq(pi,&self.fin){&t.ao}else{&self.white});let mut p=e.begin_render_pass(&RenderPassDescriptor{color_attachments:&[Some(RenderPassColorAttachment{view:dst,depth_slice:None,resolve_target:None,ops:Operations{load:if keep{LoadOp::Load}else{LoadOp::Clear(Color::BLACK)},store:StoreOp::Store}})],..Default::default()});p.set_pipeline(pi);p.set_bind_group(0,&g,&[]);p.draw(0..3,0..1)};
  let n=t.mips.len(); for i in 0..n{let a=if i==0{&t.hdr}else{&t.mips[i-1]};pass(&self.down,&t.mips[i],a,a,false)} for i in (0..n-1).rev(){pass(&self.up,&t.mips[i],&t.mips[i+1],&t.mips[i+1],true)}
  pass(&self.fin,out,&t.hdr,&t.mips[0],false); self.q.submit([e.finish()]); st}
}
fn smooth(a:f32,b:f32,x:f32)->f32{let t=((x-a)/(b-a)).clamp(0.,1.);t*t*(3.-2.*t)} fn lerp(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}

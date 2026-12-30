//! Le os modelos .kn5 da pista e poe tudo na memoria da placa, com vertices de 28 bytes (o arquivo usa 44).
use glam::*; use rustyac_content::kn5::Kn5; use std::{collections::HashMap, path::Path, sync::Arc};
#[repr(C)] #[derive(Clone,Copy,bytemuck::Pod,bytemuck::Zeroable)]
pub struct Vtx{pub p:[f32;3],pub n:[i8;4],pub uv:[f32;2],pub t:[i8;4]}
#[repr(C)] #[derive(Clone,Copy,Default,bytemuck::Pod,bytemuck::Zeroable)]
pub struct Mat{pub k:[f32;4],pub f:[f32;4],pub mult:[f32;4],pub sun:[f32;4],pub flags:[u32;4],pub em:[[f32;4];4]}
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug)] pub enum Pass{Opaque,Test,Blend}
pub struct Mesh{pub c:Vec3,pub r:f32,pub lod:(f32,f32),pub first:u32,pub count:u32,pub base:i32,pub geo:u32,pub mat:u32,pub pass:Pass,pub cast:bool}
pub struct Geo{pub v:wgpu::Buffer,pub i:wgpu::Buffer}
pub struct Scene{pub geos:Vec<Geo>,pub meshes:Vec<Mesh>,pub mats:Vec<wgpu::BindGroup>,pub dummies:Vec<(String,Mat4)>,pub gpu_bytes:u64,pub em:Vec<Em>,pub conf:crate::conf::Conf}
/// material que acende: buffer, valores e quem manda em cada canal
pub struct Em{pub ub:wgpu::Buffer,pub m:Mat,pub canais:Vec<(usize,Vec3,String)>,pub ult:f32}
struct Raw{map:Arc<memmap2::Mmap>,off:usize,len:usize}
pub fn snorm(v:Vec3)->[i8;4]{let v=v.normalize_or(Vec3::Y)*127.;[v.x as i8,v.y as i8,v.z as i8,0]}
fn rd32(b:&[u8],o:usize)->u32{u32::from_le_bytes(b[o..o+4].try_into().unwrap())}
pub fn dds(d:&wgpu::Device,q:&wgpu::Queue,b:&[u8],skip:u32,total:&mut u64)->Option<wgpu::Texture>{
 use wgpu::TextureFormat as F; if b.len()<148||&b[0..4]!=b"DDS "{return None}
 let(mut h,mut w)=(rd32(b,12),rd32(b,16)); let mips=rd32(b,28).max(1); let cc=&b[84..88]; let mut o=128usize;
 let (u,s,bs)=if cc==b"DXT1"{(F::Bc1RgbaUnorm,F::Bc1RgbaUnormSrgb,8)}else if cc==b"DXT5"{(F::Bc3RgbaUnorm,F::Bc3RgbaUnormSrgb,16)}
  else if cc==b"DXT3"{(F::Bc2RgbaUnorm,F::Bc2RgbaUnormSrgb,16)}
  else if cc==b"DX10"{o=148;match rd32(b,128){98|99=>(F::Bc7RgbaUnorm,F::Bc7RgbaUnormSrgb,16),_=>return None}}
  else if rd32(b,88)==32{(F::Bgra8Unorm,F::Bgra8UnormSrgb,0)}else{return None};
 let size=|w:u32,h:u32|if bs==0{(w*4,h)}else{(w.div_ceil(4)*bs,h.div_ceil(4))};
 let mut keep=mips; for _ in 0..skip{ if keep>1&&w>64&&h>64&&(bs==0||(w/2%4==0&&h/2%4==0)){let(p,r)=size(w,h);o+=(p*r)as usize;w/=2;h/=2;keep-=1}}
 if bs!=0&&(w%4!=0||h%4!=0){return None}
 let t=d.create_texture(&wgpu::TextureDescriptor{label:None,size:wgpu::Extent3d{width:w,height:h,depth_or_array_layers:1},mip_level_count:keep.min(32-w.max(h).leading_zeros()),sample_count:1,dimension:wgpu::TextureDimension::D2,format:u,usage:wgpu::TextureUsages::TEXTURE_BINDING|wgpu::TextureUsages::COPY_DST,view_formats:&[s]});
 for m in 0..t.mip_level_count(){let(mw,mh)=((w>>m).max(1),(h>>m).max(1));let(p,r)=size(mw,mh);let n=(p*r)as usize;if o+n>b.len(){break}
  let ext=if bs==0{(mw,mh)}else{(mw.next_multiple_of(4),mh.next_multiple_of(4))};
  q.write_texture(wgpu::TexelCopyTextureInfo{texture:&t,mip_level:m,origin:wgpu::Origin3d::ZERO,aspect:wgpu::TextureAspect::All},&b[o..o+n],wgpu::TexelCopyBufferLayout{offset:0,bytes_per_row:Some(p),rows_per_image:Some(r)},wgpu::Extent3d{width:ext.0,height:ext.1,depth_or_array_layers:1});
  o+=n;*total+=n as u64}
 Some(t)}
pub fn mat_layout(d:&wgpu::Device)->wgpu::BindGroupLayout{
 let mut e=vec![wgpu::BindGroupLayoutEntry{binding:0,visibility:wgpu::ShaderStages::FRAGMENT,ty:wgpu::BindingType::Buffer{ty:wgpu::BufferBindingType::Uniform,has_dynamic_offset:false,min_binding_size:None},count:None}];
 for i in 1..8{e.push(wgpu::BindGroupLayoutEntry{binding:i,visibility:wgpu::ShaderStages::FRAGMENT,ty:wgpu::BindingType::Texture{sample_type:wgpu::TextureSampleType::Float{filterable:true},view_dimension:wgpu::TextureViewDimension::D2,multisampled:false},count:None})}
 d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor{label:None,entries:&e})}
#[allow(clippy::too_many_arguments)]
pub fn material(d:&wgpu::Device,_q:&wgpu::Queue,ml:&wgpu::BindGroupLayout,src:&rustyac_content::kn5::Material,white:&wgpu::TextureView,flat:&wgpu::TextureView,e_tex:Option<&str>,carro:bool,get:&mut dyn FnMut(&str)->Option<wgpu::Texture>)->(wgpu::BindGroup,wgpu::Buffer,Mat){
    let sh=src.shader.game_text().to_string();
    let pr=|n:&str,df:f32|src.property(n).map_or(df,|p|p.value);
    let has=|n:&str|src.textures.iter().any(|t|t.name.game_text()==n);
    let mut fl=0u32; if has("txNormal"){fl|=1} if has("txMaps"){fl|=2} if has("txDetail")&&pr("useDetail",0.)>0.{fl|=4} if has("txMask"){fl|=8} if sh=="ksTree"{fl|=16} if sh=="ksPerPixelAlpha"{fl|=32} if has("txDetailNM"){fl|=64} if sh.contains("Reflection"){fl|=128} if src.name.game_text().contains("agua"){fl|=256} if e_tex.is_some(){fl|=1024} if carro{fl|=512}
    let mt=Mat{k:[pr("ksDiffuse",0.25)/0.26,pr("ksSpecular",0.),pr("ksSpecularEXP",10.),pr("ksAlphaRef",0.5)],f:[pr("fresnelC",0.),pr("fresnelEXP",5.),pr("fresnelMaxLevel",0.),pr("alpha",1.)],
     mult:[pr("multR",1.),pr("multG",1.),pr("multB",1.),pr("multA",1.)],sun:[pr("magicMult",1.),pr("detailUVMultiplier",1.),pr("ksAmbient",0.25)/0.26,pr("detailNMMult",0.)],flags:[fl,0,0,0],em:[[0.;4];4]};
    let ub=wgpu::util::DeviceExt::create_buffer_init(d,&wgpu::util::BufferInitDescriptor{label:None,contents:bytemuck::bytes_of(&mt),usage:wgpu::BufferUsages::UNIFORM|wgpu::BufferUsages::COPY_DST});
    let slots:[(&str,bool);7]=if fl&8!=0{[("txDiffuse",true),("txMask",false),("txDetailR",true),("txDetailG",true),("txDetailB",true),("txDetailA",true),("txDetailNM",false)]}else{[("txDiffuse",true),("txNormal",false),("txMaps",false),("txDetail",true),("E",true),("",false),("",false)]};
    let views:Vec<_>=slots.iter().map(|(n,srgb)|{let nm=if *n=="E"{e_tex.map(|x|x.to_string())}else{src.textures.iter().find(|t|t.name.game_text()==*n).map(|t|t.texture.game_text().to_lowercase())};
     nm.and_then(|nm|get(&nm)).map(|t|t.create_view(&wgpu::TextureViewDescriptor{format:Some(if *srgb&&t.format()!=wgpu::TextureFormat::Rgba8Unorm{t.format().add_srgb_suffix()}else{t.format()}),usage:Some(wgpu::TextureUsages::TEXTURE_BINDING),..Default::default()}))
      .unwrap_or_else(||if *n=="txNormal"||*n=="txDetailNM"{flat.clone()}else{white.clone()})}).collect();
    let mut e=vec![wgpu::BindGroupEntry{binding:0,resource:ub.as_entire_binding()}]; for(i,v)in views.iter().enumerate(){e.push(wgpu::BindGroupEntry{binding:i as u32+1,resource:wgpu::BindingResource::TextureView(v)})}
    (d.create_bind_group(&wgpu::BindGroupDescriptor{label:None,layout:ml,entries:&e}),ub,mt)}
/// texturas de 1 ponto para o que faltar: branca e normal reta
pub fn lisas(d:&wgpu::Device,q:&wgpu::Queue)->(wgpu::TextureView,wgpu::TextureView){let one=|c:[u8;4]|{let t=d.create_texture(&wgpu::TextureDescriptor{label:None,size:wgpu::Extent3d{width:1,height:1,depth_or_array_layers:1},mip_level_count:1,sample_count:1,dimension:wgpu::TextureDimension::D2,format:wgpu::TextureFormat::Rgba8Unorm,usage:wgpu::TextureUsages::TEXTURE_BINDING|wgpu::TextureUsages::COPY_DST,view_formats:&[]});
  q.write_texture(t.as_image_copy(),&c,wgpu::TexelCopyBufferLayout{offset:0,bytes_per_row:Some(4),rows_per_image:None},wgpu::Extent3d{width:1,height:1,depth_or_array_layers:1});t.create_view(&Default::default())};(one([255;4]),one([128,128,255,255]))}
/// `near`: so carrega o que fica ate essa distancia do ponto (0 = a cidade toda). `skip`: niveis de textura a pular.
pub fn load(d:&wgpu::Device,q:&wgpu::Queue,dir:&Path,near:Option<(Vec3,f32)>,skip:u32)->std::io::Result<Scene>{
 let ini=std::fs::read_to_string(dir.join("models.ini"))?; let mut files=vec![];
 for f in ini.lines().filter_map(|l|l.trim().strip_prefix("FILE=")){let p=dir.join(f.trim());let k=Kn5::open(&p)?;let m=Arc::new(unsafe{memmap2::Mmap::map(&std::fs::File::open(&p)?)?});files.push((k,m))}
 // texturas repetidas entre os arquivos ficam vazias em todos menos um
 let mut raws:HashMap<String,Raw>=HashMap::new();
 for(k,m)in &files{for t in &k.textures{if t.size>128{raws.entry(t.name.game_text().to_lowercase()).or_insert(Raw{map:m.clone(),off:t.offset as usize,len:t.size as usize});}}}
 let mut total=0u64; let mut tex:HashMap<String,Option<wgpu::Texture>>=HashMap::new();
 let(white,flat)=lisas(d,q); let conf=crate::conf::ler(&dir.join("extension/ext_config.ini")); let ml=mat_layout(d);
 let mut s=Scene{geos:vec![],meshes:vec![],mats:vec![],dummies:vec![],gpu_bytes:0,em:vec![],conf:Default::default()};
 for(k,m)in &files{
  let mut vs:Vec<Vtx>=vec![];let mut is:Vec<u16>=vec![];let mut mm:HashMap<u32,u32>=HashMap::new();
  for(ni,n)in k.nodes.iter().enumerate(){
   let Some(g)=&n.mesh else{let t=n.name.game_text();if t.starts_with("AC_"){let w=k.world_matrix(ni);s.dummies.push((t.into(),Mat4::from_cols_array_2d(&std::array::from_fn(|a|std::array::from_fn(|b|w[a][b])))))}continue};
   if !g.is_renderable||!g.is_visible||!n.active||g.index_count==0{continue}
   let c=Vec3::from(g.bounding_centre); if let Some((p,r))=near{if (c-p).length()-g.bounding_radius>r{continue}}
   let src=&k.materials[g.material_id as usize]; let sh=src.shader.game_text().to_string();
   let mat=*mm.entry(g.material_id).or_insert_with(||{
    let nome=src.name.game_text().to_string(); let e_tex=conf.emis.iter().find(|x|x.0.iter().any(|p|crate::conf::casa(p,&nome))).map(|x|x.1.clone());
    let canais:Vec<_>=conf.aj.iter().filter(|a|a.mats.iter().any(|p|crate::conf::casa(p,&nome))).map(|a|(a.canal.min(3),a.cor,a.cond.clone())).collect();
    let(bg,ub,mt)=material(d,q,&ml,src,&white,&flat,e_tex.as_deref(),false,&mut |nm|tex.entry(nm.to_string()).or_insert_with(||raws.get(nm).and_then(|r|dds(d,q,&r.map[r.off..r.off+r.len],skip,&mut total))).clone());
    if !canais.is_empty(){s.em.push(Em{ub,m:mt,canais,ult:-1.})}
    s.mats.push(bg); s.mats.len()as u32-1});
   let pass=if src.alpha_blend_mode!=0{Pass::Blend}else if src.alpha_tested||sh=="ksTree"||sh.ends_with("AT"){Pass::Test}else{Pass::Opaque};
   let base=vs.len()as i32; let st=g.vertex_stride as usize; let vo=g.vertex_offset as usize;
   for i in 0..g.vertex_count as usize{let b=&m[vo+i*st..vo+(i+1)*st];let f=|o:usize|f32::from_le_bytes(b[o*4..o*4+4].try_into().unwrap());
    vs.push(Vtx{p:[f(0),f(1),f(2)],n:snorm(vec3(f(3),f(4),f(5))),uv:[f(6),f(7)],t:snorm(vec3(f(8),f(9),f(10)))})}
   if is.len()%2==1{is.push(0)} // o Metal pede indices alinhados em 4 bytes
   let first=is.len()as u32; let io=g.index_offset as usize; is.extend(m[io..io+g.index_count as usize*2].chunks_exact(2).map(|c|u16::from_le_bytes([c[0],c[1]])));
   s.meshes.push(Mesh{c,r:g.bounding_radius,lod:(g.lod_in,g.lod_out),first,count:g.index_count,base,geo:s.geos.len()as u32,mat,pass,cast:g.cast_shadows&&pass!=Pass::Blend});
  }
  if vs.is_empty(){continue} if is.len()%2==1{is.push(0)}
  use wgpu::util::DeviceExt; total+=(vs.len()*28+is.len()*2)as u64;
  s.geos.push(Geo{v:d.create_buffer_init(&wgpu::util::BufferInitDescriptor{label:None,contents:bytemuck::cast_slice(&vs),usage:wgpu::BufferUsages::VERTEX}),i:d.create_buffer_init(&wgpu::util::BufferInitDescriptor{label:None,contents:bytemuck::cast_slice(&is),usage:wgpu::BufferUsages::INDEX})});
  q.submit([]); let _=d.poll(wgpu::PollType::wait_indefinitely());
 }
 s.meshes.sort_by_key(|m|(m.pass,m.geo,m.mat)); s.gpu_bytes=total; s.conf=conf; Ok(s)}

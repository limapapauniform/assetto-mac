//! Modelos que se mexem: o carro do jogador e os do transito. Cada peca pertence a um grupo (corpo, rodas, cubos, volante).
use crate::{scene::*}; use glam::*; use rustyac_content::kn5::Kn5; use std::{collections::HashMap,path::Path};
#[derive(Clone,Copy,PartialEq,Eq,Hash,PartialOrd,Ord,Debug)] pub enum Luz{Nada,Farol,Lanterna,Freio,SetaE,SetaD}
#[derive(Clone,Copy,PartialEq,Eq,Hash,PartialOrd,Ord,Debug)] pub enum Vista{Sempre,Dentro,Fora}
pub struct Peca{pub first:u32,pub count:u32,pub mat:u32,pub pass:Pass,pub grupo:u8,pub luz:Luz,pub vista:Vista,pub cast:bool,pub pintura:bool}
/// grupos: 0 corpo, 1-4 rodas, 5-8 cubos, 9 volante
pub struct Modelo{pub geo:Geo,pub pecas:Vec<Peca>,pub mats:Vec<wgpu::BindGroup>,pub raio:f32,pub lim:(Vec3,Vec3),pub base:[Mat4;10],pub tintas:Vec<Vec<wgpu::BindGroup>>}
fn m4(w:&[[f32;4];4])->Mat4{Mat4::from_cols_array_2d(w)}
fn imagem(d:&wgpu::Device,q:&wgpu::Queue,b:&[u8],t:&mut u64)->Option<wgpu::Texture>{if let Some(x)=dds(d,q,b,0,t){return Some(x)}
 let i=image::load_from_memory(b).ok()?.to_rgba8();let(w,h)=i.dimensions();let n=32-w.max(h).leading_zeros();use wgpu::*;
 let x=d.create_texture(&TextureDescriptor{label:None,size:Extent3d{width:w,height:h,depth_or_array_layers:1},mip_level_count:n,sample_count:1,dimension:TextureDimension::D2,format:TextureFormat::Bgra8Unorm,usage:TextureUsages::TEXTURE_BINDING|TextureUsages::COPY_DST,view_formats:&[TextureFormat::Bgra8UnormSrgb]});
 let mut m=i;for l in 0..n{let(w,h)=m.dimensions();let mut o=m.clone().into_raw();for c in o.chunks_exact_mut(4){c.swap(0,2)}q.write_texture(TexelCopyTextureInfo{texture:&x,mip_level:l,origin:Origin3d::ZERO,aspect:TextureAspect::All},&o,TexelCopyBufferLayout{offset:0,bytes_per_row:Some(w*4),rows_per_image:None},Extent3d{width:w,height:h,depth_or_array_layers:1});*t+=o.len()as u64;
  if l+1<n{m=image::imageops::resize(&m,(w/2).max(1),(h/2).max(1),image::imageops::FilterType::Triangle)}}Some(x)}
/// `troca`: pasta da pintura (as texturas dela valem no lugar das do modelo). `tintas`: texturas que trocam a cor (transito). `luzes`: nome da malha -> luz
pub fn abrir(d:&wgpu::Device,q:&wgpu::Queue,p:&Path,troca:Option<&Path>,tintas:&[std::path::PathBuf],luzes:&HashMap<String,Luz>,olho:Option<Vec3>)->std::io::Result<Modelo>{
 let k=Kn5::open(p)?;let mut r=k.reader()?;let ml=mat_layout(d);let(white,flat)=lisas(d,q);let mut total=0u64;
 let pele:HashMap<String,std::path::PathBuf>=troca.and_then(|t|std::fs::read_dir(t).ok()).map(|it|it.filter_map(|e|{let e=e.ok()?;Some((e.file_name().to_string_lossy().to_lowercase(),e.path()))}).collect()).unwrap_or_default();
 let mut tex:HashMap<String,Option<wgpu::Texture>>=HashMap::new();
 let n=k.nodes.len();let world:Vec<Mat4>=(0..n).map(|i|m4(&k.world_matrix(i))).collect();
 // grupo, visibilidade e se esta ligado descem do pai para o filho
 let mut gr=vec![0u8;n];let mut vi=vec![Vista::Sempre;n];let mut on=vec![true;n];let mut raiz=vec![usize::MAX;n];let mut base=[Mat4::IDENTITY;10];
 let nomes:Vec<String>=k.nodes.iter().map(|x|x.name.game_text().to_uppercase()).collect();let tem_dentro=nomes.iter().any(|x|x=="COCKPIT_HR");
 for i in 0..n{if let Some(p)=k.nodes[i].parent{gr[i]=gr[p];vi[i]=vi[p];on[i]=on[p];raiz[i]=raiz[p]} let t=&nomes[i];
  let g=match t.as_str(){"WHEEL_LF"=>1,"WHEEL_RF"=>2,"WHEEL_LR"=>3,"WHEEL_RR"=>4,"SUSP_LF"=>5,"SUSP_RF"=>6,"SUSP_LR"=>7,"SUSP_RR"=>8,"STEER_HR"|"STEER_LR"=>9,_=>0};
  if g>0&&k.nodes[i].mesh.is_none(){gr[i]=g;raiz[i]=i;if g<9||t=="STEER_HR"||base[9]==Mat4::IDENTITY{base[g as usize]=world[i]}}
  if t=="COCKPIT_HR"{vi[i]=Vista::Dentro} if t=="COCKPIT_LR"&&tem_dentro{vi[i]=Vista::Fora} if t.contains("RIM_BLUR")||t.contains("BLUR_RIM")||t.starts_with("DAMAGE_GLASS"){on[i]=false} if !k.nodes[i].active&&!(t=="COCKPIT_LR"||t=="COCKPIT_HR"){on[i]=false}}
 let mut lote:std::collections::BTreeMap<(Pass,u32,u8,Luz,Vista,bool,bool),(Vec<Vtx>,Vec<u32>)>=Default::default();let mut raio=0f32;let mut lim=(Vec3::splat(f32::MAX),Vec3::splat(f32::MIN));
 for i in 0..n{let Some(g)=&k.nodes[i].mesh else{continue};if !on[i]||!g.is_renderable||!g.is_visible||g.index_count==0||!g.bones.is_empty()||g.lod_in>0.{continue}
  let src=&k.materials[g.material_id as usize];let nm=k.nodes[i].name.game_text();let pass=if src.alpha_blend_mode!=0{Pass::Blend}else if src.alpha_tested||src.shader.game_text().ends_with("AT"){Pass::Test}else{Pass::Opaque};
  let m=if gr[i]>0{world[raiz[i]].inverse()*world[i]}else{world[i]};let nmx=Mat3::from_mat4(m);
  let lz=luzes.get(nm).copied().unwrap_or(match nm{"farol"=>Luz::Farol,"lanterna"=>Luz::Lanterna,"freio"=>Luz::Freio,"seta_e"=>Luz::SetaE,"seta_d"=>Luz::SetaD,_=>Luz::Nada});
  let e=lote.entry((pass,g.material_id,gr[i],lz,vi[i],g.cast_shadows&&pass!=Pass::Blend,nm=="pintura"||src.name.game_text()=="pintura")).or_default();let b0=e.0.len()as u32;let raw=r.vertex_bytes(g)?;let st=g.vertex_stride as usize;
  for c in raw.chunks_exact(st){let f=|o:usize|f32::from_le_bytes(c[o*4..o*4+4].try_into().unwrap());let p=m.transform_point3(vec3(f(0),f(1),f(2)));raio=raio.max(p.length());if gr[i]==0{lim.0=lim.0.min(p);lim.1=lim.1.max(p)}e.0.push(Vtx{p:p.into(),n:snorm(nmx*vec3(f(3),f(4),f(5))),uv:[f(6),f(7)],t:snorm(nmx*vec3(f(8),f(9),f(10)))})}
  e.1.extend(r.indices(g)?.iter().map(|x|*x as u32+b0))}
 // o motorista vira um boneco de teste de colisao
 let mut cab=olho;let mut achou=false;let dentro:std::collections::HashSet<u32>=k.nodes.iter().filter(|x|x.name.game_text()=="interior").filter_map(|x|x.mesh.as_ref().map(|m|m.material_id)).collect();
 for(c,(v,ix))in lote.iter_mut(){if dentro.contains(&c.1)&&c.2==0{let(n,h)=crate::boneco::tira(v,ix);if let Some(h)=h{*ix=n;cab=Some(h);achou=true}}}
 let mut vs=vec![];let mut is:Vec<u32>=vec![];let mut pecas=vec![];let mut mm:HashMap<u32,u32>=HashMap::new();let mut mats=vec![];let mut pint=vec![];
 let mut rd=k.reader()?;let mut pega=|nm:&str,tex:&mut HashMap<String,Option<wgpu::Texture>>,total:&mut u64|tex.entry(nm.to_string()).or_insert_with(||{if let Some(b)=pele.get(nm).and_then(|p|std::fs::read(p).ok()){if let Some(t)=imagem(d,q,&b,total){return Some(t)}}
   let t=k.textures.iter().find(|t|t.name.game_text().eq_ignore_ascii_case(nm))?;imagem(d,q,&rd.texture(t).ok()?,total)}).clone();
 for((pass,mid,grupo,luz,vista,cast,pi),(v,ix))in lote{let b=vs.len()as u32;vs.extend(v);let first=is.len()as u32;is.extend(ix.iter().map(|x|x+b));
  let mat=*mm.entry(mid).or_insert_with(||{mats.push(material(d,q,&ml,&k.materials[mid as usize],&white,&flat,None,true,&mut|nm|pega(nm,&mut tex,&mut total)).0);if pi{pint.push((mats.len()-1,mid))}mats.len()as u32-1});
  pecas.push(Peca{first,count:ix.len()as u32,mat,pass,grupo,luz,vista,cast,pintura:pi})}
 // o boneco feito por formula ficou feio: o lugar fica vazio ate o modelo realista chegar
 if let Some(h)=cab.filter(|_|std::env::var_os("SP_BONECO").is_some()){if let Some(src)=k.materials.iter().find(|m|m.shader.game_text()=="ksPerPixel").or(k.materials.first()){let vol=if base[9]!=Mat4::IDENTITY&&!achou{base[9].w_axis.truncate()}else{h+vec3(0.,-0.335,0.575)};let(v,ix)=crate::boneco::boneco(h,vol);use wgpu::*;let l=crate::boneco::L;
  let img=image::RgbaImage::from_raw(l,l,crate::boneco::pintura()).unwrap();let mut png=std::io::Cursor::new(vec![]);let t=img.write_to(&mut png,image::ImageFormat::Png).ok().and_then(|_|imagem(d,q,png.get_ref(),&mut total));let mut sm=src.clone();for p in &mut sm.properties{match p.name.game_text(){"ksDiffuse"|"ksAmbient"=>p.value=0.26,"ksSpecular"=>p.value=0.12,"ksSpecularEXP"=>p.value=22.,_=>{}}}
  mats.push(material(d,q,&ml,&sm,&white,&flat,None,true,&mut|_|t.clone()).0);let b=vs.len()as u32;vs.extend(v);let first=is.len()as u32;is.extend(ix.iter().map(|x|x+b));pecas.push(Peca{first,count:ix.len()as u32,mat:mats.len()as u32-1,pass:Pass::Opaque,grupo:0,luz:Luz::Nada,vista:if achou{Vista::Sempre}else{Vista::Fora},cast:false,pintura:false});let _=TextureFormat::Rgba8Unorm;}}
 // uma copia do material de pintura por cor do transito
 let mut cores=vec![];for t in tintas{let nova=std::fs::read(t).ok().and_then(|b|imagem(d,q,&b,&mut total));let mut c=mats.clone();if let Some(nova)=nova{for(i,mid)in &pint{let src=&k.materials[*mid as usize];let det=src.textures.iter().find(|t|t.name.game_text()=="txDetail").map(|t|t.texture.game_text().to_lowercase());
   c[*i]=material(d,q,&ml,src,&white,&flat,None,true,&mut|nm|if Some(nm)==det.as_deref(){Some(nova.clone())}else{pega(nm,&mut tex,&mut total)}).0}}cores.push(c)}
 use wgpu::util::DeviceExt;if is.is_empty(){return Err(std::io::Error::other("modelo vazio"))}
 let geo=Geo{v:d.create_buffer_init(&wgpu::util::BufferInitDescriptor{label:None,contents:bytemuck::cast_slice(&vs),usage:wgpu::BufferUsages::VERTEX}),i:d.create_buffer_init(&wgpu::util::BufferInitDescriptor{label:None,contents:bytemuck::cast_slice(&is),usage:wgpu::BufferUsages::INDEX})};
 q.submit([]);let _=d.poll(wgpu::PollType::wait_indefinitely());
 pecas.sort_by_key(|p|(p.pass,p.mat));Ok(Modelo{geo,pecas,mats,raio,lim,base,tintas:cores})}
/// um carro na cena, neste quadro. `g`: matriz de cada grupo no mundo; `acesas`: brilho por luz
pub struct Carro<'a>{pub m:&'a Modelo,pub cor:Option<usize>,pub g:[Mat4;10],pub acesas:[f32;5],pub dentro:bool,pub sombra:bool}

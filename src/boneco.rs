//! Boneco de teste de colisao sentado no banco do motorista. O modelo (assets/boneco.*) foi feito para este jogo; a origem fica no centro da cabeca.
use crate::scene::*; use glam::*; use rustyac_content::kn5::*;
static MALHA:&[u8]=include_bytes!("../assets/boneco.bin");
/// cabeca e corpo na versao pedida (0 perto, 1 medio, 2 longe)
pub fn malhas(nivel:usize)->Vec<(Vec<Vtx>,Vec<u32>)>{let mut o=0;let mut r=vec![];let n=|o:usize|u32::from_le_bytes(MALHA[o..o+4].try_into().unwrap())as usize;
 for k in 0..6{let(v,i)=(n(o),n(o+4));o+=8;let(a,b)=(o+v*28,o+v*28+i*4);if k/2==nivel{r.push((bytemuck::pod_collect_to_vec(&MALHA[o..a]),bytemuck::pod_collect_to_vec(&MALHA[a..b])))}o=b}r}
pub fn textura(n:&str,perto:bool)->Option<&'static [u8]>{Some(match n{"cor" if perto=>include_bytes!("../assets/boneco_cor.jpg"),"cor"=>include_bytes!("../assets/boneco_cor_p.jpg"),"rel"=>include_bytes!("../assets/boneco_rel.png"),"mapa"=>include_bytes!("../assets/boneco_mapa.png"),_=>return None})}
pub fn material(perto:bool)->Material{let p=|n:&str,v:f32|ShaderProperty{name:n.into(),value:v,value2:[0.;2],value3:[0.;3],value4:[0.;4]};let t=|n:&str,x:&str|TextureMapping{name:n.into(),slot:0,texture:x.into()};
 let mut tx=vec![t("txDiffuse","cor")];if perto{tx.push(t("txNormal","rel"));tx.push(t("txMaps","mapa"))}
 Material{name:"boneco".into(),shader:"ksPerPixelMultiMap".into(),alpha_blend_mode:0,alpha_tested:false,depth_mode:0,textures:tx,properties:vec![p("ksDiffuse",0.26),p("ksAmbient",0.26),p("ksSpecular",if perto{0.45}else{0.12}),p("ksSpecularEXP",if perto{110.}else{20.}),p("fresnelC",if perto{0.04}else{0.}),p("fresnelEXP",4.),p("fresnelMaxLevel",if perto{0.35}else{0.})]}}
/// tira o motorista desenhado junto do interior; devolve o que sobra e onde estava a cabeca
pub fn tira(v:&[Vtx],ix:&[u32])->(Vec<u32>,Option<Vec3>){let mut pai:Vec<u32>=(0..v.len()as u32).collect();fn raiz(p:&mut[u32],mut a:u32)->u32{while p[a as usize]!=a{p[a as usize]=p[p[a as usize]as usize];a=p[a as usize]}a}
 let mut por=std::collections::HashMap::new();for(i,x)in v.iter().enumerate(){let q=x.p.map(|c|(c*2000.).round()as i32);let j=*por.entry(q).or_insert(i as u32);let(a,b)=(raiz(&mut pai,i as u32),raiz(&mut pai,j));pai[a as usize]=b}
 for t in ix.chunks_exact(3){for w in[1,2]{let(a,b)=(raiz(&mut pai,t[0]),raiz(&mut pai,t[w]));pai[a as usize]=b}}
 let mut cx:std::collections::HashMap<u32,(Vec3,Vec3)>=Default::default();for i in 0..v.len(){let r=raiz(&mut pai,i as u32);let p=Vec3::from(v[i].p);let e=cx.entry(r).or_insert((p,p));e.0=e.0.min(p);e.1=e.1.max(p)}
 let topo=cx.values().map(|c|c.1.y).fold(0f32,f32::max);let cab=cx.values().filter(|c|{let s=c.1-c.0;let m=(c.0+c.1)*0.5;(0.11..0.19).contains(&s.x)&&(0.17..0.30).contains(&s.y)&&(0.13..0.25).contains(&s.z)&&m.x>0.15&&c.1.y>topo-0.45}).max_by(|a,b|a.1.y.total_cmp(&b.1.y)).copied();
 let Some(h)=cab else{return(ix.to_vec(),None)};let c=(h.0+h.1)*0.5;let fora:std::collections::HashSet<u32>=cx.iter().filter(|(_,b)|(b.0.x>c.x-0.32&&b.1.x<c.x+0.32&&b.0.z>c.z-0.17&&b.1.z<c.z+0.34&&b.1.y<h.1.y+0.08&&b.0.y>h.0.y-0.62)||{ /* antebracos e maos no volante */ let(m,t)=((b.0+b.1)*0.5-c,b.1-b.0);(0.12..0.26).contains(&m.x.abs())&&m.z>0.1&&b.1.z<c.z+0.66&&m.y<0.&&m.y>-0.6&&t.x<0.14&&t.y>0.05&&t.y<0.2}).map(|x|*x.0).collect();
 (ix.chunks_exact(3).filter(|t|!fora.contains(&raiz(&mut pai,t[0]))).flatten().copied().collect(),Some(c))}

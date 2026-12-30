//! Le do mapa (extension/ext_config.ini) os postes, as janelas acesas e os semaforos.
use glam::*; use std::{collections::HashMap,path::Path};
#[derive(Clone,Copy,Default)] pub struct Luz{pub p:Vec3,pub d:Vec3,pub cos:f32,pub nit:f32,pub r:f32,pub c:Vec3,pub tunel:bool}
#[derive(Clone)] pub enum Entra{Sol,Hora,Ciclo(f32),Onda(f32,f32,f32,f32),Noite}
#[derive(Clone)] pub struct Cond{pub e:Entra,pub lut:Vec<(f32,f32)>}
pub struct Ajuste{pub mats:Vec<String>,pub canal:usize,pub cor:Vec3,pub cond:String}
#[derive(Default)] pub struct Conf{pub luzes:Vec<Luz>,pub cond:HashMap<String,Cond>,pub aj:Vec<Ajuste>,pub emis:Vec<(Vec<String>,String)>}
fn nums(s:&str)->Vec<f32>{s.split(|c:char|!(c.is_ascii_digit()||c=='.'||c=='-'||c=='e')).filter_map(|x|x.parse().ok()).collect()}
/// '?' vale qualquer trecho
pub fn casa(p:&str,s:&str)->bool{match p.split_once('?'){None=>p==s,Some((a,b))=>s.strip_prefix(a).is_some_and(|r|b.is_empty()||(0..=r.len()).any(|i|r.is_char_boundary(i)&&casa(b,&r[i..])))}}
pub fn noite(alt:f32)->f32{let t=((0.10-alt)/0.16).clamp(0.,1.);t*t*(3.-2.*t)}
impl Cond{pub fn val(&self,seg:f32,alt:f32)->f32{let n=noite(alt);let x=match self.e{Entra::Sol=>90.-alt.asin().to_degrees(),Entra::Hora=>seg.rem_euclid(86400.),Entra::Ciclo(p)=>seg.rem_euclid(p),Entra::Onda(a,b,w,f)=>return n*(a+b*(seg*w+f).sin()),Entra::Noite=>return n};
  if self.lut.is_empty(){return x} let l=&self.lut; if x<=l[0].0{return l[0].1} for w in l.windows(2){if x<=w[1].0{return w[0].1+(w[1].1-w[0].1)*(x-w[0].0)/(w[1].0-w[0].0).max(1e-6)}} l[l.len()-1].1}}
pub fn ler(p:&Path)->Conf{let mut o=Conf::default();o.cond.insert("NIGHT_SMOOTH".into(),Cond{e:Entra::Noite,lut:vec![]});let Ok(b)=std::fs::read(p)else{return o};let t=String::from_utf8_lossy(&b);
 let mut sec=String::new();let mut kv:Vec<(String,String)>=vec![];let mut fecha=|sec:&str,kv:&mut Vec<(String,String)>|{let g=|k:&str|kv.iter().find(|x|x.0==k).map(|x|x.1.as_str()).unwrap_or("");let lista=|s:&str|s.split(',').map(|x|x.trim().to_string()).filter(|x|!x.is_empty()).collect::<Vec<_>>();
  if sec.starts_with("LIGHT_SERIES")||sec.starts_with("LIGHT_."){let c=nums(g("COLOR"));let c=if c.len()>3{vec3(c[0],c[1],c[2])*c[3]}else if c.len()==3{vec3(c[0],c[1],c[2])}else{Vec3::ONE};let d=nums(g("DIRECTION"));let d=if d.len()==3{vec3(d[0],d[1],d[2]).normalize_or(Vec3::NEG_Y)}else{Vec3::NEG_Y};
   let sp=g("SPOT").parse::<f32>().unwrap_or(180.);let r=g("RANGE").parse().unwrap_or(15.);let sh:f32=g("SPOT_SHARPNESS").parse().unwrap_or(0.2);let tunel=g("CONDITION")=="TUNEL_LUZ";
   for(k,v)in kv.iter(){if k.starts_with("POSITION"){let n=nums(v);if n.len()==3{o.luzes.push(Luz{p:vec3(n[0],n[1],n[2]),d,cos:(sp.min(179.)*0.5).to_radians().cos(),nit:sh,r,c,tunel})}}}}
  else if sec.starts_with("CONDITION"){let i=g("INPUT").trim_matches('\'').to_string();let n=nums(&i);let e=if i=="SUN"{Entra::Sol}else if i=="TIME"{Entra::Hora}else if i.contains("sin("){Entra::Onda(n.first().copied().unwrap_or(0.5),n.get(1).copied().unwrap_or(0.5),n.get(2).copied().unwrap_or(1.),n.get(3).copied().unwrap_or(0.))}else if i.contains("floor"){Entra::Ciclo(if n.is_empty(){1.}else{n[0].abs()})}else{Entra::Noite};
   let lut=g("LUT").trim_matches(|c|c=='('||c==')').split('|').filter_map(|p|p.split_once('=').and_then(|(a,b)|Some((a.trim().parse().ok()?,b.trim().parse().ok()?)))).collect();o.cond.insert(g("NAME").into(),Cond{e,lut});}
  else if sec.starts_with("MATERIAL_ADJ"){for i in 0..6{let k=g(&format!("KEY_{i}"));if let Some(ch)=k.strip_prefix("ksEmissive"){let v=nums(g(&format!("VALUE_{i}")));if v.len()>=3{let m=v.get(3).copied().unwrap_or(1.);o.aj.push(Ajuste{mats:lista(g("MATERIALS")),canal:ch.parse().unwrap_or(0),cor:vec3(v[0],v[1],v[2])*m,cond:g("CONDITION").into()})}}}}
  else if sec.starts_with("SHADER_REP"){for i in 0..6{if g(&format!("RESOURCE_{i}"))=="txEmissive"{o.emis.push((lista(g("MATERIALS")),g(&format!("RESOURCE_TEXTURE_{i}")).to_lowercase()))}}}
  kv.clear()};
 for l in t.lines(){let l=l.split(';').next().unwrap().trim();if let Some(s)=l.strip_prefix('['){fecha(&sec,&mut kv);sec=s.split(']').next().unwrap().into()}else if let Some((k,v))=l.split_once('='){kv.push((k.trim().into(),v.trim().into()))}}fecha(&sec,&mut kv);o}

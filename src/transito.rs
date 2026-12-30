//! O transito do mapa: o motor em Lua do proprio mod, lido da copia do jogador, rodando numa linha so dele.
use crate::fisica::*; use glam::*; use mlua::{Function,Lua,Table}; use std::{path::{Path,PathBuf},sync::{atomic::*,Arc,Mutex},time::{Duration,Instant}};
#[derive(Clone,Copy,Default)] pub struct CarroT{pub id:u32,pub ger:u32,pub modelo:u8,pub p:Vec3,pub d:Vec3,pub rol:f32,pub v:f32,pub odo:f32,pub seta:i8,pub freia:bool,pub solto:bool}
#[derive(Clone,Default)] pub struct Tipo{pub id:String,pub lods:Vec<String>,pub tintas:Vec<String>,pub pesos:Vec<f32>,pub comp:f32,pub larg:f32,pub alt:f32,pub off:f32,pub raio:f32,pub classe:u8}
#[derive(Clone,Default)] pub struct Radar{pub limite:i32,pub dist:f32}
#[derive(Clone,Default)] pub struct Multa{pub kmh:i32,pub limite:i32,pub valor:f32,pub infracao:String}
#[derive(Default)] pub struct Rua{pub quadro:Mutex<(Option<Instant>,Vec<CarroT>)>,pub tipos:Mutex<Vec<Tipo>>,pub radar:Mutex<Option<Radar>>,pub multas:Mutex<Vec<Multa>>,pub erro:Mutex<Option<String>>,pub hora:AtomicU32,pub gasto:AtomicU32}
struct Solto{i:u32,b:usize,c:Vec2,y:f32,a:f32,v:Vec2,w:f32,t:f32,off:f32,meio:Vec2}
pub const NIVEIS:[(f32,f32);6]=[(0.,400.),(30.,320.),(60.,210.),(125.,105.),(200.,60.),(240.,45.)];
const AJUDA:&str=r#"
local Motor,modelos=require('motor'),require('dados_modelos') local f=assert(io.open(PASTA..'/dados/malha.bin','rb')) local s=f:read('*a') f:close()
local m=Motor.novo(Motor.ler(s),modelos,{n=600,semente=SEMENTE}) local ok,R=pcall(require,'sp_radares_nucleo') local st=ok and R.novo(require('sp_radares_dados'),{pesado=false,tolerancia=true})
local H={m=m,modelos=modelos}
function H.pega() local t,n={},0 for i=1,m.N do if m.ativo[i]==1 then t[n+1],t[n+2],t[n+3],t[n+4],t[n+5],t[n+6],t[n+7],t[n+8],t[n+9],t[n+10],t[n+11],t[n+12],t[n+13],t[n+14]=i,m.ger[i],m.modelo[i],m.x[i],m.y[i],m.z[i],m.dx[i],m.dy[i],m.dz[i],m.rol[i],m.v[i],m.odo[i],m.seta[i],m.freia[i] n=n+14 end end return t end
function H.radar(x,y,z,dt,k) if not st then return end local e=st:passo('eu',x,y,z,dt,k) if e and e.infracao then return e.kmh,e.limite,e.valor or 0,e.infracao end end
function H.prox(x,y,z,dx,dz) if not st then return end local p=st:proximo(x,y,z,dx,dz,450) if p then return p.limite,p.dist end end
return H"#;
pub struct Opc{pub nivel:usize,pub hora:f32}
pub fn comeca(pasta:PathBuf,o:Opc,mesa:Arc<Mesa>,rua:Arc<Rua>)->std::thread::JoinHandle<()>{std::thread::Builder::new().name("transito".into()).stack_size(16<<20).spawn(move||if let Err(e)=roda(&pasta,o,&mesa,&rua){*rua.erro.lock().unwrap()=Some(e.to_string());rua.quadro.lock().unwrap().1.clear();mesa.alvos.lock().unwrap().clear()}).unwrap()}
fn roda(pasta:&Path,o:Opc,mesa:&Mesa,rua:&Rua)->mlua::Result<()>{
 let lua=unsafe{Lua::unsafe_new()};let g=lua.globals();let ps=pasta.to_string_lossy().to_string();g.get::<Table>("package")?.set("path",format!("{ps}/?.lua"))?;g.set("PASTA",ps)?;
 g.set("SEMENTE",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7,|d|d.as_secs()%100000))?;
 let _=lua.load(if cfg!(target_os="macos")||std::env::var_os("SP_SEMJIT").is_some(){"jit.off()"}else{"pcall(function() jit.opt.start('maxtrace=8000','maxmcode=16384') end)"}).exec();let h:Table=lua.load(AJUDA).set_name("ajuda").eval()?;let m:Table=h.get("m")?;let mods:Table=h.get("modelos")?;
 let mut tipos=vec![];for t in mods.sequence_values::<Table>(){let t=t?;let f=|k:&str|t.get::<f32>(k).unwrap_or(0.);let l=|k:&str|t.get::<Vec<String>>(k).unwrap_or_default();tipos.push(Tipo{id:t.get("id")?,lods:l("lods"),tintas:l("tintas"),pesos:t.get("pesos_cores").unwrap_or_default(),comp:f("comp"),larg:f("larg"),alt:f("alt"),off:(f("frente")-f("tras"))/2.,raio:f("raio"),classe:f("tipo")as u8})}
 *rua.tipos.lock().unwrap()=tipos.clone();
 let fun=|n:&str|m.get::<Function>(n);let(passo,camera,jogador,ajusta,povoa,limpa,bate,mv,solto,recolhe,encosta,tira,longe)=(fun("passo")?,fun("camera")?,fun("jogador")?,fun("ajusta")?,fun("povoa")?,fun("limpa")?,fun("bate")?,fun("move")?,fun("solto")?,fun("recolhe")?,fun("encosta")?,fun("tira")?,fun("longe")?);
 let(pega,radar,prox)=(h.get::<Function>("pega")?,h.get::<Function>("radar")?,h.get::<Function>("prox")?);
 let(alvo,espaco)=NIVEIS[o.nivel.min(5)];let a=lua.create_table()?;for(k,v)in[("alvo",alvo),("espaco",espaco),("nervoso",0.3),("ritmo",1.),("chuva",0.)]{a.set(k,v)?}ajusta.call::<()>(a)?;
 let mut soltos:Vec<Solto>=vec![];let mut ant:Option<Vec3>=None;let mut t=0f64;let mut prev=Instant::now();let mut tr=0.;let mut lista:Vec<CarroT>=vec![];
 while !mesa.fim.load(Ordering::Relaxed){let ini=Instant::now();let dt=(ini-prev).as_secs_f32().min(0.1);prev=ini;
  let Some((_,_,ft))=*mesa.fotos.lock().unwrap()else{std::thread::sleep(Duration::from_millis(20));continue};if mesa.ped.lock().unwrap().pausa{std::thread::sleep(Duration::from_millis(16));continue}
  let p=ft.corpo.w_axis.truncate();let f=ft.corpo.z_axis;let hv=vec2(f.x,f.z).normalize_or(Vec2::Y);let novo=ant.is_none_or(|a|(a-p).length()>ft.kmh/3.6*dt*3.+40.);ant=Some(p);
  camera.call::<()>((p.x,p.y+1.2,p.z,hv.x,hv.y,false,hv.x,hv.y))?;jogador.call::<()>((p.x,p.y-0.5,p.z,hv.x,hv.y,ft.vel.x,ft.vel.z,2.2,0.92))?;
  if alvo>0.{if novo{for s in soltos.drain(..){recolhe.call::<()>(s.b)?}limpa.call::<()>(())?;povoa.call::<()>(())?}
   passo.call::<()>((dt,o.hora as f64*3600.+t,1.))?;t+=dt as f64;
   let v:Vec<f32>=pega.call::<Table>(())?.sequence_values::<f32>().collect::<mlua::Result<_>>()?;lista.clear();
   for c in v.chunks_exact(14){lista.push(CarroT{id:c[0]as u32,ger:c[1]as u32,modelo:c[2]as u8-1,p:vec3(c[3],c[4],c[5]),d:vec3(c[6],c[7],c[8]),rol:c[9],v:c[10],odo:c[11],seta:c[12]as i8,freia:c[13]>0.,solto:false})}
   // carros batidos deixam de obedecer o transito e deslizam ate parar
   for q in std::mem::take(&mut *mesa.toques.lock().unwrap()){if let Some(s)=soltos.iter_mut().find(|s|s.i==q.id){s.v+=q.dv;s.w+=q.dw;s.t=0.;continue}if q.forca<0.7||soltos.len()>=12{continue}
     if let Some(c)=lista.iter().find(|c|c.id==q.id){let tp=&tipos[c.modelo as usize];let Some(b)=(1..=12).find(|b|soltos.iter().all(|s|s.b!=*b))else{continue};bate.call::<()>(c.id)?;let h=vec2(c.d.x,c.d.z).normalize_or(Vec2::Y);soltos.push(Solto{i:c.id,b,c:c.p.xz()+h*tp.off,y:c.p.y,a:h.x.atan2(h.y),v:h*c.v+q.dv,w:q.dw,t:0.,off:tp.off,meio:vec2(tp.larg/2.,tp.comp/2.)})}}
   let mut k=0;while k<soltos.len(){let s=&mut soltos[k];let Some(c)=lista.iter_mut().find(|c|c.id==s.i)else{recolhe.call::<()>(s.b)?;soltos.swap_remove(k);continue};
     let h=vec2(s.a.sin(),s.a.cos());let l=vec2(h.y,-h.x);let(vf,vl)=(s.v.dot(h),s.v.dot(l));let fr=|v:f32,a:f32|v-v.clamp(-a*dt,a*dt);let gira=s.w.abs()>0.6;s.v=h*fr(vf,if gira{6.}else{4.5})+l*fr(vl,8.);s.w=fr(s.w,3.2);s.c+=s.v*dt;s.a+=s.w*dt;s.t=if s.v.length()<0.4&&s.w.abs()<0.1{s.t+dt}else{0.};
     let h=vec2(s.a.sin(),s.a.cos());let q=s.c-h*s.off;c.p=vec3(q.x,s.y,q.y);c.d=vec3(h.x,0.,h.y);c.v=s.v.dot(h);c.solto=true;c.seta=2;c.freia=true;c.rol=0.;mv.call::<()>((s.i,q.x,s.y,q.y,h.x,0.,h.y,s.v.length()))?;solto.call::<()>((s.b,s.c.x,s.y,s.c.y,h.x,h.y,s.v.x,s.v.y,s.meio.y,s.meio.x))?;
     if s.t>2.5{if encosta.call::<bool>((s.i,q.x,s.y,q.y,h.x,h.y))?||s.t>14.&&longe.call::<bool>(s.i)?{if s.t>14.{let _=tira.call::<()>(s.i);}recolhe.call::<()>(s.b)?;soltos.swap_remove(k);continue}}k+=1}
   {let mut al=mesa.alvos.lock().unwrap();al.clear();for c in &lista{if (c.p-p).length_squared()<3600.{let tp=&tipos[c.modelo as usize];let h=vec2(c.d.x,c.d.z).normalize_or(Vec2::Y);let s=soltos.iter().find(|s|s.i==c.id);let q=c.p.xz()+h*tp.off;
     al.push(Alvo{id:c.id,c:vec3(q.x,c.p.y+0.6,q.y),h,v:s.map_or(h*c.v,|s|s.v),w:s.map_or(0.,|s|s.w),meio:vec2(tp.larg/2.,tp.comp/2.),alto:tp.alt,massa:match tp.classe{2=>240.,3=>11000.,4=>6500.,5=>2300.,_=>1250.}})}}}
   *rua.quadro.lock().unwrap()=(Some(ini),lista.clone())}
  if let Some((k,l,v,i))=radar.call::<(Option<f32>,Option<f32>,Option<f32>,Option<String>)>((p.x,p.y-0.5,p.z,dt,ft.kmh)).map(|(a,b,c,d)|a.zip(b).zip(c).zip(d).map(|(((a,b),c),d)|(a,b,c,d)))?{rua.multas.lock().unwrap().push(Multa{kmh:k as i32,limite:l as i32,valor:v,infracao:i})}
  tr-=dt;if tr<0.{tr=0.12;*rua.radar.lock().unwrap()=prox.call::<(Option<f32>,Option<f32>)>((p.x,p.y-0.5,p.z,hv.x,hv.y)).ok().and_then(|(a,b)|a.zip(b)).map(|(a,b)|Radar{limite:a as i32,dist:b})}
  let us=ini.elapsed().as_micros()as u32;let g0=rua.gasto.load(Ordering::Relaxed);rua.gasto.store((g0*15+us)/16,Ordering::Relaxed);if us<16000{std::thread::sleep(Duration::from_micros(16000-us as u64))}}
 Ok(())}

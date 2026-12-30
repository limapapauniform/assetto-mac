//! A fisica do Assetto Corsa (rustyAC) numa linha propria, a 333 passos por segundo.
use glam::*; use rustyac_game::{input::{ini::ControlsIni,pad::*,Extra},input_file::SimSetup,sim::*,view::CarView}; use rustyac_physics::vecmath::Vec3f; use rustyac_physics::car::*;
use std::{path::{Path,PathBuf},sync::{atomic::*,Arc,Mutex},time::{Duration,Instant}};
/// o que o jogador pede
#[derive(Clone,Copy,Default)] pub struct Pedido{pub pad:PadState,pub tecla:Option<(f32,f32,f32)>,pub sobe:bool,pub desce:bool,pub mao:bool,pub auto:bool,pub vai:Option<(Vec3,Vec3)>,pub pausa:bool,pub facil:bool}
/// o que a direcao facil precisa saber do carro: velocidade para a frente, angulo de derrapagem, patinada, marcha, esterco maximo e entre-eixos
#[derive(Clone,Copy,Default,Debug)] pub struct Guia{pub v:f32,pub beta:f32,pub patina:f32,pub marcha:i32,pub trava:f32,pub eixos:f32}
/// o que a fisica devolve a cada passo
#[derive(Clone,Copy,Default)] pub struct Foto{pub corpo:Mat4,pub roda:[Mat4;4],pub cubo:[Mat4;4],pub kmh:f32,pub giro:f32,pub giro_max:f32,pub marcha:i32,pub gas:f32,pub freio:f32,pub volante:f32,pub g:Vec3,pub desliza:[f32;4],pub abs:bool,pub tc:bool,pub vel:Vec3,pub curso:[f32;4],pub carga:[f32;4],pub zebra:f32,pub tranco:[f32;2],pub ang:[f32;4],pub pancada:f32,pub pancadas:u32,pub lado:f32,pub fora:[u8;4],pub passos:u64}
/// um carro do transito que pode ser atingido
#[derive(Clone,Copy,Default)] pub struct Alvo{pub id:u32,pub c:Vec3,pub h:Vec2,pub v:Vec2,pub w:f32,pub meio:Vec2,pub alto:f32,pub massa:f32}
#[derive(Clone,Copy)] pub struct Toque{pub id:u32,pub dv:Vec2,pub dw:f32,pub forca:f32}
#[derive(Default)] pub struct Mesa{pub ped:Mutex<Pedido>,pub fotos:Mutex<Option<(Instant,Foto,Foto)>>,pub alvos:Mutex<Vec<Alvo>>,pub toques:Mutex<Vec<Toque>>,pub fim:AtomicBool,pub erro:Mutex<Option<String>>,pub folga:AtomicU32,pub guia:Mutex<Guia>}
struct Volante{m:Arc<Mesa>,joy:JoypadCarControl,ex:Extra,vib:Arc<Mutex<VibrationDef>>,st:f32,t:(f32,f32),re:f32,troca:f32}
impl DriverSource for Volante{
 fn acquire(&mut self,c:&mut CarControls,dt:f32,i:&CarControlsInput){let p=*self.m.ped.lock().unwrap();if p.facil{return self.facil(c,dt,&p)}
  if let Some((g,b,s))=p.tecla{let alvo=s*self.joy.max_steer(i)*(1./(1.+i.speed*0.022));let r=if s==0.||alvo*self.st<0.{3.2}else{1.5};self.st+=(alvo-self.st).clamp(-r*dt,r*dt);self.t.0+=(g-self.t.0).clamp(-6.*dt,3.5*dt);self.t.1+=(b-self.t.1).clamp(-8.*dt,3.5*dt);
   c.steer=self.st;c.gas=self.t.0;c.brake=self.t.1;c.clutch=1.}
  else{self.joy.acquire_controls(&p.pad,c,&mut self.ex,i,&|_|false);self.st=c.steer}
  c.gear_up=p.sobe;c.gear_dn=p.desce;c.hand_brake=p.mao as u8 as f32}
 fn set_vibrations(&mut self,v:&VibrationDef){*self.vib.lock().unwrap()=*v}}
/// esterco (rad) que usa toda a aderencia nesta velocidade, com uma folga
fn esterco(g:&Guia)->f32{let v=g.v.abs().max(1.);(g.eixos*15.5/(v*v)+0.035).min(g.trava)}
impl Volante{
 /// direcao de jogo de acao: esterco conforme a velocidade, contraesterco sozinho, sem patinar, e o freio vira re com o carro parado
 fn facil(&mut self,c:&mut CarControls,dt:f32,p:&Pedido){let g=*self.m.guia.lock().unwrap();
  let(mut gas,mut freio,lado,tecla)=match p.tecla{Some((a,b,s))=>(a,b,s,true),None=>{let x=p.pad.thumb_lx as f32/32767.;let x=((x.abs()-0.08)/0.90).clamp(0.,1.)*x.signum();(p.pad.right_trigger as f32/255.,p.pad.left_trigger as f32/255.,x.abs().powf(1.45)*x.signum(),false)}};
  c.gear_up=p.sobe;c.gear_dn=p.desce;self.troca-=dt;
  if p.auto{if g.marcha>=0&&g.v<0.8&&freio>0.25&&gas<0.1{self.re+=dt}else if g.marcha<0&&g.v> -0.8&&gas>0.1{self.re-=dt}else{self.re=0.}
   if self.re>0.12&&self.troca<=0.{c.gear_dn=true;self.troca=0.12}else if self.re< -0.06&&self.troca<=0.{c.gear_up=true;self.troca=0.12}}
  if g.marcha<0{std::mem::swap(&mut gas,&mut freio);gas*=0.7}
  if g.patina>0.08{gas*=(1.-(g.patina-0.08)*6.).clamp(0.,1.)}
  let alvo=lado*esterco(&g)/g.trava.max(0.1);let contra=if g.v>6.&&!p.mao&&g.beta.abs()>0.04{-(g.beta-0.04*g.beta.signum())*0.75/g.trava.max(0.1)}else{0.};
  let alvo=(alvo+contra).clamp(-1.,1.);let k=if tecla{if lado==0.{9.}else{5.5}}else{13.};self.st+=(alvo-self.st)*(1.-(-k*dt).exp());
  self.t.0+=(gas-self.t.0).clamp(-9.*dt,if tecla{4.*dt}else{12.*dt});self.t.1+=(freio-self.t.1).clamp(-12.*dt,if tecla{5.*dt}else{14.*dt});
  c.steer=self.st;c.gas=self.t.0;c.brake=self.t.1;c.clutch=1.;c.hand_brake=p.mao as u8 as f32}}
fn m(x:&[[f32;4];4])->Mat4{Mat4::from_cols_array_2d(x)} fn v3(v:Vec3)->Vec3f{Vec3f::new(v.x,v.y,v.z)} fn g3(v:Vec3f)->Vec3{vec3(v.x,v.y,v.z)}
/// arquivos do mapa e dos carros que so o CSP entende sao traduzidos para uma pasta nossa; o resto e atalho para o original
pub fn traduz(base:&Path,mapa:&Path)->std::io::Result<PathBuf>{let nome=mapa.file_name().unwrap();let t=base.join("traduzido").join(nome);let _=std::fs::remove_dir_all(&t);std::fs::create_dir_all(t.join("data"))?;
 for e in std::fs::read_dir(mapa)?{let e=e?;if e.file_name()!="data"{std::os::unix::fs::symlink(e.path(),t.join(e.file_name()))?}}
 for e in std::fs::read_dir(mapa.join("data"))?{let e=e?;let b=std::fs::read(e.path())?;let s=String::from_utf8_lossy(&b);std::fs::write(t.join("data").join(e.file_name()),if e.path().extension().is_some_and(|x|x=="ini"){s.lines().map(|l|match l.split_once("=extended-"){Some((k,_))=>format!("{k}=0"),None=>l.into()}).collect::<Vec<_>>().join("\r\n").into_bytes()}else{b})?}Ok(t)}
/// dados do carro sem as secoes do CSP. `forca`: multiplica o motor; `cola`: aderencia
pub fn traduz_carro(base:&Path,carro:&Path,preparo:bool)->std::io::Result<PathBuf>{let d=carro.join("data");if !d.is_dir(){return Ok(carro.join("data"))} let t=base.join("traduzido").join(format!("{}{}",carro.file_name().unwrap().to_string_lossy(),if preparo{"_preparado"}else{""}));let td=t.join("data");let _=std::fs::remove_dir_all(&t);std::fs::create_dir_all(&td)?;
 for e in std::fs::read_dir(carro)?{let e=e?;if e.file_name()!="data"&&e.file_name()!="data.acd"{std::os::unix::fs::symlink(e.path(),t.join(e.file_name()))?}}
 for e in std::fs::read_dir(&d)?{let e=e?;let b=std::fs::read(e.path())?;let nome=e.file_name().to_string_lossy().to_lowercase();if !nome.ends_with(".ini")&&nome!="power.lut"{std::fs::write(td.join(&nome),b)?;continue}
  let mut pula=false;let mut sec=String::new();let mut o=String::new();for l in b.iter().map(|x|if x.is_ascii(){*x as char}else{'?'}).collect::<String>().lines(){if l.trim_start().starts_with('['){sec=l.trim().into();pula=l.contains("EXPLICIT_INERTIA")}if pula{continue}let mut l=l.to_string();
   if preparo{let mul=|l:&str,k:f32|l.split_once('=').and_then(|(a,v)|v.split(';').next().unwrap().trim().parse::<f32>().ok().map(|v|format!("{a}={}",v*k)));
    if nome=="power.lut"{if let Some((a,v))=l.split_once('|'){if let Ok(v)=v.trim().parse::<f32>(){l=format!("{a}|{}",v*2.6)}}}
    if nome=="tyres.ini"&&["DY0=","DX0=","DX_REF=","DY_REF="].iter().any(|k|l.starts_with(k)){l=mul(&l,1.24).unwrap_or(l)}
    if nome=="suspensions.ini"&&["SPRING_RATE=","DAMP_BUMP=","DAMP_REBOUND=","DAMP_FAST_BUMP=","DAMP_FAST_REBOUND="].iter().any(|k|l.starts_with(k)){l=mul(&l,1.7).unwrap_or(l)}
    if nome=="brakes.ini"&&l.starts_with("MAX_TORQUE="){l=mul(&l,1.5).unwrap_or(l)}
    if nome=="drivetrain.ini"&&l.starts_with("TYPE=FWD")&&sec=="[TRACTION]"{l="TYPE=RWD".into()}}
   o.push_str(&l);o.push_str("\r\n")}std::fs::write(td.join(&nome),o)?}Ok(td)}
/// eixos separadores no plano: devolve normal (do alvo para mim), quanto entrou e o ponto
fn encosta(p:Vec2,h:Vec2,me:Vec2,a:&Alvo)->Option<(Vec2,f32,Vec2)>{let q=vec2(a.c.x,a.c.z);let d=p-q;let l=vec2(-h.y,h.x);let al=vec2(-a.h.y,a.h.x);let mut best=(f32::MAX,Vec2::ZERO);
 for n in[h,l,a.h,al]{let r=me.y*n.dot(h).abs()+me.x*n.dot(l).abs()+a.meio.y*n.dot(a.h).abs()+a.meio.x*n.dot(al).abs();let s=d.dot(n);let pen=r-s.abs();if pen<=0.{return None}if pen<best.0{best=(pen,if s<0.{-n}else{n})}}
 let(pen,n)=best;let(mut c,mut k)=(Vec2::ZERO,0.);for(sx,sy)in[(1.,1.),(1.,-1.),(-1.,1.),(-1.,-1.)]{let w=p+h*me.y*sy+l*me.x*sx;let r=w-q;if r.dot(a.h).abs()<=a.meio.y+0.05&&r.dot(al).abs()<=a.meio.x+0.05{c+=w;k+=1.}let w=q+a.h*a.meio.y*sy+al*a.meio.x*sx;let r=w-p;if r.dot(h).abs()<=me.y+0.05&&r.dot(l).abs()<=me.x+0.05{c+=w;k+=1.}}
 Some((n,pen,if k>0.{c/k}else{(p+q)*0.5}))}
pub struct Partida{pub carro:PathBuf,pub mapa:PathBuf,pub lugar:(Vec3,Vec3),pub auto:bool,pub meio:Vec3}
pub fn comeca(p:Partida,mesa:Arc<Mesa>)->std::thread::JoinHandle<()>{std::thread::Builder::new().name("fisica".into()).stack_size(64<<20).spawn(move||if let Err(e)=roda(p,&mesa){*mesa.erro.lock().unwrap()=Some(e)}).unwrap()}
/// angulo das rodas a partir do volante em graus
fn s_dir(g:f32,x:&Guia)->f32{(g/ESTERCO.with(|e|e.get())*x.trava).clamp(-x.trava,x.trava)}
thread_local!{static ESTERCO:std::cell::Cell<f32>=const{std::cell::Cell::new(450.)};static RAIO:std::cell::Cell<f32>=const{std::cell::Cell::new(0.31)}}
fn roda(p:Partida,mesa:&Arc<Mesa>)->Result<(),String>{
 let mut ini=ControlsIni::default();for(k,v)in[("STEER_THUMB","LEFT"),("RUMBLE_INTENSITY","0.8"),("STEER_SPEED","0.2"),("STEER_GAMMA","2"),("STEER_FILTER","0.7"),("STEER_DEADZONE","0.05"),("SPEED_SENSITIVITY","0.5")]{ini.set("X360",k,v)}
 let vib=Arc::new(Mutex::new(VibrationDef::default()));let vol=Volante{m:mesa.clone(),joy:JoypadCarControl::from_ini(&ini,false),ex:Default::default(),vib:vib.clone(),st:0.,t:(0.,0.),re:0.,troca:0.};
 let su=SimSetup{car:p.carro.to_string_lossy().into(),track:p.mapa.to_string_lossy().into(),spawn:"pit".into(),auto_shifter:p.auto,auto_clutch:true,..Default::default()};
 let facil=mesa.ped.lock().unwrap().facil;let mut su=su;su.env.mechanical_damage_rate=0.;if facil{su.env.dynamic_grip_level=1.18}
 {let i=|a:&str,s:&str,k:&str,d:f32|[p.carro.join(a),p.carro.join("data").join(a)].iter().find_map(|q|rustyac_physics::data::ini::IniReader::load(q).ok()?.get_string(s,k).split(';').next()?.trim().parse::<f32>().ok().filter(|x|*x!=0.)).unwrap_or(d);
  let t=(i("car.ini","CONTROLS","STEER_LOCK",450.)/i("car.ini","CONTROLS","STEER_RATIO",15.).abs()).to_radians().clamp(0.25,0.8);RAIO.with(|e|e.set(i("tyres.ini","REAR","RADIUS",0.31)));ESTERCO.with(|e|e.set(i("car.ini","CONTROLS","STEER_LOCK",450.)));*mesa.guia.lock().unwrap()=Guia{trava:t,eixos:i("suspensions.ini","BASIC","WHEELBASE",2.6).clamp(1.5,7.),..Default::default()};}
 let mut s=GameSim::new(su,Box::new(vol))?;let corpo=s.car.car.body;let todos:Vec<RigidBody>=s.car.car.own_bodies().into_iter().enumerate().map(|(i,id)|RigidBody{id,index:i as u32}).collect();let lugar=std::cell::Cell::new(p.lugar);
 let poe=|s:&mut GameSim,(q,d):(Vec3,Vec3)|{s.car.car.force_rotation(&v3(-d));s.car.car.force_position(&v3(q))};poe(&mut s,p.lugar);
 let massa=s.car.car.get_total_mass(true).max(300.);let iner=massa*(p.meio.x*p.meio.x+p.meio.z*p.meio.z)*4./12.;
 let mut ant=Foto::default();let mut prox=Instant::now();let mut pancadas=0u32;let mut pancada:f32;let mut lado=0f32;let mut vel_ant=Vec3::ZERO;let mut gasto=0f32;let mut auto=p.auto;let mut tr=[0f32;2];let mut calmo=1000u32; // passos sem batida logo depois de nascer
 while !mesa.fim.load(Ordering::Relaxed){let t0=Instant::now();if prox>t0{std::thread::sleep(prox-t0)}let agora=Instant::now();if agora>prox+Duration::from_millis(120){prox=agora}
  let ped=*mesa.ped.lock().unwrap();if ped.pausa{prox=agora+Duration::from_millis(8);continue}
  if let Some(v)=ped.vai{eprintln!("vai para {:.1?}",v.0);mesa.ped.lock().unwrap().vai=None;lugar.set(v);poe(&mut s,v);calmo=1000;vel_ant=Vec3::ZERO}
  if ped.auto!=auto{auto=ped.auto;s.car.car.auto_shifter.is_active=auto}
  s.step().map_err(|e|e.to_string())?;prox+=Duration::from_micros(3000);
  let v=CarView::capture(&s,0.);let c=m(&v.body);let pos=c.w_axis.truncate();if !pos.is_finite(){return Err("a física deste carro não fechou a conta".into())}
  if pos.y< -60.{eprintln!("caiu do mapa em {:.1?}, volta",ant.corpo.w_axis);poe(&mut s,lugar.get());continue}
  pancada=0.;let core=&mut s.car.car.core;let mut vl=g3(core.get_velocity(corpo));let f=c.z_axis.truncate();let h=vec2(f.x,f.z).normalize_or(Vec2::Y);
  // batida com o transito
  {let al=mesa.alvos.lock().unwrap();calmo=calmo.saturating_sub(1);for a in al.iter(){if calmo>0{break}if (a.c.y-pos.y).abs()>2.5{continue}let ctr=vec2(pos.x,pos.z);if (ctr-vec2(a.c.x,a.c.z)).length()>14.{continue}
    let Some((n,pen,pt))=encosta(ctr,h,vec2(p.meio.x,p.meio.z),a)else{continue};let mut w=g3(core.get_angular_velocity(corpo));let r1=pt-ctr;let r2=pt-vec2(a.c.x,a.c.z);
    // giro no plano: +y gira de z para x
    let vp1=vec2(vl.x+w.y*r1.y,vl.z-w.y*r1.x);let vp2=a.v+vec2(a.w*r2.y,-a.w*r2.x);let rel=vp1-vp2;let vn=rel.dot(n);let cr=|r:Vec2,n:Vec2|r.y*n.x-r.x*n.y;let i2=a.massa*(a.meio.x*a.meio.x+a.meio.y*a.meio.y)*4./12.;
    let kk=1./massa+1./a.massa+cr(r1,n).powi(2)/iner+cr(r2,n).powi(2)/i2;let quer=(if vn< -1.{-vn*0.15}else{0.}).max(((pen-0.02)*4.).clamp(0.,0.9));let j=(quer-vn).max(0.)/kk;if j<=0.{continue}
    let tg=rel-n*vn;let tl=tg.length();let jt=if tl>0.05{-(tg/tl)*(tl/kk).min(j*0.35)}else{Vec2::ZERO};let im=n*j+jt;
    vl.x+=im.x/massa;vl.z+=im.y/massa;w.y+=cr(r1,im)/iner;let(dv,dw)=(vec3(im.x,0.,im.y)/massa,cr(r1,im)/iner);
    // o tranco vale para o conjunto: chassi, tanque, cubos e rodas, senao a suspensao vira mola de catapulta
    for b in &todos{let q=g3(core.get_position(*b))-pos;let v0=g3(core.get_velocity(*b));core.set_velocity(*b,&v3(v0+dv+vec3(dw*q.z,0.,-dw*q.x)));let mut a=g3(core.get_angular_velocity(*b));a.y+=dw;core.set_angular_velocity(*b,&v3(a))}
    let fo=(-vn).max(0.);pancada=pancada.max(fo);if fo>0.4{lado=n.dot(vec2(-h.y,h.x)).clamp(-1.,1.)}mesa.toques.lock().unwrap().push(Toque{id:a.id,dv:-im/a.massa,dw:-cr(r2,im)/i2,forca:fo})}}
  // direcao facil: o giro do carro segue o esterco e ele nao escorrega de lado sem querer
  {let l=c.x_axis.truncate();let vf=vl.dot(f);let vs=vl.dot(l);let chao=v.wheel_load.iter().filter(|x|**x>150.).count();let mut g=mesa.guia.lock().unwrap();g.v=vf;g.beta=if vf>4.{(vs/vf).atan()}else{0.};g.marcha=v.gear-1;
   g.patina=if v.gas>0.05{(0..4).map(|i|(v.wheel_angular_speed[i].abs()*RAIO.with(|r|r.get())-vf.abs())/vf.abs().max(5.)).fold(0.,f32::max)}else{0.};
   if ped.facil&&chao>=3&&vf.abs()>2.5&&!ped.mao&&c.y_axis.y>0.7{let dt=0.003f32;let est=s_dir(v.steer_deg,&g);let lim=11.5/vf.abs();let quer=(-vf*est.tan()/g.eixos).clamp(-lim,lim);let quer=quer+if g.beta.abs()>0.05{(g.beta-0.05*g.beta.signum())*3.5}else{0.};let mut w=g3(core.get_angular_velocity(corpo));let k=1.-(-11.*dt).exp();w.y+=(quer-w.y)*k;core.set_angular_velocity(corpo,&v3(w));
    let dv=-l*vs*(1.-(-3.2*dt).exp());vl+=dv;for b in &todos{let v0=g3(core.get_velocity(*b));core.set_velocity(*b,&v3(v0+dv))}}}
  // muro, guia ou poste: perda de velocidade que freio nenhum explica
  let dv=(vl-vel_ant).length();if v.contacts>0&&dv>0.35{pancada=pancada.max(dv*3.);lado=-(v.acc_g[0]).clamp(-1.,1.)}vel_ant=vl;if pancada>0.8{pancadas=pancadas.wrapping_add(1)}
  let vb=*vib.lock().unwrap();let r=&v.render;
  for k in 0..2{let d=(0..2).map(|j|{let w=k+j*2;(r.suspension_travel[w]-ant.curso[w]).abs()}).fold(0.,f32::max)/0.003;tr[k]=(tr[k]*0.975).max((d-0.02).max(0.)*2.2).min(1.);if ant.passos<900{tr[k]=0.}}
  let ft=Foto{tranco:tr,corpo:c,roda:std::array::from_fn(|i|m(&v.tyre_matrix[i])),cubo:std::array::from_fn(|i|m(&v.hubs[i])),kmh:v.speed_kmh,giro:v.rpm,giro_max:v.rpm_limit,marcha:v.gear-1,gas:v.gas,freio:v.brake,volante:v.steer_deg,g:vec3(v.acc_g[0],v.acc_g[1],v.acc_g[2]),desliza:v.wheel_slip,abs:v.abs_in_action,tc:v.tc_in_action,vel:vl,curso:r.suspension_travel,carga:v.wheel_load,zebra:vb.curbs,ang:v.wheel_angular_speed,pancada:if pancada>0.8{pancada}else{ant.pancada},pancadas,lado,fora:std::array::from_fn(|i|{let n=v.surfaces[i];match n.as_str(){"GUIA"=>1,"CALCADA"=>2,"TERRA"=>3,"AGUA"=>4,_=>0}}),passos:v.steps};
  *mesa.fotos.lock().unwrap()=Some((prox,ant,ft));if ant.passos==0{ant=ft}else{ant=ft}
  gasto=gasto*0.99+t0.max(agora).elapsed().as_secs_f32()*0.01;mesa.folga.store((gasto*1e6)as u32,Ordering::Relaxed)}
 Ok(())}

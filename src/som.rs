//! Som: motor feito na hora a partir do giro e da carga, pneus, vento, batidas e o ronco do transito (arquivos do mapa).
use std::{path::Path,sync::{Arc,Mutex}};
#[derive(Clone,Default)] pub struct Voz{pub tipo:usize,pub vol:f32,pub tom:f32,pub pan:f32}
#[derive(Clone,Default)] pub struct Ouve{pub giro:f32,pub gas:f32,pub kmh:f32,pub desliza:f32,pub guia:f32,pub vozes:Vec<Voz>,pub toca:Vec<(usize,f32,f32)>,pub mudo:bool,pub dentro:bool,pub geral:f32}
pub const NOMES:[&str;8]=["ronco_carro","ronco_moto","ronco_pesado","batida_leve","batida_forte","raspa","aviso","multa"];
fn wav(p:&Path)->Vec<f32>{let Ok(b)=std::fs::read(p)else{return vec![0.;2]};let mut o=12;while o+8<b.len(){let n=u32::from_le_bytes(b[o+4..o+8].try_into().unwrap())as usize;if &b[o..o+4]==b"data"{return b[o+8..(o+8+n).min(b.len())].chunks_exact(2).map(|c|i16::from_le_bytes([c[0],c[1]])as f32/32768.).collect()}o+=8+n+(n&1)}vec![0.;2]}
pub struct Mixer{pub s:Arc<Mutex<Ouve>>,a:Vec<Vec<f32>>,taxa:f32,giro:f32,gas:f32,vel:f32,desl:f32,guia:f32,f:[f32;5],r:u32,lp:[f32;6],fila:Vec<(usize,f32,f32,f32)>,pos:[f32;8],pv:[f32;8],pp:[f32;8],pt:[f32;8],vg:f32}
impl Mixer{pub fn new(s:Arc<Mutex<Ouve>>,modo:&Path,radar:&Path,taxa:f32)->Self{let a=NOMES.iter().enumerate().map(|(i,n)|wav(&if i<6{modo}else{radar}.join(format!("{n}.wav")))).collect();Mixer{s,a,taxa,giro:900.,gas:0.,vel:0.,desl:0.,guia:0.,f:[0.;5],r:0x9E3779B9,lp:[0.;6],fila:vec![],pos:[0.;8],pv:[0.;8],pp:[0.;8],pt:[1.;8],vg:0.}}
 fn ruido(&mut self)->f32{self.r^=self.r<<13;self.r^=self.r>>17;self.r^=self.r<<5;self.r as f32/2147483648.-1.}
 pub fn enche(&mut self,o:&mut[f32],canais:usize){let q={let mut g=self.s.lock().unwrap();let q=g.clone();g.toca.clear();q};let dt=1./self.taxa;self.fila.extend(q.toca.iter().map(|t|(t.0,t.1,t.2,0.)));let alvo_v=if q.mudo{0.}else{q.geral};
  for f in o.chunks_exact_mut(canais){let k=dt*14.;self.giro+=(q.giro-self.giro)*k*1.6;self.gas+=(q.gas-self.gas)*k;self.vel+=(q.kmh-self.vel)*k;self.desl+=(q.desliza-self.desl)*k;self.guia+=(q.guia-self.guia)*k;self.vg+=(alvo_v-self.vg)*k*0.6;
   // quatro cilindros: duas explosoes por volta, com harmonicos que crescem com a carga
   let fr=self.giro/60.;let n=self.ruido();self.f[0]=(self.f[0]+fr*0.5*dt).fract();let w=self.f[0]*std::f32::consts::TAU;let g=self.gas;let mut e=0.;for(h,a)in[(1.,0.05),(2.,0.10),(3.,0.06),(4.,0.62),(6.,0.13),(8.,0.36),(10.,0.07),(12.,0.20),(16.,0.12),(20.,0.05)]{let hz=fr*0.5*h;if hz>5200.{break}e+=(w*h+h*0.9).sin()*a*if h>6.{0.35+0.9*g}else{1.}}
   e=(e*(1.1+1.7*g)).tanh()+n*0.05*(0.3+g)*(w*4.).sin().max(0.);let c=(if q.dentro{520.}else{1500.}+self.giro*0.32+g*1500.)*dt*6.28;self.lp[0]+=(e-self.lp[0])*c.min(0.9);self.lp[1]+=(self.lp[0]-self.lp[1])*c.min(0.9);let motor=self.lp[1]*(0.16+0.22*g+0.10*(self.giro/7000.).min(1.));
   let v=(self.vel/180.).min(1.4);self.lp[2]+=(n-self.lp[2])*(0.02+0.05*v);let vento=self.lp[2]*v*v*0.75;self.lp[3]+=(n-self.lp[3])*0.035;let rolo=self.lp[3]*(self.vel/120.).min(1.)*0.30;
   let ds=((self.desl-0.92)*2.2).clamp(0.,1.)*(self.vel/14.).min(1.);self.f[1]=(self.f[1]+(790.+170.*ds+n*60.)*dt).fract();self.f[2]=(self.f[2]+(1130.+90.*ds+n*70.)*dt).fract();let canto=((self.f[1]*6.283).sin()*0.6+(self.f[2]*6.283).sin()*0.35)*ds*ds*0.16+n*ds*0.03;
   self.f[3]=(self.f[3]+(self.vel/3.6/0.6).min(60.)*dt).fract();let guia=(1.-self.f[3]*3.).max(0.)*self.lp[3]*3.*self.guia*(self.vel/40.).min(1.);
   let m=motor+vento+rolo+canto+guia;let(mut l,mut r)=(m,m);
   for i in 0..8{let vz=q.vozes.get(i);let(av,ap,at)=vz.map_or((0.,self.pp[i],self.pt[i]),|z|(z.vol,z.pan,z.tom));self.pv[i]+=(av-self.pv[i])*dt*9.;self.pp[i]+=(ap-self.pp[i])*dt*12.;self.pt[i]+=(at-self.pt[i])*dt*8.;if self.pv[i]<0.0005{continue}let a=&self.a[vz.map_or(0,|z|z.tipo)];let p=self.pos[i]%a.len()as f32;let j=p as usize;let x=a[j]+(a[(j+1)%a.len()]-a[j])*p.fract();self.pos[i]=p+44100.*dt*self.pt[i];l+=x*self.pv[i]*(1.-self.pp[i]).min(1.);r+=x*self.pv[i]*(1.+self.pp[i]).min(1.)}
   for t in &mut self.fila{let a=&self.a[t.0];let p=t.3;let j=p as usize;if j+1<a.len(){let x=(a[j]+(a[j+1]-a[j])*p.fract())*t.1;l+=x*(1.-t.2).min(1.);r+=x*(1.+t.2).min(1.)}t.3+=44100.*dt}
   f[0]=(l*self.vg).tanh();if canais>1{f[1]=(r*self.vg).tanh();for x in &mut f[2..]{*x=0.}}}
  let a=&self.a;self.fila.retain(|t|(t.3 as usize)<a[t.0].len())}}
#[cfg(target_os="macos")] pub struct Saida(#[allow(dead_code)]cpal::Stream);
#[cfg(target_os="macos")] pub fn liga(s:Arc<Mutex<Ouve>>,modo:&Path,radar:&Path)->Option<Saida>{use cpal::traits::*;let d=cpal::default_host().default_output_device()?;let c=d.default_output_config().ok()?;let(t,n)=(c.sample_rate().0 as f32,c.channels()as usize);let mut m=Mixer::new(s,modo,radar,t);let st=d.build_output_stream(&c.config(),move|o:&mut[f32],_:&_|m.enche(o,n),|e|eprintln!("som: {e}"),None).ok()?;st.play().ok()?;Some(Saida(st))}
#[cfg(not(target_os="macos"))] pub struct Saida; #[cfg(not(target_os="macos"))] pub fn liga(_:Arc<Mutex<Ouve>>,_:&Path,_:&Path)->Option<Saida>{None}

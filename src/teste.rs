//! SP Teste: percorre a rota do mapa, mede os fps e testa o DualSense.
//! Nao e a fisica do Assetto: a velocidade e a vibracao aqui sao simuladas.
use ds5_native::{haptics::{from_fn,Voice},protocol::{Buttons,TriggerEffect},Controller,Hub,HubEvent,Trigger};
use glam::*; use std::{path::PathBuf,sync::Arc,time::Instant}; use wgpu::*;
use winit::{application::ApplicationHandler,event::*,event_loop::*,keyboard::{KeyCode,PhysicalKey},window::*};
const PISTA:&str="content/tracks/sp_marginal_pinheiros";
fn achar()->Option<PathBuf>{let ok=|p:PathBuf|[p.clone(),p.join(PISTA),p.join("sp_marginal_pinheiros")].into_iter().find(|p|p.join("models.ini").exists());
 if let Some(a)=std::env::args().nth(1){return ok(a.into())}
 let h=PathBuf::from(std::env::var_os("HOME")?); if let Some(p)=ok(h.join("Downloads/SaoPaulo_Shutoko_Paulista_v1.1.1")).or_else(||ok(h.join("Downloads"))){return Some(p)}
 let o=std::process::Command::new("osascript").args(["-e","POSIX path of (choose folder with prompt \"Escolha a pasta do mapa de São Paulo, já descompactada:\")"]).output().ok()?;
 ok(String::from_utf8_lossy(&o.stdout).trim().into())}
fn aviso(t:&str){println!("{t}");if cfg!(target_os="macos")&&std::env::var_os("SP_MEDIR").is_none(){let t=t.replace('\\'," ").replace('"',"'");let _=std::process::Command::new("osascript").args(["-e",&format!("display dialog \"{t}\" buttons {{\"OK\"}} default button 1 with title \"SP Teste\"")]).status();}}
struct Rota(Vec<Vec3>);
impl Rota{fn ler(p:&std::path::Path)->Option<Self>{let b=std::fs::read(p.join("ai/fast_lane.ai")).ok()?;let n=u32::from_le_bytes(b.get(4..8)?.try_into().ok()?)as usize;
  let f=|o:usize|f32::from_le_bytes(b[o..o+4].try_into().unwrap());if n<2||b.len()<16+n*20{return None}Some(Rota((0..n).map(|i|{let o=16+i*20;vec3(f(o),f(o+4),f(o+8))}).collect()))}
 fn em(&self,s:f32)->(Vec3,Vec3){let n=self.0.len();let u=(s/3.).rem_euclid(n as f32);let i=u as usize%n;let k=u.fract();let g=|j:usize|self.0[(i+j)%n];
  let(a,b,c)=(g(0),g(1),g(2));let d0=(b-a).normalize_or(Vec3::Z);let d1=(c-b).normalize_or(d0);(a.lerp(b,k),d0.lerp(d1,k).normalize_or(Vec3::Z))}}
/// Rolagem + motor + freio. Parametros: 0 velocidade (0-1), 1 giro (0-1), 2 freio (0-1), 3 acelerador (0-1)
fn vibracao(pad:&Controller)->Voice{let(mut f1,mut f2,mut lp,mut r)=(0f32,0f32,[0f32;2],0x1234567u32);
 pad.haptics().play(from_fn(move|_,c|{let p=std::array::from_fn::<f32,4,_>(|i|c.param_or(i,0.).clamp(0.,1.));let dt=c.dt();
  f1=(f1+dt*(26.+p[1]*68.)).fract();f2=(f2+dt*38.).fract();let k=(dt*6.283*(40.+p[0]*190.)).min(1.);
   for ch in 0..2{r^=r<<13;r^=r>>17;r^=r<<5;let n=r as f32/2147483648.-1.;lp[ch]+=(n-lp[ch])*k}
   let e=(f1*6.283).sin()*(0.05+0.12*p[3]);let abs=if p[2]>0.75&&p[0]>0.1{(if f2<0.5{1.}else{-1.})*0.34}else{0.};
   Some(std::array::from_fn(|ch|(lp[ch]*p[0].sqrt()*0.62+e+abs).clamp(-1.,1.)))}))}
struct Bench{fase:usize,t0:Instant,dts:Vec<f32>,res:Vec<String>,s0:f32}
const PONTOS:[f32;4]=[0.02,0.30,0.55,0.80]; const ESC:[f32;3]=[1.0,0.75,0.5];
struct Vivo{win:Arc<Window>,surf:Surface<'static>,cfg:SurfaceConfiguration,r:sp::Renderer}
struct App{dir:PathBuf,rota:Rota,v:Option<Vivo>,hub:Hub,pad:Option<(Controller,Voice)>,ant:Buttons,gat:u8,s:f32,lado:f32,vel:f32,yaw:f32,esc:usize,tec:[bool;4],ult:Instant,acc:(f32,u32,f32),bench:Option<Bench>,auto:bool,medir_ja:bool,quadros:u64}
impl App{
 fn modo(&mut self,livre:bool){if let Some(v)=&mut self.v{let c=v.surf.get_capabilities(v.r.adapter());v.cfg.present_mode=if livre{[PresentMode::Immediate,PresentMode::Mailbox].into_iter().find(|m|c.present_modes.contains(m)).unwrap_or(PresentMode::Fifo)}else{PresentMode::Fifo};v.surf.configure(&v.r.d,&v.cfg)}}
 fn medir(&mut self){if self.bench.is_some(){return}if let Some(v)=&self.v{v.win.set_fullscreen(Some(Fullscreen::Borderless(None)))}self.modo(true);self.bench=Some(Bench{fase:0,t0:Instant::now(),dts:vec![],res:vec![],s0:self.s})}
 fn quadro(&mut self,el:&ActiveEventLoop){
  let dt=self.ult.elapsed().as_secs_f32().min(0.1);self.ult=Instant::now();
  for e in self.hub.poll_events(){if let HubEvent::Connected(p)|HubEvent::Reconnected(p)=e{println!("controle: {:?}",p.haptics_path());let vo=vibracao(&p);self.pad=Some((p,vo));self.gat=255}}
  let(mut ac,mut fr,mut di,mut ol)=(self.tec[0]as u8 as f32,self.tec[1]as u8 as f32,self.tec[3]as i32 as f32-self.tec[2]as i32 as f32,0.);
  let mut medir=std::mem::take(&mut self.medir_ja);
  if let Some((p,vo))=&self.pad{let i=p.input();ac=ac.max(i.r2 as f32/255.);fr=fr.max(i.l2 as f32/255.);let dz=|x:f32|if x.abs()<0.08{0.}else{x};di+=dz(i.left_stick.normalized().0);ol=dz(i.right_stick.normalized().0);
   let novo=i.buttons.pressed_since(self.ant);self.ant=i.buttons;
   if novo.contains(Buttons::SQUARE){self.esc=(self.esc+1)%3} if novo.contains(Buttons::TRIANGLE){if let Some(v)=&mut self.v{v.r.hour=if v.r.hour>17.{8.}else{v.r.hour+1.5}}} if novo.contains(Buttons::OPTIONS){medir=true}
   if novo.contains(Buttons::CIRCLE){self.vel*=0.2;let mut n=77u32;p.haptics().play(from_fn(move|t,_|{n^=n<<13;n^=n>>17;n^=n<<5;let e=(-t*11.).exp();let x=((t*6.283*52.).sin()*0.85+(n as f32/2147483648.-1.)*0.4*(-t*45.).exp())*e;if t>0.55{None}else{Some([x,x])}}));}
   for(k,x)in[self.vel/70.,((self.vel%14.)/14.*0.7+0.3)*(self.vel>0.5)as i32 as f32,fr,ac].into_iter().enumerate(){vo.set_param(k,x)}
   let g=if fr>0.75&&self.vel>7.{1}else{0};if g!=self.gat{self.gat=g;
    let _=p.set_trigger(Trigger::Right,TriggerEffect::Feedback{start:1,strength:2});
    let _=p.set_trigger(Trigger::Left,if g==1{TriggerEffect::Vibration{start:2,amplitude:6,frequency:22}}else{TriggerEffect::Feedback{start:2,strength:5}});}}
  if medir{self.medir()}
  self.vel=(self.vel+(ac*9.*(1.-self.vel/72.)-fr*13.-0.25-self.vel*0.004)*dt).max(0.);
  self.lado=(self.lado+di*dt*(1.+self.vel*0.09)).clamp(-4.5,4.5);self.yaw+=(ol*1.6-self.yaw)*(dt*8.).min(1.);
  let mut esc=ESC[self.esc]; if self.auto{self.vel=28.}
  let mut fim=None;
  if let Some(b)=&mut self.bench{let e=b.fase/PONTOS.len();let t=b.t0.elapsed().as_secs_f32();esc=ESC[e];self.vel=33.;self.lado=0.;self.yaw=0.;let total=self.rota.0.len()as f32*3.;self.s=total*PONTOS[b.fase%PONTOS.len()]+t*33.;
   if t>1.5{b.dts.push(dt)}
   if t>6.5{b.fase+=1;b.t0=Instant::now();if b.fase%PONTOS.len()==0{b.dts.sort_by(|a,b|b.total_cmp(a));let n=b.dts.len().max(1);let med=n as f32/b.dts.iter().sum::<f32>().max(1e-6);let p1=1./b.dts.get(n/100).copied().unwrap_or(1.).max(1e-6);
     let v=self.v.as_ref().unwrap();b.res.push(format!("{}x{} ({}%): {med:.0} fps, piores momentos {p1:.0}",(v.cfg.width as f32*esc)as u32,(v.cfg.height as f32*esc)as u32,(esc*100.)as u32));b.dts.clear()}
    if b.fase==PONTOS.len()*ESC.len(){fim=Some((b.res.join("\n"),b.s0))}}}
  if let Some((r,s0))=fim{self.bench=None;self.s=s0;self.vel=0.;self.modo(false);if let Some(v)=&self.v{v.win.set_fullscreen(None);
    let i=v.r.adapter().get_info();let m=v.r.scene().gpu_bytes>>20;aviso(&format!("{} ({:?})\nTela {}x{}\nMapa na memória: {m} MB\n\n{r}\n\nMande um print desta janela para o Claude.",i.name,i.backend,v.cfg.width,v.cfg.height));}if self.auto||std::env::var_os("SP_MEDIR").is_some(){el.exit()}self.ult=Instant::now();return}
  if self.bench.is_none(){self.s+=self.vel*dt}
  let(p,d)=self.rota.em(self.s);let(_,d2)=self.rota.em(self.s+7.);let d=d.lerp(d2,0.5).normalize_or(d);let lat=d.cross(Vec3::Y).normalize_or(Vec3::X);
  let f=Quat::from_rotation_y(-self.yaw)*vec3(d.x,d.y-0.03,d.z).normalize();let cam=sp::Cam{p:p+lat*self.lado+Vec3::Y*1.15,f,up:Vec3::Y,fov:0.95};
  let Some(v)=&mut self.v else{return};
  let t=match v.surf.get_current_texture(){CurrentSurfaceTexture::Success(t)|CurrentSurfaceTexture::Suboptimal(t)=>t,CurrentSurfaceTexture::Outdated|CurrentSurfaceTexture::Lost=>{v.surf.configure(&v.r.d,&v.cfg);return},_=>return};
  let st=v.r.draw(cam,&t.texture.create_view(&TextureViewDescriptor{format:Some(v.cfg.format),..Default::default()}),v.cfg.width,v.cfg.height,esc);v.win.pre_present_notify();v.r.q.present(t);self.quadros+=1;if self.auto{println!("quadro {} {st:?}",self.quadros)}
  self.acc.0+=dt;self.acc.1+=1;self.acc.2=self.acc.2.max(dt);if self.acc.0>0.5{let fps=self.acc.1 as f32/self.acc.0;
   v.win.set_title(&format!("SP Teste  |  {fps:.0} fps  |  {:.0} km/h  |  escala {:.0}%  |  {}  |  {:.1} M triângulos",self.vel*3.6,esc*100.,match&self.pad{Some((p,_))if p.is_connected()=>format!("DualSense ({:?})",p.haptics_path()),_=>"sem controle".into()},(st.tris+st.stris)as f32/1e6));self.acc=(0.,0,0.)}
 }}
impl ApplicationHandler for App{
 fn resumed(&mut self,el:&ActiveEventLoop){if self.v.is_some(){return}
  let win=Arc::new(el.create_window(Window::default_attributes().with_title("SP Teste: carregando a cidade…").with_inner_size(winit::dpi::LogicalSize::new(1280.,800.))).unwrap());
  let inst=Instance::new(InstanceDescriptor::new_without_display_handle());let surf=inst.create_surface(win.clone()).unwrap();let(ad,d,q)=sp::device(&inst,Some(&surf));
  let sz=win.inner_size();let cap=surf.get_capabilities(&ad);let fmt=[TextureFormat::Bgra8Unorm,TextureFormat::Rgba8Unorm].into_iter().find(|f|cap.formats.contains(f)).unwrap_or(cap.formats[0]);
  let mut cfg=surf.get_default_config(&ad,sz.width.max(1),sz.height.max(1)).unwrap();cfg.format=fmt;cfg.view_formats=vec![];cfg.present_mode=PresentMode::Fifo;cfg.desired_maximum_frame_latency=2;surf.configure(&d,&cfg);
  let near=std::env::var("SP_PERTO").ok().and_then(|x|x.parse().ok()).map(|r:f32|(self.rota.em(self.s).0,r));let skip=std::env::var("SP_TEXTURA").ok().and_then(|x|x.parse().ok()).unwrap_or(0);
  let sc=match sp::scene::load(&d,&q,&self.dir,near,skip){Ok(s)=>s,Err(e)=>{aviso(&format!("Não consegui ler o mapa: {e}"));el.exit();return}};
  let mut r=sp::Renderer::new(d,q,sc,fmt);r.set_adapter(ad);self.v=Some(Vivo{win:win.clone(),surf,cfg,r});self.ult=Instant::now();win.request_redraw();if self.auto{self.modo(true)}}
 fn window_event(&mut self,el:&ActiveEventLoop,_:WindowId,e:WindowEvent){match e{
  WindowEvent::CloseRequested=>el.exit(),
  WindowEvent::Resized(s)=>if let Some(v)=&mut self.v{if s.width>0&&s.height>0{v.cfg.width=s.width;v.cfg.height=s.height;v.surf.configure(&v.r.d,&v.cfg)}},
  WindowEvent::KeyboardInput{event,..}=>if let PhysicalKey::Code(k)=event.physical_key{let on=event.state.is_pressed();match k{KeyCode::KeyW|KeyCode::ArrowUp=>self.tec[0]=on,KeyCode::KeyS|KeyCode::ArrowDown=>self.tec[1]=on,KeyCode::KeyA|KeyCode::ArrowLeft=>self.tec[2]=on,KeyCode::KeyD|KeyCode::ArrowRight=>self.tec[3]=on,_=>if on&&!event.repeat{match k{
    KeyCode::Digit1=>self.esc=0,KeyCode::Digit2=>self.esc=1,KeyCode::Digit3=>self.esc=2,KeyCode::KeyM=>self.medir(),KeyCode::KeyH=>if let Some(v)=&mut self.v{v.r.hour=if v.r.hour>17.{8.}else{v.r.hour+1.5}},
    KeyCode::KeyF=>if let Some(v)=&self.v{v.win.set_fullscreen(if v.win.fullscreen().is_some(){None}else{Some(Fullscreen::Borderless(None))})},KeyCode::Escape=>el.exit(),_=>{}}}}},
  WindowEvent::RedrawRequested=>{self.quadro(el);if self.auto&&self.quadros>8{println!("ok: {} quadros",self.quadros);el.exit()}if let Some(v)=&self.v{v.win.request_redraw()}}
  _=>{}}}
 fn exiting(&mut self,_:&ActiveEventLoop){if let Some((p,v))=self.pad.take(){v.stop();let _=p.set_trigger(Trigger::Left,TriggerEffect::Off);let _=p.set_trigger(Trigger::Right,TriggerEffect::Off);std::thread::sleep(std::time::Duration::from_millis(120));p.close()}self.v=None}}
fn main(){let Some(dir)=achar()else{aviso("Não achei o mapa de São Paulo. Descompacte o zip dele e abra de novo.");return};let Some(rota)=Rota::ler(&dir)else{aviso("O mapa está sem o arquivo da rota (ai/fast_lane.ai). Descompacte o zip inteiro de novo.");return};
 let el=EventLoop::new().unwrap();el.set_control_flow(ControlFlow::Poll);
 let mut a=App{dir,rota,v:None,hub:Hub::new(),pad:None,ant:Default::default(),gat:255,s:2500.,lado:0.,vel:0.,yaw:0.,esc:1,tec:[false;4],ult:Instant::now(),acc:(0.,0,0.),bench:None,auto:std::env::var_os("SP_AUTO").is_some(),medir_ja:std::env::var_os("SP_MEDIR").is_some(),quadros:0};el.run_app(&mut a).unwrap()}

//! Boneco de teste de colisao: amarelo, com alvos pretos na cabeca, no peito e nos joelhos. Feito por formula, sem arquivo.
use crate::scene::*; use glam::*;
pub const L:u32=512;
/// textura: em cima, amarelo com alvos; embaixo, borracha preta e metal
pub fn pintura()->Vec<u8>{let mut o=vec![0u8;(L*L*4)as usize];for y in 0..L{for x in 0..L{let(u,v)=((x as f32+0.5)/L as f32,(y as f32+0.5)/L as f32);let mut c=if v<0.5{[242.,186.,20.]}else if u<0.5{[24.,24.,26.]}else{[120.,122.,126.]};
  if v<0.5{for cu in[0.25f32,0.75]{let(dx,dy)=((u-cu)*2.1,(v-0.25)*2.1);let r=(dx*dx+dy*dy).sqrt();if r<0.215{c=[22.,22.,24.]}if r<0.185{c=if (dx>0.)==(dy>0.){[22.,22.,24.]}else{[246.,196.,28.]}}}}
  let i=((y*L+x)*4)as usize;o[i]=c[0]as u8;o[i+1]=c[1]as u8;o[i+2]=c[2]as u8;o[i+3]=255}}o}
struct M{v:Vec<Vtx>,i:Vec<u32>}
#[derive(Clone,Copy)] enum C{Alvo,Liso,Preto,Metal}
impl M{
 /// elipsoide esticado de `a` a `b`; `r` nas pontas e `q` deixa mais quadrado
 fn capsula(&mut self,a:Vec3,b:Vec3,ra:Vec2,rb:Vec2,q:f32,c:C){let ax=b-a;let h=ax.length();let y=ax/h.max(1e-5);let x=if y.z.abs()>0.9{Vec3::X}else{Vec3::Z.cross(y).normalize_or(Vec3::X)};let z=x.cross(y);let(n,m)=(20u32,14u32);let b0=self.v.len()as u32;
  let p=|s:f32,t:f32|{let th=t*std::f32::consts::PI;let ph=s*std::f32::consts::TAU;let f=|k:f32|k.signum()*k.abs().powf(q);let(si,co)=(th.sin(),-th.cos());let k=(co*0.5+0.5).clamp(0.,1.);let r=ra.lerp(rb,k);a+y*(h*0.5+f(co)*(h*0.5+r.x.min(r.y)))+x*f(ph.sin())*r.x*f(si)+z*f(ph.cos())*r.y*f(si)};
  for j in 0..=m{for i in 0..=n{let(s,t)=(i as f32/n as f32,j as f32/m as f32);let w=p(s,t);let tt=t.clamp(0.02,0.98);let nn=(p(s+0.01,tt)-p(s-0.01,tt)).cross(p(s,tt+0.01)-p(s,tt-0.01)).normalize_or(Vec3::Y);let nn=if nn.dot(w-(a+b)*0.5)<0.{-nn}else{nn};
   let uv=match c{C::Alvo=>[s,0.48-t*0.46],C::Liso=>[0.5,0.03],C::Preto=>[0.2,0.75],C::Metal=>[0.8,0.75]};self.v.push(Vtx{p:w.into(),n:snorm(nn),uv,t:snorm(x)})}}
  let w=n+1;for j in 0..m{for i in 0..n{let k=b0+j*w+i;let t=[k,k+1,k+w,k+1,k+w+1,k+w];let q=|i:usize|Vec3::from(self.v[t[i]as usize].p);let g=(q(1)-q(0)).cross(q(2)-q(0));let nn=self.v[t[0]as usize].n;let vira=g.dot(vec3(nn[0]as f32,nn[1]as f32,nn[2]as f32))<0.;self.i.extend(if vira{[t[0],t[2],t[1],t[3],t[5],t[4]]}else{t})}}}}
/// `cab`: centro da cabeca; `vol`: centro do volante; `piso`: altura do assento
pub fn boneco(cab:Vec3,vol:Vec3)->(Vec<Vtx>,Vec<u32>){let mut m=M{v:vec![],i:vec![]};let p=|x:f32,y:f32,z:f32|cab+vec3(x,y,z);let r=|a:f32,b:f32|vec2(a,b);
 m.capsula(p(0.,-0.028,0.0),p(0.,0.05,-0.004),r(0.072,0.086),r(0.080,0.098),0.94,C::Alvo);m.capsula(p(0.,-0.075,0.028),p(0.,-0.045,0.034),r(0.050,0.056),r(0.058,0.064),0.9,C::Liso);
 m.capsula(p(0.,-0.19,-0.012),p(0.,-0.10,-0.004),r(0.046,0.046),r(0.044,0.044),1.,C::Preto);for k in 0..3{let y=-0.185+0.03*k as f32;m.capsula(p(0.,y,-0.011),p(0.,y+0.006,-0.011),r(0.056,0.056),r(0.056,0.056),0.7,C::Metal)}
 m.capsula(p(0.,-0.56,0.02),p(0.,-0.27,-0.005),r(0.135,0.095),r(0.168,0.112),0.78,C::Alvo);m.capsula(p(-0.13,-0.225,-0.01),p(0.13,-0.225,-0.01),r(0.052,0.058),r(0.052,0.058),0.9,C::Liso);m.capsula(p(0.,-0.62,0.03),p(0.,-0.56,0.03),r(0.150,0.105),r(0.140,0.10),0.8,C::Preto);
 for s in[-1f32,1.]{let om=p(0.195*s,-0.235,-0.01);let mao=vol+vec3(0.165*s,0.045,-0.035);let meio=(om+mao)*0.5+vec3(0.055*s,-0.10,-0.02);m.capsula(om,om+vec3(0.002,0.004,0.),r(0.060,0.062),r(0.058,0.060),0.95,C::Preto);
  m.capsula(om.lerp(meio,0.14),om.lerp(meio,0.90),r(0.043,0.047),r(0.038,0.040),0.95,C::Liso);m.capsula(meio,meio+vec3(0.,0.003,0.),r(0.041,0.041),r(0.041,0.041),1.,C::Preto);m.capsula(meio.lerp(mao,0.12),meio.lerp(mao,0.82),r(0.037,0.038),r(0.029,0.030),0.95,C::Liso);m.capsula(mao-vec3(0.,0.035,0.),mao+vec3(0.,0.035,0.012),r(0.030,0.034),r(0.030,0.034),0.85,C::Preto);
  let qd=p(0.095*s,-0.60,0.06);let jo=p(0.135*s,-0.51,0.44);m.capsula(qd,jo,r(0.072,0.076),r(0.056,0.060),0.92,C::Liso);m.capsula(jo+vec3(-0.018*s,0.,0.02),jo+vec3(0.018*s,0.,0.02),r(0.058,0.058),r(0.058,0.058),0.9,C::Alvo);m.capsula(jo+vec3(0.,-0.05,0.04),jo+vec3(0.,-0.33,0.20),r(0.048,0.050),r(0.038,0.040),0.95,C::Liso);}
 (m.v,m.i)}
/// tira o motorista desenhado junto do interior; devolve o que sobra e onde estava a cabeca
pub fn tira(v:&[Vtx],ix:&[u32])->(Vec<u32>,Option<Vec3>){let mut pai:Vec<u32>=(0..v.len()as u32).collect();fn raiz(p:&mut[u32],mut a:u32)->u32{while p[a as usize]!=a{p[a as usize]=p[p[a as usize]as usize];a=p[a as usize]}a}
 let mut por=std::collections::HashMap::new();for(i,x)in v.iter().enumerate(){let q=x.p.map(|c|(c*2000.).round()as i32);let j=*por.entry(q).or_insert(i as u32);let(a,b)=(raiz(&mut pai,i as u32),raiz(&mut pai,j));pai[a as usize]=b}
 for t in ix.chunks_exact(3){for w in[1,2]{let(a,b)=(raiz(&mut pai,t[0]),raiz(&mut pai,t[w]));pai[a as usize]=b}}
 let mut cx:std::collections::HashMap<u32,(Vec3,Vec3)>=Default::default();for i in 0..v.len(){let r=raiz(&mut pai,i as u32);let p=Vec3::from(v[i].p);let e=cx.entry(r).or_insert((p,p));e.0=e.0.min(p);e.1=e.1.max(p)}
 let topo=cx.values().map(|c|c.1.y).fold(0f32,f32::max);let cab=cx.values().filter(|c|{let s=c.1-c.0;let m=(c.0+c.1)*0.5;(0.11..0.19).contains(&s.x)&&(0.17..0.30).contains(&s.y)&&(0.13..0.25).contains(&s.z)&&m.x>0.15&&c.1.y>topo-0.45}).max_by(|a,b|a.1.y.total_cmp(&b.1.y)).copied();
 let Some(h)=cab else{return(ix.to_vec(),None)};let c=(h.0+h.1)*0.5;let fora:std::collections::HashSet<u32>=cx.iter().filter(|(_,b)|b.0.x>c.x-0.32&&b.1.x<c.x+0.32&&b.0.z>c.z-0.17&&b.1.z<c.z+0.34&&b.1.y<h.1.y+0.08&&b.0.y>h.0.y-0.62).map(|x|*x.0).collect();
 (ix.chunks_exact(3).filter(|t|!fora.contains(&raiz(&mut pai,t[0]))).flatten().copied().collect(),Some(c))}

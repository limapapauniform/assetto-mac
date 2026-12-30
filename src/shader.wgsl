struct G{vp:mat4x4f,inv:mat4x4f,cam:vec4f,sun:vec4f,sunc:vec4f,zen:vec4f,hor:vec4f,casc:array<mat4x4f,3>,split:vec4f,px:vec4f,grade:vec4f,hlp:vec4f,hld:vec4f}
struct M{k:vec4f,f:vec4f,mult:vec4f,sun:vec4f,flags:vec4u,em:array<vec4f,4>}
@group(0) @binding(0) var<uniform> g:G;
@group(0) @binding(1) var smp:sampler;
@group(0) @binding(2) var shs:sampler_comparison;
@group(0) @binding(3) var sh:texture_depth_2d_array;
struct Lz{p:vec4f,d:vec4f,c:vec4f}
@group(0) @binding(4) var<storage,read> lz:array<Lz>;
@group(0) @binding(5) var<storage,read> cel:array<u32>;
@group(0) @binding(6) var<storage,read> idx:array<u32>;
struct In{m:mat4x4f,e:vec4f}
@group(3) @binding(0) var<uniform> ins:In;
@group(1) @binding(0) var<uniform> m:M;
@group(1) @binding(1) var t0:texture_2d<f32>;
@group(1) @binding(2) var t1:texture_2d<f32>;
@group(1) @binding(3) var t2:texture_2d<f32>;
@group(1) @binding(4) var t3:texture_2d<f32>;
@group(1) @binding(5) var t4:texture_2d<f32>;
@group(1) @binding(6) var t5:texture_2d<f32>;
@group(1) @binding(7) var t6:texture_2d<f32>;
struct V{@location(0) p:vec3f,@location(1) n:vec4f,@location(2) uv:vec2f,@location(3) t:vec4f}
struct O{@builtin(position) c:vec4f,@location(0) r:vec3f,@location(1) n:vec3f,@location(2) uv:vec2f,@location(3) t:vec3f}
@vertex fn vs(v:V)->O{var o:O;o.r=v.p-g.cam.xyz;o.c=g.vp*vec4f(o.r,1.);o.n=v.n.xyz;o.uv=v.uv;o.t=v.t.xyz;return o;}
@vertex fn vs_car(v:V)->O{var o:O;let r=ins.m*vec4f(v.p,1.);o.r=r.xyz;o.c=g.vp*r;o.n=(ins.m*vec4f(v.n.xyz,0.)).xyz;o.uv=v.uv;o.t=(ins.m*vec4f(v.t.xyz,0.)).xyz;return o;}
struct SO{@builtin(position) c:vec4f,@location(0) uv:vec2f}
@group(2) @binding(0) var<uniform> cm:mat4x4f;
@vertex fn vs_sh(v:V)->SO{var o:SO;o.c=cm*vec4f(v.p-g.cam.xyz,1.);o.c.z=max(o.c.z,0.);o.uv=v.uv;return o;}
@vertex fn vs_sh_car(v:V)->SO{var o:SO;o.c=cm*(ins.m*vec4f(v.p,1.));o.c.z=max(o.c.z,0.);o.uv=v.uv;return o;}
@fragment fn fs_sh(i:SO){if textureSample(t0,smp,i.uv).a<m.k.w{discard;}}
fn h2(p:vec2f)->f32{return fract(sin(dot(p,vec2f(127.1,311.7)))*43758.5453);}
fn ns(p:vec2f)->f32{let i=floor(p);let f=fract(p);let u=f*f*(3.-2.*f);return mix(mix(h2(i),h2(i+vec2f(1.,0.)),u.x),mix(h2(i+vec2f(0.,1.)),h2(i+vec2f(1.,1.)),u.x),u.y);}
fn fbm(p0:vec2f)->f32{var p=p0;var a=.5;var s=0.;for(var i=0;i<5;i++){s+=a*ns(p);p=mat2x2f(1.6,1.2,-1.2,1.6)*p;a*=.5;}return s;}
fn sky(d:vec3f)->vec3f{let y=max(d.y,0.);let mu=max(dot(d,g.sun.xyz),0.);
 var c=mix(g.hor.rgb,g.zen.rgb,1.-exp(-y*4.5));c+=g.sunc.rgb*(.022*pow(mu,8.)+.10*pow(mu,90.))*(1.-.5*y);return c;}
fn skyc(d:vec3f)->vec3f{var c=sky(d);if d.y>.015{let p=d.xz/(d.y+.12)*1.5;let n=smoothstep(.50,.82,fbm(p+3.));let l=fbm(p+3.+g.sun.xz*.25);
  let cc=mix(g.hor.rgb*1.05,g.sunc.rgb*.30+g.hor.rgb*.55,clamp(1.3-1.1*l,0.,1.));c=mix(c,cc,n*.8*smoothstep(.015,.16,d.y));}
 let mu=dot(d,g.sun.xyz);c+=g.sunc.rgb*20.*smoothstep(.99994,.99998,mu)*g.split.w;if g.split.w<.5&&d.y>0.{let q=floor(d*420.);c+=vec3f(.9,.95,1.)*step(.9985,fract(sin(dot(q,vec3f(12.98,78.23,37.7)))*43758.5))*(1.-g.split.w)*.05*smoothstep(.05,.4,d.y);}c=c;return c;}
fn shadow(r:vec3f,n:vec3f,px:vec2f)->f32{let dv=length(r);var c=0;if dv>g.split.x{c=1;}if dv>g.split.y{c=2;}if dv>g.split.z{return 1.;}
 let tex=vec3f(g.split.x,g.split.y,g.split.z)[c]*2./2048.;let q=g.casc[c]*vec4f(r+n*tex*(1.8+3.5*(1.-abs(dot(n,g.sun.xyz)))),1.);let uv=q.xy*vec2f(.5,-.5)+.5;var s=0.;
 let a=fract(52.98*fract(dot(px,vec2f(.0671,.00584))))*6.283;let R=mat2x2f(cos(a),sin(a),-sin(a),cos(a));
 var P=array<vec2f,6>(vec2f(-.33,.2),vec2f(.6,.4),vec2f(-.1,-.8),vec2f(.3,-.3),vec2f(-.85,-.3),vec2f(-.2,.9));
 for(var i=0;i<6;i++){s+=textureSampleCompareLevel(sh,shs,uv+R*P[i]*1.4/2048.,c,q.z);}
 return mix(s/6.,1.,smoothstep(g.split.z*.85,g.split.z,dv));}
fn postes(W:vec3f,N:vec3f,V:vec3f,ex:f32,sp:f32)->array<vec3f,2>{var a=vec3f(0.);var b=vec3f(0.);let c=vec2i(floor((W.xz-g.grade.xy)/24.));let w=i32(g.grade.z);if c.x<0||c.y<0||c.x>=w||c.y>=i32(g.grade.w){return array(a,b);}
 let q=cel[u32(c.y*w+c.x)];let n=q&31u;let o=q>>5u;for(var i=0u;i<n;i++){let l=lz[idx[o+i]];let v=l.p.xyz-W;let d2=dot(v,v);if d2>l.p.w*l.p.w{continue;}let d=sqrt(d2);let L=v/d;let co=smoothstep(l.d.w,mix(l.d.w,1.,.25+l.c.w),dot(-L,l.d.xyz));let x=1.-d2/(l.p.w*l.p.w);let k=l.c.rgb*x*x*co;
  a+=k*max(dot(N,L),0.);let H=normalize(L+V);b+=k*sp*pow(max(dot(N,H),0.),ex)*step(0.,dot(N,L));}return array(a,b);}
fn farol(W:vec3f,N:vec3f)->vec3f{if g.hlp.w<=0.{return vec3f(0.);}let v=g.hlp.xyz-W;let d=length(v);if d>120.{return vec3f(0.);}let L=v/d;let c=dot(-L,g.hld.xyz);let s=smoothstep(.80,.985,c)*.8+smoothstep(.55,.9,c)*.12;return vec3f(1.,.96,.88)*g.hlp.w*s*(max(dot(N,L),0.)*.85+.04)*(1.-d/120.)*(1.-d/120.)*26./(1.+d*d*.012);}
fn shade(i:O,front:bool,tree:bool)->vec4f{let F=m.flags.x;let base=textureSample(t0,smp,i.uv);let b1=textureSample(t1,smp,i.uv);let b2=textureSample(t2,smp,i.uv);
 let b_e=textureSample(t4,smp,i.uv);let W=i.r+g.cam.xyz;var a=base.rgb;let al=base.a;var N=normalize(i.n);let Vd=normalize(-i.r);
 var spec=m.k.y;var ex=max(m.k.z,1.);var refl=m.f.z;
 let wxz=W.xz;let dr=textureSample(t2,smp,wxz*m.mult.x).rgb;let dg=textureSample(t3,smp,wxz*m.mult.y).rgb;let db=textureSample(t4,smp,wxz*m.mult.z).rgb;let da=textureSample(t5,smp,wxz*m.mult.w).rgb;let dn=textureSample(t6,smp,wxz*m.mult.x).xyz;let dt=textureSample(t3,smp,i.uv*m.sun.y).rgb;
 if (F&8u)!=0u{let gm=vec3f(1./2.2);let d=pow(dr,gm)*b1.r+pow(dg,gm)*b1.g+pow(db,gm)*b1.b+pow(da,gm)*b1.a;a=pow(max(pow(a,gm)*d*m.sun.x,vec3f(0.)),vec3f(2.2))*1.9;refl*=.22;spec*=.5;
  if (F&64u)!=0u{let x=dn*2.-1.;N=normalize(N+vec3f(x.x,0.,x.y)*.35*exp(-length(i.r)*.03));}}
 else{if (F&4u)!=0u{a=mix(a*dt*select(2.,1.,(F&512u)!=0u),a,al);}
  if (F&1u)!=0u{let T=normalize(i.t-N*dot(i.t,N)+vec3f(1e-5));let B=cross(N,T);var x=b1.xyz*2.-1.;if (F&256u)!=0u{x=vec3f(x.xy*.5,1.);}N=normalize(T*x.x-B*x.y+N*max(x.z,.2));}
  if (F&2u)!=0u{spec*=b2.r;ex*=max(b2.g,.05);refl*=b2.b;}if (F&256u)!=0u{refl=.8;spec=.6;ex=300.;}}
 if tree{N=normalize(mix(N,vec3f(0.,1.,0.),.25));}else if !front{N=-N;}
 a*=pow(m.k.x,1.3);let L=g.sun.xyz;let nl0=dot(N,L);var nl=max(nl0,0.);if tree{nl=max(nl0*.6+.4,0.);}
 let s=shadow(i.r,normalize(i.n),i.c.xy);let H=normalize(L+Vd);let nh=max(dot(N,H),0.);let nv=max(dot(N,Vd),0.);
 let ao=1.;let amb0=mix(vec3f(.42,.39,.35)*g.hor.w,g.zen.rgb*.75+g.hor.rgb*.42,N.y*.5+.5)*m.sun.z/max(m.k.x,.05);let amb=mix(vec3f(dot(amb0,vec3f(.3,.5,.2))),amb0,.62)*1.05;
 var c=a*(g.sunc.rgb*nl*s*.3183+amb*.62*ao);
 if tree{c+=a*vec3f(.9,1.,.35)*g.sunc.rgb*s*.10*pow(max(dot(-Vd,L),0.),3.);}
 c+=g.sunc.rgb*spec*s*nl*pow(nh,ex)*(ex+8.)*.0133;
 let nt=1.-g.split.w;var pl=postes(W,N,Vd,min(ex,120.),.25+spec);c+=a*(pl[0]*.013*nt+farol(W,N)*.3183*(.15+.85*nt))+pl[1]*.007*nt;
 let fr=clamp(select(m.f.x,.04,(F&256u)!=0u)+pow(1.-nv,max(m.f.y,1.))*refl,0.,max(refl,0.));if refl>0.{var R=reflect(-Vd,N);let hz=smoothstep(-.05,.12,R.y);R.y=abs(R.y);c=mix(c,mix(g.hor.rgb*.28,sky(R),hz),fr);c+=g.sunc.rgb*fr*s*pow(max(dot(R,L),0.),900.)*18.;}
 let Ec=select(vec4f(max(base.r,max(base.g,base.b)),0.,0.,0.),b_e,(F&1024u)!=0u);if (F&1024u)!=0u{c+=(m.em[0].rgb*Ec.r+m.em[1].rgb*Ec.g+m.em[2].rgb*Ec.b+m.em[3].rgb*(1.-Ec.a)*0.)*.55;}else{c+=(m.em[0].rgb+m.em[1].rgb+m.em[2].rgb)*base.rgb*.35;}
 let D=length(i.r);let hf=exp(-max(W.y-g.cam.y,0.)*.004);let fog=1.-exp(-pow(D*g.px.z,1.15)*hf);let vd=-Vd;c=mix(c,sky(normalize(vec3f(vd.x,max(vd.y,.02),vd.z))),fog*.8);
 var A=al;if (F&32u)!=0u{A*=m.f.w;}else{A=max(A,fr);}return vec4f(c,A);}
@fragment fn fs_car(i:O,@builtin(front_facing) f:bool)->@location(0) vec4f{let c=shade(i,f,false).rgb;return vec4f(c+ins.e.rgb*(.25+textureSample(t0,smp,i.uv).rgb),1.);}
@fragment fn fs(i:O,@builtin(front_facing) f:bool)->@location(0) vec4f{return vec4f(shade(i,f,false).rgb,1.);}
@fragment fn fs_test(i:O,@builtin(front_facing) f:bool)->@location(0) vec4f{let c=shade(i,f,(m.flags.x&16u)!=0u);let a=textureSample(t0,smp,i.uv).a;let e=clamp((a-m.k.w)/max(fwidth(a),.02)+.5,0.,1.);if e<.06{discard;}return vec4f(c.rgb,e);}
@fragment fn fs_blend(i:O,@builtin(front_facing) f:bool)->@location(0) vec4f{let c=shade(i,f,false);return vec4f(c.rgb*c.a,c.a);}
struct FO{@builtin(position) c:vec4f,@location(0) uv:vec2f}
@vertex fn vs_full(@builtin(vertex_index) i:u32)->FO{var o:FO;let u=vec2f(f32((i<<1u)&2u),f32(i&2u));o.c=vec4f(u*2.-1.,0.,1.);o.uv=vec2f(u.x,1.-u.y);return o;}
@fragment fn fs_sky(i:FO)->@location(0) vec4f{let q=g.inv*vec4f(i.uv*vec2f(2.,-2.)+vec2f(-1.,1.),.5,1.);return vec4f(skyc(normalize(q.xyz/q.w)),1.);}

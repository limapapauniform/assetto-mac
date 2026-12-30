struct P{inv:mat4x4f,vp:mat4x4f,a:vec4f,sun:vec4f}
@group(0) @binding(0) var<uniform> p:P;
@group(0) @binding(1) var s:sampler;
@group(0) @binding(2) var hdr:texture_2d<f32>;
@group(0) @binding(3) var aux:texture_2d<f32>;
@group(0) @binding(4) var ao:texture_2d<f32>;
@group(1) @binding(0) var dep:texture_depth_multisampled_2d;
struct FO{@builtin(position) c:vec4f,@location(0) uv:vec2f}
@vertex fn vs(@builtin(vertex_index) i:u32)->FO{var o:FO;let u=vec2f(f32((i<<1u)&2u),f32(i&2u));o.c=vec4f(u*2.-1.,0.,1.);o.uv=vec2f(u.x,1.-u.y);return o;}
@fragment fn down(i:FO)->@location(0) vec4f{let t=1./vec2f(textureDimensions(hdr));var c=vec3f(0.);var w=0.;for(var y=-1;y<=1;y++){for(var x=-1;x<=1;x++){let q=min(textureSample(hdr,s,i.uv+vec2f(f32(x),f32(y))*t*1.3).rgb,vec3f(24.));let k=1./(1.+max(q.r,max(q.g,q.b))*.25);c+=q*k;w+=k;}}return vec4f(c/w,1.);}
@fragment fn up(i:FO)->@location(0) vec4f{let t=1./vec2f(textureDimensions(hdr));var c=vec3f(0.);for(var y=-1;y<=1;y++){for(var x=-1;x<=1;x++){c+=textureSample(hdr,s,i.uv+vec2f(f32(x),f32(y))*t).rgb*f32((2-abs(x))*(2-abs(y)))/16.;}}return vec4f(c*.62,1.);}
fn agx(c0:vec3f)->vec3f{let A=mat3x3f(.842479,.0423282,.0423756,.0784336,.878469,.0784336,.0792237,.0791661,.879143);
 var c=A*max(c0,vec3f(1e-10));c=clamp((log2(c)+12.47393)/16.5,vec3f(0.),vec3f(1.));let x2=c*c;let x4=x2*x2;c=15.5*x4*x2-40.14*x4*c+31.96*x4-6.868*x2*c+.4298*x2+.1191*c-.00232;
 let l=dot(c,vec3f(.2126,.7152,.0722));c=pow(max(c,vec3f(0.)),vec3f(1.42));c=l+(c-l)*1.42;let B=mat3x3f(1.19688,-.0528969,-.0529716,-.0980209,1.1519,-.0980434,-.0990297,-.0989612,1.15107);return max(B*c,vec3f(0.));}
fn pos(px:vec2i,sz:vec2f)->vec3f{let z=textureLoad(dep,px,0);let uv=(vec2f(px)+.5)/sz;let q=p.inv*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),max(z,1e-6),1.);return q.xyz/q.w;}
@fragment fn aof(i:FO)->@location(0) vec4f{let szi=vec2i(textureDimensions(dep));let sz=vec2f(szi);let px=vec2i(i.uv*sz);let P=pos(px,sz);let D=length(P);if D>220.{return vec4f(1.);}
 let xr=pos(min(px+vec2i(1,0),szi-1),sz)-P;let xl=P-pos(max(px-vec2i(1,0),vec2i(0)),sz);let yr=pos(min(px+vec2i(0,1),szi-1),sz)-P;let yl=P-pos(max(px-vec2i(0,1),vec2i(0)),sz);
 var ex=xr;if dot(xl,xl)<dot(xr,xr){ex=xl;}var ey=yr;if dot(yl,yl)<dot(yr,yr){ey=yl;}var N=normalize(cross(ey,ex));if dot(N,P)>0.{N=-N;}
 let r0=clamp(1.15*p.a.z/D,3.,sz.y*.14);let an=fract(52.98*fract(dot(i.c.xy,vec2f(.0671,.00584))))*6.283;var o=0.;
 for(var k=0;k<14;k++){let f=(f32(k)+.6)/14.;let t=an+f32(k)*2.399;let q=clamp(px+vec2i(vec2f(cos(t),sin(t))*r0*f*f+.5),vec2i(0),szi-1);let v=pos(q,sz)-P;let l=dot(v,v);o+=max(dot(v,N)/sqrt(l+1e-4)-.09-D*.0006,0.)*clamp(1.-l/2.6,0.,1.);}
 return vec4f(pow(clamp(1.-o*2.3/14.*1.5,0.,1.),1.35));}
@fragment fn fin(i:FO)->@location(0) vec4f{let t=1./vec2f(textureDimensions(hdr));let c=textureSample(hdr,s,i.uv).rgb;
 let n=textureSample(hdr,s,i.uv-vec2f(0.,t.y)).rgb+textureSample(hdr,s,i.uv+vec2f(0.,t.y)).rgb+textureSample(hdr,s,i.uv-vec2f(t.x,0.)).rgb+textureSample(hdr,s,i.uv+vec2f(t.x,0.)).rgb;
 var x=max(c+(c-n*.25)*p.a.y,min(c,n*.25)*.6);var A=0.;let at=1./vec2f(textureDimensions(ao));for(var yy=0;yy<4;yy++){for(var xx=0;xx<4;xx++){A+=textureSample(ao,s,i.uv+(vec2f(f32(xx),f32(yy))-1.5)*at).r;}}x*=mix(1.,A/16.,.85);x=mix(x,textureSample(aux,s,i.uv).rgb,.055);let v=i.uv-.5;x*=1.-dot(v,v)*.32;
 x=agx(x*p.a.x);return vec4f(x+(fract(sin(dot(i.c.xy,vec2f(12.98,78.23)))*43758.5)-.5)/255.,1.);}

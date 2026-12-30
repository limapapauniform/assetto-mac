struct V{@location(0) p:vec2f,@location(1) uv:vec2f,@location(2) c:vec4f,@location(3) q:vec4f}
struct O{@builtin(position) p:vec4f,@location(0) uv:vec2f,@location(1) c:vec4f,@location(2) @interpolate(flat) q:vec4f}
@group(0) @binding(0) var a:texture_2d<f32>;
@group(0) @binding(1) var s:sampler;
@vertex fn vs(v:V)->O{var o:O;o.p=vec4f(v.p,0.,1.);o.uv=v.uv;o.c=v.c;o.q=v.q;return o;}
@fragment fn fs(i:O)->@location(0) vec4f{let t=textureSample(a,s,i.uv).r;var k=t;if i.q.w>0.{let d=abs(i.uv)-i.q.xy+i.q.z;k=clamp(.5-(length(max(d,vec2f(0.)))+min(max(d.x,d.y),0.)-i.q.z),0.,1.);}return vec4f(i.c.rgb,1.)*i.c.a*k;}

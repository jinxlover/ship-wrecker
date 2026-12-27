// The fields in the bay mouths, and the dust they draw in.
// The field is one flat disc. Its depth comes from looking through it at a stack of layers in a narrowing shaft, front to back.
import { qrot, vsub } from './geo.js';
import { HEAD } from './shaders.js';

const fieldV = HEAD + `uniform mat4 vp;uniform vec4 B,Q;out vec3 w;out vec2 l;void main(){l=(vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.)*9.6;w=B.xyz+rot(Q,vec3(l,-.9)*B.w);gl_Position=vp*vec4(w,1.);}`;
const fieldF = HEAD + `uniform vec3 eye,col;uniform vec4 B,Q,hit;uniform float sp,act,pull,calm;uniform int kind;in vec3 w;in vec2 l;out vec4 o;
#if QUAL==0
const int N=3;
#elif QUAL==1
const int N=5;
#elif QUAL==2
const int N=8;
#else
const int N=12;
#endif
// each bay's own shape: square, circle, diamond
// distance to the line. The Vault has a diamond inside its diamond: to a player who has rolled over, one alone is the Press's square
float shape(vec2 p){float d=(abs(p.x)+abs(p.y))*.7071;return kind==0?abs(max(abs(p.x),abs(p.y))-2.3):kind==1?abs(length(p)-2.6):min(abs(d-2.3),abs(d-1.35));}
void main(){float r=length(l);if(r>9.58)discard;vec3 v=irot(Q,normalize(w-eye));vec2 k=v.xy/max(abs(v.z),.16);vec2 p0=l;float rip=0.;
 if(hit.w>.001){vec2 d=l-hit.xy;float q=length(d)+.01,b=(q-hit.z*11.)/(.7+hit.z);rip=exp(-b*b)*hit.w*exp(-hit.z*1.7);p0+=d/q*rip*1.1;}
 float live=.85+.5*act+.35*pull;vec3 hot=mix(col,vec3(1.,.86,.62),.42),c=vec3(0);float T=1.;
 for(int i=0;i<N;i++){float f=(float(i)+.35)/float(N),d=mix(.3,20.,f*sqrt(f)),wall=mix(9.7,4.6,f);vec2 p=p0+k*d;float q=length(p)+.001,lq=log(q);
  // a spiral that falls inwards: the angle runs with the logarithm of the radius, and the pattern slides down it
  float a=lq*1.5+f*2.7-sp*(.05+.10*f)*(kind==1?-1.:1.);vec2 cs=mat2(cos(a),sin(a),-sin(a),cos(a))*(p/q);float s=lq*1.9+sp*.34;
  float n=ns(vec3(cs*2.3,s+f*9.));
#if QUAL>0
  n=n*.64+.36*ns(vec3(cs*7.5+3.,s*3.1+f*17.));
#endif
  float in_=smoothstep(wall,wall-.9,q),e=smoothstep(.52,.84,n);e*=e;float soot=smoothstep(.60,.38,n);
  float ring=exp(-abs(q-wall)*2.6)*.30+exp(-abs(q-wall)*14.)*.55;
  c+=T*(mix(col,hot,e*f*.6)*(.018+2.3*e*(.25+1.3*f))*in_+col*ring*mix(.9,.35,f))*live*(6.5/float(N))*.62;
  T*=1.-(in_*(.05+.85*soot)+(1.-in_)*.93)*min(1.,(float(N)>6.?4.6:3.4)/float(N));}
 vec2 pc=p0+k*21.;float q=length(pc);c+=T*(hot*(7.5*exp(-q*q*.16)+1.5*exp(-q*.55))*live);
 // the bay's own mark hangs a little way down, worn by the flow
 vec2 ps=p0+k*3.2;float sd=shape(ps*(1.-.02*sin(sp*.9))),wn=.55+.45*ns(vec3(ps*1.7,sp*.5));float fw=fwidth(sd)+.02;c=mix(c,c*.28,.8*smoothstep(fw+.55,.0,sd-.30));c+=hot*(smoothstep(.17+fw,.17,sd)*.85+exp(-sd*3.2)*.10)*wn*live;
 // skin of the field: bright where it meets the steel, and where something has just gone through
 float fr=pow(1.-min(1.,abs(v.z)),3.);c+=col*(exp(-(9.58-r)*1.9)*1.1+fr*.5)*(.7+.6*ns(vec3(l*.9,sp*.8)))*live;vec3 fl=mix(col,vec3(1.,.9,.74),.22);c+=fl*rip*mix(3.2,.8,calm);c+=fl*hit.w*exp(-hit.z*6.)*exp(-dot(l-hit.xy,l-hit.xy)*.11)*mix(3.6,.7,calm);
 c+=(ign(gl_FragCoord.xy)-.5)*.012*c;o=vec4(max(c,0.),1.);}`;
// dust and grit on their way in: each speck runs one spiral from the edge of the pull to the mouth, faster as it goes
const dustV = HEAD + `uniform mat4 vp;uniform vec3 eye,col;uniform vec4 B,Q;uniform float time,act,pull,rs,seed;out vec4 c;out vec2 q;
vec3 at(float u,vec4 h){float s=1.-u*u;float r=(1.5+11.5*sqrt(h.x))*mix(.55,1.,s),a=h.y*6.2832+2.4*u*u;return vec3(cos(a)*r,sin(a)*r,-.9+21.*s*(.55+.45*h.z));}
void main(){float id=float(gl_InstanceID)+seed*777.;vec4 h=vec4(h1(id),h1(id+.31),h1(id+.57),h1(id+.83));float per=mix(9.,4.,h.w),u=fract(time/per+h.z*7.);float du=(.012+.03*u*u)*(1.+act);vec3 a=B.xyz+rot(Q,at(max(u-du,0.),h)*B.w),b=B.xyz+rot(Q,at(u,h)*B.w);
 vec2 e=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;vec3 m=b-a,d=normalize(m),s=normalize(cross(d,eye-b));float dist=length(eye-b),px=dist/rs*1.1,wd=(.007+.020*h.x*h.x*h.x)*smoothstep(0.,9.,dist)+.002,k=min(1.,wd/px);wd=max(wd,px);vec3 p=(e.x<0.?a:b)+d*e.x*wd+s*e.y*wd;q=e;
 float near=u*u;c=vec4(mix(vec3(.34,.30,.26),col*2.6,near)*(.55+.9*near+.9*act+.5*pull)*smoothstep(0.,.25,u)*k*(.35+h.y)*smoothstep(1.,6.,dist),0.);gl_Position=vp*vec4(p,1.);}`;
const dustF = `precision highp float;in vec4 c;in vec2 q;out vec4 o;void main(){o=vec4(c.rgb*max(0.,1.-q.y*q.y)*smoothstep(-1.,.4,q.x),0.);}`;

export class Portals {
  constructor(g) { this.g = g; this.hits = [0, 1, 2].map(() => [0, 0, 9, 0]); this.p = {}; this.turn = [0, 40, 90] }
  build(i, defs) { const g = this.g; for (const k in this.p) g.gl.deleteProgram(this.p[k].p); this.n = [70, 170, 320, 520][i]; this.p = { field: g.program('bay field', fieldV, fieldF, defs), dust: g.program('bay dust', dustV, dustF, defs) } }
  /** Something went through mouth `k` at a point in the world. */
  hit(k, bay, p, strength) { const l = qrot([-bay.q[0], -bay.q[1], -bay.q[2], bay.q[3]], vsub(p, bay.p)); this.hits[k] = [l[0] / bay.size, l[1] / bay.size, 0, strength] }
  /** Time runs faster in a bay that is feeding. It is added up here, so a change of pace never makes the swirl jump. */
  step(dt, bays, calm) { bays.forEach((b, k) => { this.turn[k] = (this.turn[k] + dt * (1 + .8 * b.act) * (calm ? .45 : 1)) % 3600 }); for (const h of this.hits) { h[2] += dt; if (h[2] > 3) h[3] = 0 } }
  each(o, s, more, draw) { const g = this.g, gl = g.gl; g.use(o, { ...more, eye: s.eye }); gl.bindVertexArray(g.empty); s.bays.forEach((b, k) => { const d = vsub(s.eye, b.p), front = d[0] * b.d[0] + d[1] * b.d[1] + d[2] * b.d[2]; if (front < -.5 * b.size) return; g.set({ B: [...b.p, b.size], Q: b.q, col: b.col, act: b.act, pull: b.pull, kind: k, seed: k + 1, hit: this.hits[k], sp: this.turn[k] }); draw() }) }
  /** The discs, drawn with the solid things. */
  fields(s, vp) { const g = this.g, gl = g.gl; this.each(this.p.field, s, { vp, calm: s.calm ? 1 : 0 }, () => { gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); g.draws++; g.tris += 2 }) }
  dust(s, vp, rs) { const g = this.g, gl = g.gl; this.each(this.p.dust, s, { vp, time: s.time % 2000, rs }, () => { gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, this.n); g.draws++; g.tris += this.n * 2 }) }
}

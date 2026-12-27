// All shaders. Units are metres and linear light; the sun is 5 bright.
import { M, F } from './geo.js';
import { TEXELS, PER_ROW } from './gl.js';
export const HEAD = `precision highp float;precision highp int;precision highp sampler3D;precision highp sampler2DArray;precision highp sampler2DArrayShadow;precision highp sampler2DShadow;precision highp samplerCube;
#define sat(x) clamp(x,0.,1.)
const float PI=3.14159265;const vec3 SUN=vec3(.6963,.5312,.4826);const vec3 SUNCOL=vec3(5.2,4.85,4.4);
vec3 rot(vec4 q,vec3 v){vec3 t=2.*cross(q.xyz,v);return v+q.w*t+cross(q.xyz,t);}
vec3 irot(vec4 q,vec3 v){return rot(vec4(-q.xyz,q.w),v);}
float h1(float p){p=fract(p*.1031);p*=p+33.33;p*=p+p;return fract(p);}
float h2(vec2 p){vec3 q=fract(p.xyx*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
float h3(vec3 p){p=fract(p*.1031);p+=dot(p,p.zyx+31.32);return fract((p.x+p.y)*p.z);}
float ns(vec3 x){vec3 i=floor(x),f=fract(x);f=f*f*(3.-2.*f);return mix(mix(mix(h3(i),h3(i+vec3(1,0,0)),f.x),mix(h3(i+vec3(0,1,0)),h3(i+vec3(1,1,0)),f.x),f.y),mix(mix(h3(i+vec3(0,0,1)),h3(i+vec3(1,0,1)),f.x),mix(h3(i+vec3(0,1,1)),h3(i+1.),f.x),f.y),f.z);}
float fbm(vec3 p,int n){float a=.5,s=0.;for(int i=0;i<n;i++){s+=a*ns(p);p=p*2.03+17.1;a*=.5;}return s;}
float ign(vec2 p){return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));}
vec3 heat(float t){t=sat(t);return vec3(1.,.02+.42*t*t+.1*t,.004+.22*pow(t,4.))*(pow(t,1.6)*9.);}
`;
const FULL = `out vec2 uv;void main(){uv=vec2(gl_VertexID&1,gl_VertexID>>1)*2.;gl_Position=vec4(uv*2.-1.,0.,1.);}`;
const ENT = `uniform highp sampler2D ents;vec4 T(int e,int k){return texelFetch(ents,ivec2((e%${PER_ROW})*${TEXELS}+k,e/${PER_ROW}),0);}\n`;

// ---- sky: planet, rings, stars. The same function lights the metal. ----
const SKY = `
const vec3 PD=vec3(-.5178,-.3021,-.8004);const float PR=.44;const vec3 RN=vec3(.2341,.9163,.3251);
uniform float px;
float ringd(float r){if(r<1.32||r>2.5)return 0.;float a=fbm(vec3(r*26.,3.,1.),4),b=fbm(vec3(r*90.,7.,2.),2);float d=smoothstep(1.32,1.42,r)*smoothstep(2.5,2.36,r)*(.25+1.1*a*a+.35*b);d*=1.-.93*smoothstep(.028,.016,abs(r-1.97));d*=1.-.7*smoothstep(.02,.01,abs(r-1.62));return sat(d);}
vec3 planet(vec3 d,out float cover){cover=0.;vec3 c=vec3(0);float b=dot(d,PD),q=b*b-1.+PR*PR;float edge=sqrt(max(0.,1.-b*b))/PR;float lit0=dot(normalize(d-PD*b+PD*1e-4),SUN);
 if(b>0.&&edge>=1.){float h=edge-1.;c+=vec3(.30,.50,.85)*exp(-h*38.)*smoothstep(-.35,.6,lit0)*.55;}
 float tp=1e9;if(q>0.&&b>0.){tp=b-sqrt(q);vec3 p=d*tp-PD,n=p/PR;float l=dot(n,SUN);
  vec3 ax=RN,u=normalize(cross(ax,vec3(0,0,1))),w=cross(u,ax);vec3 s=vec3(dot(n,u),dot(n,ax),dot(n,w));float lat=s.y+.035*(fbm(s*vec3(3.,9.,3.),4)-.5);float band=fbm(vec3(lat*13.,1.7,0.),4),fine=fbm(vec3(s.x*5.+band*3.,lat*46.,s.z*5.),5),storm=fbm(s*vec3(7.,16.,7.)+fine,4);
  vec3 al=mix(vec3(.36,.24,.155),vec3(.72,.60,.46),smoothstep(.3,.62,band));al=mix(al,vec3(.55,.33,.2),smoothstep(.5,.75,fine)*.6);al=mix(al,vec3(.82,.76,.66),smoothstep(.56,.75,storm)*.5);al*=.78+.4*fine;
  float sh=1.;float dn=dot(SUN,RN);float t=-dot(p,RN)/dn;if(t>0.){float r=length(p+SUN*t)/PR;sh=1.-.8*ringd(r);}
  float nv=sat(-dot(n,d));float day=smoothstep(-.06,.28,l);c=al*max(l,0.)*sh*day*1.25;float rim=pow(1.-nv,3.);c+=vec3(.34,.55,.95)*rim*smoothstep(-.12,.5,l)*.85;c+=al*vec3(1.,.45,.2)*exp(-pow((l-.03)/.06,2.))*.09;c*=1.;cover=1.;c+=al*.0016;}
 float dr=dot(d,RN);if(abs(dr)>1e-4){float t=dot(PD,RN)/dr;if(t>0.&&t<tp){vec3 p=d*t-PD;float r=length(p)/PR,a=ringd(r);if(a>0.){float sb=dot(p,SUN),sq=dot(p,p)-sb*sb;float sh=sb<0.?smoothstep(PR*PR*.96,PR*PR*1.02,sq):1.;vec3 rc=mix(vec3(.46,.40,.33),vec3(.75,.70,.62),fbm(vec3(r*14.),3));float ph=.55+.6*pow(sat(dot(d,SUN)*.5+.5),3.);c=mix(c,rc*ph*sh*.95+vec3(.002),a*.92);cover=max(cover,a*.92);}}}
 return c;}
float stars(vec3 d,float s,float thr){vec3 a=abs(d);vec3 f=a.x>a.y&&a.x>a.z?vec3(d.yz/a.x,d.x>0.?1.:2.):a.y>a.z?vec3(d.xz/a.y,d.y>0.?3.:4.):vec3(d.xy/a.z,d.z>0.?5.:6.);vec2 g=f.xy*s,i=floor(g);float o=0.;vec2 r=vec2(h2(i+f.z*71.),h2(i.yx+f.z*37.+9.));float m=h2(i+f.z*13.+3.);if(m>thr){float b=pow((m-thr)/(1.-thr),5.);vec2 q=g-i-(.2+.6*r);float w=max(px*s*.75,.018);o=(.10+3.4*b)*exp(-dot(q,q)/(w*w))*min(1.,pow(.03/w,2.)*1.6);}return o;}
vec3 sky(vec3 d,bool fine){float cv;vec3 p=planet(d,cv);vec3 band=normalize(vec3(.25,.55,-.8));float mw=exp(-pow(dot(d,band)/.33,2.));vec3 bg=vec3(.0016,.0019,.0028);
 float n=fine?fbm(d*3.1+5.,5):.5,n2=fine?fbm(d*7.+n*1.5,4):.5;bg+=mw*(vec3(.011,.0095,.0085)*smoothstep(.3,.75,n)+vec3(.0025,.004,.007)*n2)*(1.-.75*smoothstep(.45,.65,n2)*exp(-pow(dot(d,band)/.1,2.)));
 if(fine){float k=stars(d,95.,.955-.03*mw)+stars(d.zxy,210.,.95-.06*mw)*.55;vec3 tc=mix(vec3(1.,.82,.62),vec3(.72,.84,1.),h3(floor(d*60.)));bg+=tc*k*.85;}
 return bg*(1.-cv)+p;}
`;
export const skyV = `precision highp float;out vec2 q;void main(){vec2 u=vec2(gl_VertexID&1,gl_VertexID>>1)*4.-1.;q=u;gl_Position=vec4(u,1.,1.);}`;
export const skyF = HEAD + SKY + `in vec2 q;uniform mat4 ivp;uniform vec3 eye;out vec4 o;void main(){vec4 a=ivp*vec4(q,1.,1.);vec3 d=normalize(a.xyz/a.w-eye);vec3 c=sky(d,true);float s=dot(d,SUN);float ang=acos(min(s,1.));c+=vec3(1.,.95,.86)*(180.*smoothstep(.0118,.0100,ang)+2.2*exp(-ang*42.)+.10*exp(-ang*9.));o=vec4(min(c,vec3(200.)),1.);}`;
export const envF = HEAD + SKY + `in vec2 q;uniform vec4 X,Y,Z;out vec4 o;void main(){vec3 d=normalize(X.xyz*q.x+Y.xyz*q.y+Z.xyz);vec3 c=sky(d,false);
 // light from the yard itself: warm flood lamps on the gantry to the sides and behind, cold from the far side
 c+=vec3(1.,.72,.42)*(.30*pow(sat(dot(d,normalize(vec3(-.95,.28,.1)))),26.)+.22*pow(sat(dot(d,normalize(vec3(.95,.22,-.1)))),26.))+vec3(.55,.75,1.)*.2*pow(sat(dot(d,normalize(vec3(.1,.35,1.)))),20.);
 c+=vec3(.017,.019,.024)*(.6+.4*d.y);c+=vec3(.05,.045,.04)*pow(sat(dot(d,SUN)*.5+.5),4.);o=vec4(c,1.);}`;

// ---- models ----
// a weld is one unit half tube, drawn as long as its joint and never thinner than a line on the screen; it casts no shadow
const VIN = `layout(location=0)in vec3 aP;layout(location=1)in vec4 aN;layout(location=2)in vec2 aU;layout(location=3)in vec4 aE;layout(location=4)in vec4 aI;layout(location=5)in vec4 aT;layout(location=6)in uint aId;layout(location=7)in int aAt;\n`;
export const modelV = HEAD + ENT + VIN + `uniform mat4 vp;out vec3 vW,vN,vL,vT;out vec2 vU;out vec4 vE;flat out vec4 vI;flat out int vId;
void main(){int e=int(aId)+gl_InstanceID+aAt;vec4 q=T(e,0),p=T(e,1);vId=e;vL=aP;vec3 a=aP;if(T(e,9).w>.5){vec3 h=T(e,3).xyz;float r=clamp((vp*vec4(p.xyz,1.)).w*.0016,.007,.03);if(T(e,6).y<.5)r=.012;a=vec3(aP.x*h.x,h.y+aP.y*r,aP.z*r);}vW=p.xyz+rot(q,a);vN=rot(q,aN.xyz);vU=aU;vE=aE;vI=aI;vT=aT.rgb*aT.rgb;gl_Position=p.w>.5?vp*vec4(vW,1.):vec4(2.,2.,2.,1.);}`;
export const depthV = HEAD + ENT + VIN + `uniform mat4 vp;void main(){int e=int(aId)+gl_InstanceID+aAt;vec4 q=T(e,0),p=T(e,1);gl_Position=p.w>.5&&T(e,9).w<.5?vp*vec4(p.xyz+rot(q,aP),1.):vec4(2.,2.,2.,1.);}`;
export const depthF = `precision highp float;void main(){}`;
export const preV = HEAD + ENT + VIN + `uniform mat4 vp;uniform mat4 view;out vec3 vN;out float vZ;void main(){int e=int(aId)+gl_InstanceID+aAt;vec4 q=T(e,0),p=T(e,1);vec3 w=p.xyz+rot(q,aP);vN=mat3(view)*rot(q,aN.xyz);vZ=-(view*vec4(w,1.)).z;gl_Position=p.w>.5&&T(e,9).w<.5?vp*vec4(w,1.):vec4(2.,2.,2.,1.);}`;
/** The box around a block of a giant, drawn only to ask whether it would show. */
export const boxV = HEAD + `layout(location=0)in vec3 aP;uniform mat4 vp;uniform vec3 lo,hi;void main(){gl_Position=vp*vec4(mix(lo,hi,aP),1.);}`;
export const boxF = `precision mediump float;out vec4 o;void main(){o=vec4(1);}`;
export const preF = `precision highp float;in vec3 vN;in float vZ;out vec4 o;void main(){vec3 n=normalize(gl_FrontFacing?vN:-vN);o=vec4(n,vZ);}`;

const LIGHT = `
uniform vec3 eye;uniform mat4 sm[3];uniform vec3 smt;uniform sampler2DArrayShadow sunMap;uniform mat4 lampM;uniform sampler2DShadow lampMap;uniform vec3 lampP,lampD;uniform vec4 lampC;
uniform sampler3D volA,volB;uniform vec3 volLo,volInv;uniform vec3 volCell;
#ifdef BIG
uniform sampler3D farA,farB;uniform vec3 farLo,farInv,farCell;
#endif
uniform samplerCube env;uniform vec4 lp[NL],lc[NL],ld[NL],lo[NL],hi[NL];uniform int ln;
float pcf(vec3 c,float l){vec2 s=c.xy*2048.*SMS+.5,b=floor(s),f=s-b;vec2 u=1./vec2(2048.*SMS);b=(b-.5)*u;float r=0.;
#if QUAL>1
 vec2 w0=4.-3.*f,w1=vec2(7.),w2=1.+3.*f,o0=(3.-2.*f)/w0-2.,o1=(3.+f)/w1,o2=f/w2+2.;
 r+=w0.x*w0.y*texture(sunMap,vec4(b+vec2(o0.x,o0.y)*u,l,c.z));r+=w1.x*w0.y*texture(sunMap,vec4(b+vec2(o1.x,o0.y)*u,l,c.z));r+=w2.x*w0.y*texture(sunMap,vec4(b+vec2(o2.x,o0.y)*u,l,c.z));r+=w0.x*w1.y*texture(sunMap,vec4(b+vec2(o0.x,o1.y)*u,l,c.z));r+=w1.x*w1.y*texture(sunMap,vec4(b+vec2(o1.x,o1.y)*u,l,c.z));r+=w2.x*w1.y*texture(sunMap,vec4(b+vec2(o2.x,o1.y)*u,l,c.z));r+=w0.x*w2.y*texture(sunMap,vec4(b+vec2(o0.x,o2.y)*u,l,c.z));r+=w1.x*w2.y*texture(sunMap,vec4(b+vec2(o1.x,o2.y)*u,l,c.z));r+=w2.x*w2.y*texture(sunMap,vec4(b+vec2(o2.x,o2.y)*u,l,c.z));return r/144.;
#else
 vec2 w0=3.-2.*f,w1=1.+2.*f,o0=(2.-f)/w0-1.,o1=f/w1+1.;r+=w0.x*w0.y*texture(sunMap,vec4(b+vec2(o0.x,o0.y)*u,l,c.z));r+=w1.x*w0.y*texture(sunMap,vec4(b+vec2(o1.x,o0.y)*u,l,c.z));r+=w0.x*w1.y*texture(sunMap,vec4(b+vec2(o0.x,o1.y)*u,l,c.z));r+=w1.x*w1.y*texture(sunMap,vec4(b+vec2(o1.x,o1.y)*u,l,c.z));return r/16.;
#endif
}
float sunlit(vec3 p,vec3 n){for(int i=0;i<3;i++){vec3 c=(sm[i]*vec4(p+n*smt[i],1.)).xyz*.5+.5;vec2 e=abs(c.xy-.5);if(max(e.x,e.y)<.485&&c.z<1.)return pcf(c,float(i));}return 1.;}
float lampsh(vec3 p,vec3 n){vec4 c=lampM*vec4(p+n*.02,1.);if(c.w<=0.)return 0.;vec3 q=c.xyz/c.w*.5+.5;float r=0.;vec2 u=vec2(1.3/1024.);
#if QUAL>1
 for(int i=0;i<4;i++)r+=texture(lampMap,vec3(q.xy+(vec2(i&1,i>>1)*2.-1.)*u*.75,q.z-.00004))*.25;
#else
 r=texture(lampMap,vec3(q.xy,q.z-.00005));
#endif
 return r;}
float cone(vec3 p,out vec3 l){l=lampP-p;float d2=dot(l,l);l/=sqrt(d2);float c=dot(-l,lampD);float s=smoothstep(.80,.97,c);return s*(.75+.25*smoothstep(.955,.985,c))*(1.+.08*sin(acos(min(c,1.))*70.))/(d2+.6);}
`;
export const modelF = HEAD + ENT + LIGHT + `
uniform sampler2DArray texA,texN;uniform sampler2D cutsT,ink,aoT;uniform vec2 aoS;uniform float time,near;uniform int baseJ;uniform vec4 bayP[3],bayD[3];uniform mat4 view;uniform float scanT,viewmodel,refl;uniform vec4 clipP;uniform sampler2DArray mirT;uniform int mirE[5];uniform mat4 mirM[5];
in vec3 vW,vN,vL,vT;in vec2 vU;in vec4 vE;flat in vec4 vI;flat in int vId;out vec4 o;
vec3 bump;float seed,crk=0.;vec2 shard=vec2(0);vec2 dUx,dUy;
vec4 A(float l,vec2 u){return textureGrad(texA,vec3(u,l),dUx,dUy);}
// two looks at the same map at unlike scale and turn, so no repeat can be seen
vec4 S(float l,vec2 u,float s,float b){u=u*s+seed*vec2(3.17,1.73);vec2 dx=dFdx(vU)*s,dy=dFdy(vU)*s;vec4 a=textureGrad(texA,vec3(u,l),dx,dy);vec2 n=textureGrad(texN,vec3(u,l),dx,dy).xy-.502;
#if QUAL>0
 mat2 r=mat2(.8,.6,-.6,.8)*.37;vec2 v=r*u+.37;vec4 c=textureGrad(texA,vec3(v,l),r*dx,r*dy);a=vec4(mix(a.rgb,c.rgb,.42),a.a);
#endif
 bump.xy+=n*2.*b;return a;}
float D(vec3 n,vec3 h,float a){float d=sat(dot(n,h));float k=d*d*(a*a-1.)+1.;return a*a/(PI*k*k);}
vec3 brdf(vec3 n,vec3 v,vec3 l,vec3 al,vec3 f0,float r){float nl=sat(dot(n,l));if(nl<=0.)return vec3(0);vec3 h=normalize(v+l);float a=max(r*r,.0025),nv=abs(dot(n,v))+1e-4,k=a*.5;float g=.25/((nl*(1.-k)+k)*(nv*(1.-k)+k));vec3 f=f0+(1.-f0)*pow(1.-sat(dot(v,h)),5.);return (al/PI*(1.-f)+f*min(D(n,h,a)*g,60.))*nl;}
vec3 envb(vec3 f0,float r,float nv){vec4 c=r*vec4(-1.,-.0275,-.572,.022)+vec4(1.,.0425,1.04,-.04);float a=min(c.x*c.x,exp2(-9.28*nv))*c.x+c.y;vec2 k=vec2(-1.04,1.04)*a+c.zw;return f0*k.x+k.y;}
float band(float x,float w){float f=fwidth(x)+1e-5;return sat((w-abs(x))/f+.5);}
void main(){
 int m=int(vI.x+.5),fl=int(vI.w+.5);float wear=vI.y/255.,bao=vI.z/255.;vec4 st=T(vId,6),t1=T(vId,2);seed=t1.w;vec4 hb=T(vId,3);dUx=dFdx(vU);dUy=dFdy(vU);
 if(dot(clipP.xyz,vW)+clipP.w<0.)discard;
 vec3 N=normalize(vN);if(!gl_FrontFacing)N=-N;vec3 V=normalize(eye-vW);float dist=length(eye-vW);
 // pieces being fed to a bay vanish behind its rollers
 float clipd=9.;if(hb.w>-.5){int k=int(hb.w+.5);clipd=dot(vW-bayP[k].xyz,bayD[k].xyz)+bayP[k].w;if(clipd<0.)discard;}
 vec3 al=vT,em=vec3(0);float ro=.6,me=0.,cav=1.,alpha=1.;bump=vec3(0,0,1);bool joint=vId<baseJ;
 float e=min(min(vE.x,vE.y),min(vE.z,vE.w));vec2 u=vU;if((fl&${F.TURN})!=0)u=vU.yx;
 float nz=texture(texA,vec3(vU*.11+seed,3.)).r;
 bool cln=(fl&${F.CLEAN})!=0;bool paint=m==${M.PAINT}||m==${M.HAZARD}||m==${M.TREAD};
 if(paint){
  vec4 p,s;if(m==${M.TREAD}){p=S(7.,vU,.9,1.3);al=mix(vT,vec3(.34),smoothstep(.35,.8,p.b));}else p=S(0.,u,.5,.55);
  if(m==${M.HAZARD}){float f=fract((vU.x+vU.y)*4.2);float w=fwidth((vU.x+vU.y)*4.2);al=mix(al,vec3(.017),smoothstep(.5-w,.5+w,f)*smoothstep(1.+.001,1.-w*2.,f));}
  // sun-faded and uneven coat
  al*=mix(.72,1.28,p.r);al=mix(al,vec3(dot(al,vec3(.33)))*1.15+.02,.22*smoothstep(.35,.8,nz));ro=mix(.38,.78,p.g);
  float kind=fract(seed*7.31),ew=(smoothstep(.06,.0,e)*.34+smoothstep(.010,.0,e)*.30)*(.35+1.1*smoothstep(.3,.7,nz));float w=wear*wear*.34+ew*(.35+wear)+(nz-.5)*.34*wear;float c=p.b-(1.-w);if(m==${M.TREAD})c=p.b*.6+w*.7-.75;float fw=.02;float chip=smoothstep(0.,fw,c),prim=smoothstep(-.05,-.05+fw,c);
  vec4 g=texture(texA,vec3(vU*.43+seed*1.3,3.));
  vec4 r=texture(texA,vec3(vU*.6+seed,2.));
  float rust=smoothstep(.38,.66,r.b+wear*.26-.22+(kind-.5)*.5+(nz-.5)*.6);vec3 rc=mix(vec3(.10,.035,.014),vec3(.34,.13,.045),r.r);
  vec3 bare=mix(vec3(.42,.41,.39)*(.6+.6*r.r),rc,rust);al=mix(al,al*.55+vec3(.075,.05,.035),prim*(1.-chip)*.8);al=mix(al,bare,chip);ro=mix(ro,mix(.36,.88,rust),chip);me=chip*(1.-rust);bump.xy+=(texture(texN,vec3(vU*.6+seed,2.)).xy-.502)*chip*rust*1.6;
  // rust bleeding out of the chips, and dirt that ran before the yard stripped the ship of air
  float near=smoothstep(-.16,0.,c)*(1.-chip);al=mix(al,rc,near*.45*rust);
  float run=g.b*g.b;al=mix(al,al*vec3(.36,.32,.28),run*(.35+.5*wear));ro=mix(ro,.85,run*.6);float dirt=smoothstep(.35,.95,g.r+.35*(1.-bao))*(.22+.35*wear);al=mix(al,vec3(.055,.048,.04),dirt*.75);ro=mix(ro,.9,dirt*.6);
  // old splashes: faint, only here and there, and many a part has none, for the same few discs come round every two metres
  float spot=smoothstep(.62,.95,g.g)*smoothstep(.5,.78,nz)*max(0.,fract(seed*5.13)*1.6-.6);if(cln)spot*=.2;al*=1.-.42*spot;
 }else if(m==${M.STEEL}||m==${M.DARK}||m==${M.RUST}||m==${M.COPPER}){
  vec4 s=S(1.,u,.7,.5),r=texture(texA,vec3(vU*.55+seed,2.)),g=texture(texA,vec3(vU*.5+seed,3.));me=1.;ro=mix(.24,.62,s.g);al=vT*mix(.6,1.3,s.r);
  if(m==${M.DARK}){me=.75;ro=mix(.42,.78,s.g);al=vT*mix(.55,1.35,s.r);float k=smoothstep(.03,0.,e)*wear;al=mix(al,vec3(.42),k*smoothstep(.35,.6,s.b)*.8);me=mix(me,1.,k);}
  float rust=smoothstep(.62,.82,r.b+(wear-.5)*.45+(nz-.5)*.5+(m==${M.RUST}?.5:0.));vec3 rc=mix(vec3(.09,.032,.013),vec3(.32,.12,.04),r.r);
  if(cln)rust*=.12;
  if(m==${M.COPPER}){rust=smoothstep(.68,.95,g.r+(wear-.5)*.3+.25*(1.-bao))*.75;rc=mix(vec3(.09,.17,.14),vec3(.20,.36,.29),r.r);al*=mix(vec3(1),vec3(.62,.5,.55),smoothstep(.4,.7,r.b)*.7);}
  al=mix(al,rc,rust);me*=1.-rust*.95;ro=mix(ro,.88,rust);float d=smoothstep(.4,.95,g.r+.4*(1.-bao))*.55;al=mix(al,vec3(.04,.035,.03),d*.7);me*=1.-d*.7;ro=mix(ro,.85,d*.7);al*=1.-.4*g.b*g.b;
 }else if(m==${M.RUBBER}||m==${M.CLOTH}){vec4 s=S(5.,u,m==${M.CLOTH}?2.4:1.3,.8);al=vT*mix(.6,1.5,s.r);ro=mix(.6,.95,s.g);if((fl&${F.QUILT})!=0){vec2 q=vec2(vU.x+vU.y,vU.x-vU.y)/.2,f=fract(q)-.5;float ln=smoothstep(.40,.49,max(abs(f.x),abs(f.y)));al*=1.12-.62*ln-.5*dot(f,f);bump.xy+=vec2(f.x+f.y,f.x-f.y)*.75*(1.-ln);}if(m==${M.CLOTH}){float w=.5+.25*sin(vU.x*900.)*sin(vU.y*900.);al*=.8+.3*w;ro=.95;}al=mix(al,vec3(.09,.085,.075),smoothstep(.5,1.,nz)*.4);}
 else if(m==${M.FOIL}){vec4 s=S(4.,u,.8,1.5);me=.95;al=vT*mix(.55,1.25,s.r);ro=mix(.16,.42,s.g);cav=mix(1.,.55,s.b*s.b);}
 else if(m==${M.MIRROR}){me=1.;al=vec3(.93,.95,.96);ro=mix(.28,.05,smoothstep(0.,.04,e));
  // broken glass: each shard leans its own way, with a pale edge where it has come apart
  if(wear>.1){float z=clamp(max(hb.x,hb.z)*.5,.16,.5);vec2 q=vL.xz/z+seed*7.;q+=.22*vec2(sin(q.y*2.3),sin(q.x*2.9));vec2 g=floor(q),f=q-g,id=g;float a=9.,b=9.;for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 o=vec2(x,y),c=o+vec2(h2(g+o),h2(g.yx+o.yx+31.))-f;float d=dot(c,c);if(d<a){b=a;a=d;id=g+o;}else if(d<b)b=d;}
   float d=(sqrt(b)-sqrt(a))*z,fw=fwidth(vL.x)+fwidth(vL.z);crk=smoothstep(.007+fw,.002,d);shard=(vec2(h2(id+3.),h2(id.yx+17.))-.5)*.16;ro=mix(ro,.7,crk);}}
 else if(m==${M.LEAF}){vec2 q=vU*2.-1.;float sh=q.x*q.x*(1.6+q.y)+q.y*q.y;if(sh>1.)discard;al=vT*(.75+.5*nz);al=mix(al,vec3(.28,.17,.05),smoothstep(.55,.8,nz)*.6);al*=1.-.3*band(q.x,.06);ro=.55;}
 else if(m==${M.WOOD}){vec4 s=S(1.,u,.8,.6);al=vT*mix(.5,1.4,s.r);ro=mix(.4,.7,s.g);float k=smoothstep(.03,0.,e);al=mix(al,vT*1.7,k*.5);}
 else if(m==${M.SOIL}||m==${M.ROCK}){vec4 s=S(2.,u,m==${M.ROCK}?.16:.9,1.8),s2=S(2.,u,1.3,1.);al=vT*mix(.35,1.5,s.r)*mix(.6,1.3,s2.r);ro=.93;}
 else if(m==${M.CUT}){ // a torch-cut edge: skin, foam and liner in layers, all crusted with slag
  vec4 s=S(6.,vU,2.2,1.6);float w=min(vE.x+vE.y,vE.z+vE.w);bool x=vE.x+vE.y<vE.z+vE.w;float d=x?min(vE.x,vE.y):min(vE.z,vE.w);float skin=smoothstep(.026,.02,d);vec3 core=mix(vec3(.16,.13,.09),vec3(.30,.25,.16),s.r);float comb=.5+.5*sin((x?vU.y:vU.x)*240.);core*=.55+.6*comb;bool thick=w>.07;al=thick?mix(core,vec3(.30,.27,.25)*(.5+s.r),skin):vec3(.30,.27,.25)*(.4+s.r);me=thick?skin*.8:.8;ro=mix(.75,.35,skin*s.a);cav=mix(.5,1.,s.a);}
 else if(m==${M.SEAM}){ // the weld itself. The bead opens from one side to the other as it is cut
  vec4 w=T(vId,7);float x=vL.x/max(hb.x,.01)*.5+.5;vec4 s=S(6.,vU,3.,1.5);float ripple=.5+.5*sin(vL.x*190.+sin(vL.y*40.));al=mix(vec3(.33,.30,.28),vec3(.52,.49,.45),s.r)*(.55+.45*ripple);me=.9;ro=mix(.34,.6,s.g);bump.x+=cos(vL.x*190.)*.35;
  float f=w.y-x;float cutd=w.w>.5?smoothstep(-.01,.015,f)*step(.004,w.y):1.;al=mix(al,vec3(.05,.045,.045)*(.5+s.r),cutd);ro=mix(ro,.85,cutd);float hot=w.w>.5?cutd*exp(-max(f,0.)*3.4)+exp(-abs(f)*22.)*step(.004,w.y):T(vId,4).x;em+=heat(hot*(.55+.5*s.r));
 }else if(m==${M.WELD}){ // the line where two parts are grown together: fine lit dashes, unseen from far off; burned cells are a dark hot scar
  vec4 c=T(vId,8);float u=clamp(vL.x*.5+.5,0.,.9999)*c.z;int k=int(u);bool whole=k<24?((int(c.x)>>k)&1)==1:((int(c.y)>>(k-24))&1)==1;float d=gl_FragCoord.w>0.?1./gl_FragCoord.w:0.;
  if(whole&&st.y>.5){float near=1.-smoothstep(6.5,11.,d);
#ifdef BIG
   // a giant has thousands: only those in reach, and those round the middle of the view
   near=max(1.-smoothstep(1.6,3.2,dist),(1.-smoothstep(.03,.12,length(cross(V,vec3(view[0].z,view[1].z,view[2].z)))))*(1.-smoothstep(7.,11.,dist)));
#endif
   if(st.w>-.5)near=max(near,.8);near=max(near,step(.2,st.z));if(near<.04)discard;vec4 b=T(vId,10);bool take=st.z>.5&&abs(vL.x*.5+.5-b.x)<=b.y+.004;float dash=take?1.:step(fract(u*.5),.72);if(dash<.5)discard;em=vT*(take?7.:st.z>.1?3.2:1.7)*near;al=vT*.1;ro=.4;}
  else{al=vec3(.03,.026,.024)*(.6+nz);ro=.8;me=.4;em=heat(T(vId,4).x*(.7+.3*nz));}
 }else if(m==${M.CELL}){ // cells of blue-black silicon under glass, with thin silver lines across them
  vec2 c=vU/.156,f=abs(fract(c)-.5),w=max(fwidth(c),vec2(.001));float gap=max(smoothstep(.478-w.x,.478+w.x,f.x),smoothstep(.478-w.y,.478+w.y,f.y));float cr=smoothstep(.90-w.x,.90+w.x,f.x+f.y);gap=max(gap,cr);float bus=max(band(abs(f.x-.17)*.156,.0011),band(abs(f.x-.42)*.156,.0007));float id=h2(floor(c)+seed);vec4 g=texture(texA,vec3(vU*.31+seed,3.));al=vT*(.55+.9*id)*(.7+.6*nz);al=mix(al,vec3(.16,.165,.17),bus*.6*(1.-gap));al=mix(al,vec3(.055,.058,.062),gap*.85);float dust=smoothstep(.3,.95,g.r+.2*nz)*.38;al=mix(al,vec3(.06,.055,.046),dust);float run=g.b*g.b;al*=1.-.5*run;ro=mix(.13,.5,max(dust,gap*.7));me=.0;bump.xy+=(vec2(id,h2(floor(c)+seed+7.))-.5)*.03;float dead=step(.985,id);al=mix(al,vec3(.02),dead);ro=mix(ro,.7,dead);
 }else if(m==${M.HOLE}){al=vec3(.012);ro=.95;cav=bao;}
 else if(m==${M.LAMP}){em=vT*(viewmodel>.5?3.:7.)*(.35+.65*step(.5,1.));al=vec3(.1);ro=.3;}
 // copper from liquid (st.y = 1) to solid (0): the crust closes over, and the last light is in the cracks
 else if(m==${M.MELT}){float k=st.y;vec3 q=vL*3.1;float a=fbm(q+vec3(0,0,time*.02*k),4),b=fbm(q*1.7+a*2.2,4),r=abs(b-.47),c=smoothstep(.055*(.35+.65*k),.0,r),e=smoothstep(.2,.0,r)*k,pool=smoothstep(.93,1.,k)*smoothstep(.44,.6,a);float t=k>.012?sat(max(c*(.4+.42*k),max(e*.36,pool*.62))):0.;em+=heat(t)*.55;al=mix(vT*.55,vT*.12+.012,smoothstep(.32,.6,a+.25*k));me=.7*(1.-.8*k);ro=.45+.4*a;if(k<=.012){float sc=smoothstep(.40,.60,b),br=smoothstep(.52,.68,a);al=mix(vT*vec3(1.25,1.05,.95),vec3(.085,.035,.03),sc*.85);al=mix(al,vec3(.16,.05,.07),br*.35);ro=mix(.30,.8,sc);me=.9-.6*sc;}if(k<-.5){al=vec3(.006);me=0.;ro=.95;}}
 else if(m==${M.TELL}){float k=joint?st.y:st.y;int role=int(T(vId,9).y+.5);if(role==2||role==3)k=step(.05,T(vId,9).x);if(role==1)k=.6;bool cold=role==14||role==15;if(cold&&!joint){float c=T(vId,9).x;k=vU.x>29.5?step(vU.x-30.,c)*step(.001,c):vU.x>19.5?step(vU.x-20.,c):step(vU.x-10.,st.y)*step(.001,c);}if(joint){float p=T(vId,7).y;k*=1.+st.z*1.6+.0*p;}else k=max(k,.02);float bl=joint?.80+.20*sin(time*2.6+vW.x+vW.z):1.;em=vT*(joint?3.4:3.)*k*bl;al=cold&&!joint&&k<.5?vT*.02+.004:vT*.12+.01;ro=.25;}
 else if(m==${M.SCREEN}){vec2 q=fract(vU)-.5;float id=floor(vU.x+.001);float on=.9;vec2 g=fract(vU*vec2(1.,1.));float row=floor(g.y*11.);float w=h2(vec2(row,id+floor(time*.23+id*.3)));float tx=step(.12,fract(g.y*11.))*step(fract(g.y*11.),.62)*step(.08,g.x)*step(g.x,.12+.75*w)*step(h2(floor(vec2(g.x*34.,row))+id),.8);float gr=band(g.y-.35-.12*sin(g.x*14.+time*1.3+id)*sin(g.x*5.),.012)*step(1.,mod(id,3.));tx=mod(id,3.)>1.5?tx:mix(tx*step(.62,g.y),1.,gr);float ed=smoothstep(0.,.05,.5-abs(q.x))*smoothstep(0.,.05,.5-abs(q.y));em=vT*(.05+1.5*tx)*ed*(.85+.15*sin(gl_FragCoord.y*2.))*on;al=vec3(.015);ro=.12;}
 else if(m==${M.EMBER}){vec3 d=normalize(vL);float a=fbm(d*3.+vec3(0,time*.05,0),4),b=fbm(d*8.+a*3.-time*.09,4);float c=pow(sat(1.-abs(b-.5)*4.5),2.);float g=st.y;em=mix(vec3(.5,.035,.004),vec3(1.,.42,.08),c)*(.5+c*3.+a)*(.25+g*g*2.6);em=mix(em,vec3(1.,.8,.5)*10.*g,smoothstep(.75,1.9,g)*c);al=vec3(.05);ro=.8;}
 else if(m==${M.DECAL}){vec4 p=S(0.,vU*0.+vL.xz+vL.y,.7,.3);float k=texture(ink,vU).r;float fw=fwidth(k)+.02;float worn=smoothstep(.93,.80,p.b*.9+.12*(nz));alpha=smoothstep(.45-fw*.5,.45+fw*.5,k)*mix(.15,1.,worn);if(alpha<.03)discard;al=vT*mix(.7,1.15,p.r);ro=.62;}
 // rows of fastenings and joints between sheets
#if QUAL>0
 if((fl&${F.RIVET})!=0&&dist<26.&&e<.2){float fade=smoothstep(26.,12.,dist);vec2 c;bool ok=false;if(min(vE.x,vE.y)<min(vE.z,vE.w)){c=vec2(min(vE.x,vE.y)-.036,vE.z);ok=vE.w>.05&&vE.z>.05&&vE.x+vE.y>.22;}else{c=vec2(min(vE.z,vE.w)-.036,vE.x);ok=vE.x>.05&&vE.y>.05&&vE.z+vE.w>.22;}
  if(ok){c.y=mod(c.y,.11)-.055;float d=length(c),r=.0105;float in_=smoothstep(r,r*.72,d)*fade;float ring=smoothstep(r*2.1,r,d)*(1.-in_)*fade;cav*=1.-.55*ring;al=mix(al,al*1.25+.02,in_*.5);ro=mix(ro,ro*.8,in_);if(d<r*1.2){vec2 g=c/r;float s=min(vE.x,vE.y)<min(vE.z,vE.w)?(vE.x<vE.y?1.:-1.):(vE.z<vE.w?1.:-1.);bump.xy+=(min(vE.x,vE.y)<min(vE.z,vE.w)?vec2(g.x*s,g.y):vec2(g.y,g.x*s))*.75*fade;}}}
 if((fl&${F.LINES})!=0){vec2 k=(vU+vec2(.31,.17)*seed)/vec2(1.24,1.78);vec2 f=abs(fract(k)-.5)*vec2(1.24,1.78);vec2 w=max(fwidth(vU),vec2(.0035));vec2 g=smoothstep(w+.0025,w*0.+.0008,f)*sat(.006/w);float l=max(g.x,g.y);cav*=1.-.7*l;al*=1.-.55*l;float lip=max(smoothstep(.05,.0,f.x),smoothstep(.05,.0,f.y));al*=1.-.12*lip*nz;float pid=h2(floor(k+.5)+seed);al*=.90+.2*pid;ro=clamp(ro+(pid-.5)*.12,.05,1.);}
#endif
 // faces the torch has been across
 vec4 h0=T(vId,4),h5=T(vId,5);if(!joint){int bits=int(st.x+.5);int nc=int(T(vId,7).z+.5);if(nc>0||bits!=0||h0.x+h0.y+h0.z+h0.w+h5.x+h5.y>.001){vec4 pe=T(vId,8);float z=vL.z/max(hb.z,.01)*.5+.5;float x0=mix(pe.x,pe.z,z),x1=mix(pe.y,pe.w,z);float dd[6]=float[6](vL.x-x0,x1-vL.x,vL.y+hb.y,hb.y-vL.y,vL.z+hb.z,hb.z-vL.z);float hh[6]=float[6](h0.x,h0.y,h0.z,h0.w,h5.x,h5.y);float j=(nz-.5)*.05+(texture(texA,vec3(vU*2.,6.)).r-.5)*.03;for(int i=0;i<6+nc;i++){vec4 pl=i<6?vec4(0):T(vId,4+i);float hi=i<6?hh[i]:pl.w,d=max(0.,(i<6?dd[i]:pl.z-pl.x*vL.x-pl.y*vL.z)+j);if(hi>0.)em+=heat(hi*exp(-d*(30.-10.*hi))*.95);if((i>5||(bits>>i&1)==1)&&m!=${M.CUT}){float s=exp(-d*9.);al=mix(al,vec3(.02,.017,.016),s*.85);float tint=exp(-pow((d-.10)*16.,2.));al=mix(al,vec3(.16,.09,.20)+vec3(.25,.12,0.)*step(.1,d),tint*.35);ro=mix(ro,.8,s);}}}
  // scorched lines left on plates beside a cut
  vec4 cr=T(vId,7);for(int k=0;k<2;k++){float r=k==0?cr.x:cr.y;if(r<-.5)continue;int y=int(r+.5);vec2 a=texelFetch(cutsT,ivec2(0,y),0).rg,b=texelFetch(cutsT,ivec2(1,y),0).rg,e=texelFetch(cutsT,ivec2(2,y),0).rg;float u=vL.z*a.x-vL.x*a.y,end=smoothstep(0.,.12,min(u-e.x,e.y-u));if(end<=0.)continue;float d=abs(vL.x*a.x+vL.z*a.y-b.x)+(texture(texA,vec3(vU*3.,6.)).r-.5)*.012,wd=.009*end,sl=smoothstep(wd+.004,wd,d)*end;al=mix(al,vec3(.015),max(sl,exp(-d*26.)*.5*end));ro=mix(ro,.9,sl);me*=1.-sl;em+=heat(b.y*end*exp(-max(d-wd,0.)*42.)*1.05);}
  em+=heat(h5.w*.75)*.5+vec3(1.,.35,.1)*h5.z*.25;
  // a full vessel soaks heat into its shell; it fades as the metal drains or sets
  if(int(T(vId,9).y+.5)==29&&st.y>.012&&m!=${M.MELT}){float q=S(3.,vU,.55,.4).r;em+=heat(st.y*(.07+.30*smoothstep(.25,.75,q)*nz+.30*exp(-min(min(vE.x,vE.y),min(vE.z,vE.w))*13.)));}}
 else{float hj=T(vId,7).w>.5?T(vId,7).y*.75:h0.x;em+=heat(hj*exp(-abs(vL.z)*26.)*.95)*(m==${M.SEAM}?0.:1.);}
 if(hb.w>-.5)em+=vec3(1.,.55,.2)*exp(-clipd*9.)*1.5;
 // surface frame from how the pattern lies on screen
 vec3 dx=dFdx(vW),dy=dFdy(vW);vec3 G=N;vec2 ux=dUx,uy=dUy;if((fl&${F.TURN})!=0){ux=ux.yx;uy=uy.yx;}vec3 r1=cross(dy,N),r2=cross(N,dx);float dt=dot(dx,r1);vec3 tu=(r1*ux.x+r2*uy.x)*sign(dt),tv=(r1*ux.y+r2*uy.y)*sign(dt);float im=max(dot(tu,tu),dot(tv,tv));if(im>1e-12){im=inversesqrt(im);float far=1./(1.+dist*.03);N=normalize(N+(tu*im*bump.x+tv*im*bump.y)*far*(gl_FrontFacing?1.:-1.));}
 if(crk>0.||shard.x!=0.){vec4 q=T(vId,0);N=normalize(N+rot(q,vec3(shard.x,0.,shard.y)));}
 // widen highlights where the surface turns within a pixel
 vec3 nd=fwidth(N);ro=sqrt(sat(ro*ro+min(dot(nd,nd)*.35,.2)));ro=max(ro,.06);
 al=max(al,vec3(.004));vec3 f0=mix(vec3(.04),al,me);al*=1.-me;float nv=abs(dot(N,V));cav*=mix(.55,1.,bao);
 // indirect light: how much sky this spot sees, and what bounces
#ifdef BIG
 // near the player the fine volume, further off the coarse one
 float vis=1.;vec3 bent=N,bou=vec3(.012,.012,.013);if(viewmodel<.5){vec3 vc=(vW+G*volCell.x*.95-volLo)*volInv,fc=(vW+G*farCell.x*.6-farLo)*farInv;vec3 ed=min(vc,1.-vc),fd=min(fc,1.-fc);float k=smoothstep(0.,.12,min(ed.x,min(ed.y,ed.z))),inside=max(k,smoothstep(0.,.03,min(fd.x,min(fd.y,fd.z))));vec4 a=mix(texture(farA,fc),texture(volA,vc),k),b=mix(texture(farB,fc),texture(volB,vc),k);if(a.a>.04){vec3 q=a.rgb/a.a;vec3 bn=(b.rgb/a.a)*2.-1.;float s=sat(b.a/a.a);vis=mix(1.,s,inside);bent=normalize(mix(N,bn,.55*inside)+1e-4);bou=mix(bou,q*q*2.,inside);}else vis=mix(1.,.15,inside);}
#else
 vec3 vc=(vW+G*volCell.x*.95-volLo)*volInv;float vis=1.;vec3 bent=N,bou=vec3(.012,.012,.013);vec3 ed=min(vc,1.-vc);float inside=smoothstep(0.,.03,min(ed.x,min(ed.y,ed.z)));if(inside>0.&&viewmodel<.5){vec4 a=texture(volA,vc),b=texture(volB,vc);if(a.a>.04){vec3 q=a.rgb/a.a;vec3 bn=(b.rgb/a.a)*2.-1.;float s=sat(b.a/a.a);vis=mix(1.,s,inside);bent=normalize(mix(N,bn,.55*inside)+1e-4);bou=mix(bou,q*q*2.,inside);}else{vis=mix(1.,.15,inside);}}
#endif
 if(viewmodel>.5){vec3 c=(eye-volLo)*volInv;if(all(greaterThan(c,vec3(0)))&&all(lessThan(c,vec3(1)))){vec4 a=texture(volA,c),b=texture(volB,c);if(a.a>.04){vis=sat(b.a/a.a);vec3 q=a.rgb/a.a;bou=q*q*2.;}}}
 float ao=1.;
#if QUAL>0
 if(viewmodel<.5&&refl<.5){vec2 g=gl_FragCoord.xy*aoS;float vz=-(view*vec4(vW,1.)).z;vec2 ts=vec2(textureSize(aoT,0));vec2 q=g*ts-.5,f=fract(q);ivec2 i=ivec2(floor(q));float s=0.,w=1e-4;for(int k=0;k<4;k++){ivec2 d=ivec2(k&1,k>>1);vec2 t=texelFetch(aoT,clamp(i+d,ivec2(0),ivec2(ts)-1),0).rg;float b=(d.x==1?f.x:1.-f.x)*(d.y==1?f.y:1.-f.y)+.001;b*=1./(1.+60.*abs(t.g-vz)/vz);s+=t.r*b;w+=b;}ao=s/w;}
#endif
 float occ=ao*cav;vec3 amb=textureLod(env,bent,5.5).rgb*1.5;vec3 col=al*(amb*vis*mix(.45,1.,sat(dot(bent,N)*.5+.5))*2.+bou*1.6)*occ;
 vec3 R=reflect(-V,N);float so=sat(pow(nv+occ,exp2(-16.*ro-1.))-1.+occ)*sat(vis*1.25+.0);vec3 er=textureLod(env,R,ro*(1.9-.7*ro)*5.2).rgb*1.35;
 // polish shows the ship. The largest few mirrors have a true picture; the rest walk the light volume until something solid
 if(m==${M.MIRROR}){int k=-1;if(refl<.5)for(int i=0;i<5;i++)if(mirE[i]==vId)k=i;vec4 c4=k<0?vec4(0.):mirM[k]*vec4(vW+R*3.,1.);so=1.;vis=1.;
  if(c4.w>0.)er=texture(mirT,vec3(clamp(c4.xy/c4.w*.5+.5,.003,.997),float(k))).rgb;
  else{float s=volCell.x*(1.25+.3*ign(gl_FragCoord.xy)),st=volCell.x*.5,hit=0.;vec3 c=vec3(0);for(int i=0;i<44;i++){vec3 q=(vW+R*s-volLo)*volInv;if(any(lessThan(q,vec3(0)))||any(greaterThan(q,vec3(1))))break;float a=textureLod(volA,q,0.).a;if(a<.45){vec3 w=vW+R*(s-st*1.7);vec4 b=textureLod(volA,(w-volLo)*volInv,0.);vec3 k=b.a>.04?b.rgb/b.a:vec3(.1);c=k*k*(1.+.7*sunlit(w,vec3(0)));hit=1.;break;}s+=st;st*=1.05;}er=mix(er,c,hit);}
  er=mix(er,vec3(.5,.55,.56)*(amb*2.+bou*4.),crk);}
 col+=envb(f0,ro,nv)*(er*so+bou*(1.-vis)*.9*occ);
 // sun, helmet lamp, work lamps, torch and fires
 float nls=dot(G,SUN);if(nls>-.05||m==${M.LEAF}){float s=viewmodel>.5?sunlit(eye,vec3(0)):sunlit(vW,G);if(s>0.){col+=brdf(N,V,SUN,al,f0,ro)*SUNCOL*s;if(m==${M.LEAF})col+=al*sat(-dot(N,SUN))*.25*SUNCOL*s;}}
 vec3 l;float k=viewmodel>.5?.10*sat(dot(N,normalize(lampP-vW))+.3):cone(vW,l);if(lampC.w>0.&&k>0.){if(viewmodel>.5)l=normalize(lampP-vW);float s=viewmodel>.5?1.:lampsh(vW,G);if(s>0.)col+=brdf(N,V,l,al,f0,ro)*lampC.rgb*lampC.w*k*s;}
 for(int i=0;i<ln;i++){vec3 d=lp[i].xyz-vW;float d2=dot(d,d),r=lp[i].w;if(d2>r*r)continue;vec3 b=min(vW+G*.05-lo[i].xyz,hi[i].xyz-vW-G*.05);float in_=smoothstep(-.02,.12,min(b.x,min(b.y,b.z)));if(in_<=0.)continue;float w=1.-d2*d2/(r*r*r*r);vec3 q=d*inversesqrt(d2);float c=ld[i].w<-1.5?1.:smoothstep(ld[i].w,lc[i].w,dot(-q,ld[i].xyz));col+=brdf(N,V,q,al,f0,max(ro,.18))*lc[i].rgb*(w*w*c*in_/(d2+.08+lo[i].w))+al*lc[i].rgb*(w*in_*hi[i].w*occ);}
 col+=em;
 // which bay it goes to: colour and pattern
 if(st.w>-.5&&viewmodel<.5){int b=int(st.w+.5);vec3 c=b==0?vec3(1.,.21,.12):b==1?vec3(.08,.60,.78):vec3(.95,.55,.09);vec2 g=gl_FragCoord.xy*(720./(1./aoS.y));float pt=b==0?step(.5,fract((g.x+g.y)/14.)):b==1?step(length(fract(g/13.)-.5),.3):step(.72,max(fract(g.x/12.),fract(g.y/12.)));float fr=pow(1.-nv,2.);col=mix(col,c*(.16+.24*pt+.9*fr),(joint?.0:.62)*scanT);}
 if(st.z>.5&&viewmodel<.5){float fr=pow(1.-nv,2.5);col+=(joint?vec3(.16,.5,.36):vec3(.35,.4,.45))*(fr*.5+(joint?.10:.012));}
 o=vec4(min(col,vec3(120.)),alpha);
#ifdef CLEAR
 // glass: grime, scratches, a bright rim and the sky in it
 vec4 g=texture(texA,vec3(vU*.35+seed,3.));float dirt=sat(g.r*.35+g.b*.4+smoothstep(.16,.0,e)*.35)*.55;dirt=.05+.5*smoothstep(.24,.5,dirt);float fr=.04+.96*pow(1.-nv,5.);vec3 c=textureLod(env,R,1.).rgb*1.4*fr*max(vis,.25)+brdf(N,V,SUN,vec3(0),vec3(.05),.12)*SUNCOL*sunlit(vW,G);c+=vec3(.20,.19,.17)*dirt*(amb*vis*2.+bou+SUNCOL*sat(abs(dot(N,SUN)))*sunlit(vW,G)*.3);if(lampC.w>0.){float kk=cone(vW,l)*lampsh(vW,G);c+=(vec3(.2)*dirt*.3+brdf(N,V,l,vec3(0),vec3(.05),.15))*lampC.rgb*lampC.w*kk;}
 if(st.w>-.5){c+=vec3(.08,.6,.78)*.15;}o=vec4(c,sat(dirt*.8+fr*.6+.10));
#endif
}`;

// ---- ambient occlusion at half size, from the depth and normals drawn first ----
export const fullV = FULL;
export const aoF = HEAD + `in vec2 uv;uniform sampler2D pre;uniform vec2 pj;uniform float rad;out vec4 o;
vec3 P(vec2 u,float z){return vec3((u*2.-1.)*pj*z,-z);}
void main(){ivec2 s=textureSize(pre,0);vec4 c=texelFetch(pre,ivec2(gl_FragCoord.xy),0);if(c.w<=0.){o=vec4(1.,1e4,0,0);return;}vec3 p=P(uv,c.w),n=normalize(c.xyz),v=normalize(-p);float r=min(rad/(c.w*pj.y*2.),.22);float jt=ign(gl_FragCoord.xy),j2=fract(jt*7.31+.37),occ=0.;
 for(int i=0;i<SL;i++){float a=(float(i)+jt)*PI/float(SL);vec2 d=vec2(cos(a),sin(a));vec3 dv=vec3(d,0.),od=dv-dot(dv,v)*v,ax=normalize(cross(od,v)),pn=n-ax*dot(n,ax);float pl=length(pn);float g=sign(dot(od,pn))*acos(clamp(dot(pn/max(pl,1e-4),v),-1.,1.));float h[2];
  for(int k=0;k<2;k++){float sg=k==0?-1.:1.,m=cos(g+sg*PI*.5)*0.-1.;for(int t=0;t<ST;t++){float q=(float(t)+j2)/float(ST);q=q*q+.012;vec2 w=uv+sg*d*r*q*vec2(float(s.y)/float(s.x),1.);if(w.x<0.||w.y<0.||w.x>1.||w.y>1.)break;float z=texelFetch(pre,ivec2(w*vec2(s)),0).w;if(z<=0.)continue;vec3 e=P(w,z)-p;float l=length(e);m=max(m,mix(-1.,dot(e/l,v),sat(1.-(l-rad*.4)/(rad*.6))));}h[k]=m;}
  float h0=g+max(-acos(h[0])-g,-PI*.5),h1_=g+min(acos(h[1])-g,PI*.5);occ+=pl*.25*((-cos(2.*h0-g)+cos(g)+2.*h0*sin(g))+(-cos(2.*h1_-g)+cos(g)+2.*h1_*sin(g)));}
 float a=sat(occ/float(SL));o=vec4(pow(a,1.35),c.w,0,0);}`;
export const aoBlurF = HEAD + `in vec2 uv;uniform sampler2D src;uniform vec2 dir;out vec4 o;void main(){ivec2 i=ivec2(gl_FragCoord.xy),m=textureSize(src,0)-1;vec2 c=texelFetch(src,i,0).rg;float s=c.r,w=1.;for(int k=-3;k<=3;k++){if(k==0)continue;vec2 t=texelFetch(src,clamp(i+ivec2(dir)*k,ivec2(0),m),0).rg;float g=exp(-float(k*k)*.13)*sat(1.-abs(t.g-c.g)/(c.g*.03+.02));s+=t.r*g;w+=g;}o=vec4(s/w,c.g,0,0);}`;

// ---- light caught by dust and smoke ----
export const fogF = HEAD + `#define SMS_ 1.\n` + LIGHT + `in vec2 uv;uniform sampler2D pre;uniform mat4 ivp;uniform vec3 fwd;uniform vec4 haze;uniform float time;out vec4 o;
void main(){float z=texelFetch(pre,ivec2(gl_FragCoord.xy),0).w;vec4 q=ivp*vec4(uv*2.-1.,1.,1.);vec3 d=normalize(q.xyz/q.w-eye);float mx=z>0.?z/max(dot(d,fwd),.05):40.;mx=min(mx,30.);float j=ign(gl_FragCoord.xy);vec3 s=vec3(0);float pv=0.;
 float g=.55,cs=dot(d,SUN),ps=(1.-g*g)/pow(1.+g*g-2.*g*cs,1.5)*.08;
 for(int i=0;i<FS;i++){float t=mx*pow((float(i)+j)/float(FS),1.6),st=t-pv;pv=t;vec3 p=eye+d*t;vec3 c=(p-volLo)*volInv;float den=.0016;if(all(greaterThan(c,vec3(0)))&&all(lessThan(c,vec3(1)))){vec4 a=texture(volA,c);float v=texture(volB,c).a;if(a.a>.05){float cl=sat(1.-v/a.a*1.15);den+=haze.x*cl*cl*(.35+1.3*ns(p*.9+vec3(time*.05,0,time*.03)));}}
  float k=0.;vec3 l;if(lampC.w>0.){k=cone(p,l);if(k>0.0005){k*=lampsh(p,vec3(0));float cl=dot(d,-l)*-1.;}}vec3 e=lampC.rgb*lampC.w*k*.10;vec3 w=(sm[1]*vec4(p,1.)).xyz*.5+.5;float su=1.;if(all(lessThan(abs(w.xy-.5),vec2(.49))))su=texture(sunMap,vec4(w.xy,1.,w.z-.0008));e+=SUNCOL*su*ps*(den>.003?1.:.0);
  for(int n=0;n<ln&&n<4;n++){vec3 b=min(p-lo[n].xyz,hi[n].xyz-p);if(min(b.x,min(b.y,b.z))<0.)continue;vec3 r=lp[n].xyz-p;float d2=dot(r,r);if(d2<lp[n].w*lp[n].w)e+=lc[n].rgb*.05/(d2+.3);}
  s+=e*den*st*exp(-t*.14);}
 s*=.42;s/=1.+5.*max(s.r,max(s.g,s.b));o=vec4(s,1.);}`;
export const fogUpF = HEAD + `in vec2 uv;uniform sampler2D src,pre;out vec4 o;void main(){vec2 s=1./vec2(textureSize(src,0));float z=texture(pre,uv).w;vec3 c=vec3(0);float w=1e-4;for(int y=-2;y<=1;y++)for(int x=-2;x<=1;x++){vec2 u=uv+(vec2(x,y)+.5)*s;float k=1./(1.+8.*abs(texture(pre,u).w-z)/(abs(z)+.1));c+=texture(src,u).rgb*k;w+=k;}o=vec4(c/w,0.);}`;

// ---- sparks, smoke, beams: one buffer of stretched cards. a = 0 adds light, a = 1 covers ----
export const fxV = HEAD + `layout(location=0)in vec4 a;layout(location=1)in vec4 b;layout(location=2)in vec4 c;layout(location=3)in vec4 d;uniform mat4 vp;uniform vec3 eye;out vec2 q;out float len;flat out vec4 col;flat out vec4 k;out vec3 w;
void main(){vec2 u=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;vec3 m=b.xyz-a.xyz;float l=length(m);vec3 mid=(a.xyz+b.xyz)*.5,v=normalize(eye-mid),x;if(l<1e-4){x=normalize(cross(vec3(.02,1.,.01),v));float s=sin(d.y),cc=cos(d.y);vec3 y=cross(v,x);x=x*cc+y*s;l=0.;}else x=m/l;vec3 y=normalize(cross(v,x));float r=u.x<0.?a.w:b.w;vec3 e=u.x<0.?a.xyz:b.xyz;w=e+x*u.x*(d.z>.5?0.:r)+y*u.y*r;q=vec2(u.x*(l*.5+r)/r,u.y);len=l*.5/max(r,1e-4);if(d.z>.5)q.x=u.x*len;col=c;k=d;gl_Position=vp*vec4(w,1.);}`;
export const fxF = HEAD + `in vec2 q;in float len;in vec3 w;flat in vec4 col;flat in vec4 k;uniform sampler2D pre;uniform vec2 res;uniform mat4 view;uniform float time;uniform samplerCube env;out vec4 o;
void main(){int t=int(k.x+.5);vec2 p=q;p.x=max(0.,abs(q.x)-len);float r=length(p);float z=texture(pre,gl_FragCoord.xy*res).w,vz=-(view*vec4(w,1.)).z;float soft=z>0.?sat((z-vz)/(t==1?.5:.12)+(t==0?1.:0.)):1.;vec3 c=col.rgb;
 if(t==0){float a=exp(-r*r*5.)*step(r,1.);o=vec4(c*a,0.)*1.;} // spark
 else if(t==1){if(r>1.)discard;float n=fbm(vec3(q*1.6+k.y*9.,k.y+time*.15),4);float a=sat((1.-r*r)*1.5*(n*1.7-.35))*col.a*soft;o=vec4(c*a,a);} // smoke
 else if(t==2){float a=exp(-r*r*26.)*2.2+exp(-r*3.6)*.35*(1.-r);float x=q.x/max(len,1.);a*=.86+.14*sin(q.x*2.4-time*60.);o=vec4(c*max(a,0.),0.);} // beam
 else if(t==3){if(r>1.)discard;float a=pow(1.-r,3.)*.30/(1.+r*r*50.)+.7*exp(-r*r*220.);o=vec4(c*a*soft,0.);} // glow
 else if(t==4){float s=.5+.5*sin(q.x*3.1416/max(1.,1.)+q.y*3.);float n=sqrt(max(0.,1.-q.y*q.y));float a=1.;if(abs(q.y)>1.)discard;o=vec4(c*(.25+.75*n)*(.6+.4*s),1.)*a;} // cable
 else if(t==5){float a=exp(-r*r*16.)+exp(-r*3.)*.25*(1.-r);o=vec4(c*max(a,0.),0.);} // arc
 else if(t==6){if(r>1.)discard;float a=smoothstep(1.,.86,r)*smoothstep(.72,.86,r);o=vec4(c*a*soft,0.);} // ring
 else if(t==8){float x=q.x/max(len,.01)*.5+.5,y=1.-abs(q.y);if(y<0.)discard;o=vec4(c*y*y*pow(sat(1.-x),1.6)*smoothstep(0.,.02,x),0.);} // shaft of light
 else if(t==9){if(k.z<.5)r*=1.05+.07*sin(atan(p.y,p.x*sign(q.x)+1e-4)*3.+k.y*9.+time*7.);if(r>1.)discard;float n=sqrt(1.-r*r),x=q.x*.55+k.y*7.;vec3 u=vec3(x,q.y*.8,n*.8+k.y);float s=fbm(u*1.5,3),sk=smoothstep(.40,.62,s)*(k.z>.5?0.:1.);vec3 h=c*mix(1.,.16,sk)*(.42+.58*n);h+=vec3(1.,.9,.75)*c.r*.10*pow(sat(dot(normalize(vec3(p.x*sign(q.x),q.y,n)),normalize(vec3(.35,.6,.7)))),24.);o=vec4(h,1.);} // a lump of liquid metal, with skin on it as it cools
 else{if(r>1.)discard;float n=fbm(vec3(q*1.4+vec2(0.,-time*2.5),k.y+time),4);float a=sat((1.-r)*2.2*(n*1.6-.25))*soft;o=vec4(mix(c*vec3(1.,.25,.05),c*vec3(1.,.75,.4)*2.,a)*a,a*.25);} // fire
}`;
// motes of dust that hang round the player and only show where light falls on them
export const moteV = HEAD + `#define SMS_ 1.\n` + LIGHT + `uniform mat4 vp;uniform float time,rs;out vec3 c;void main(){vec3 s=vec3(h1(float(gl_VertexID)),h1(float(gl_VertexID)+.37),h1(float(gl_VertexID)+.71));float B=9.;vec3 p=s*B+vec3(sin(time*.11+s.y*9.),sin(time*.07+s.z*9.),cos(time*.09+s.x*9.))*.35;p=mod(p-eye,B)-B*.5+eye;float d=length(p-eye);gl_Position=vp*vec4(p,1.);gl_PointSize=max(1.,rs*.0016/d*(.6+s.x));vec3 l;float k=lampC.w>0.?cone(p,l)*lampsh(p,vec3(0)):0.;vec3 q=(p-volLo)*volInv;float in_=.12;if(all(greaterThan(q,vec3(0)))&&all(lessThan(q,vec3(1)))){float a=texture(volA,q).a;if(a>.05)in_+=1.-sat(texture(volB,q).a/a);}c=(lampC.rgb*lampC.w*k*.045+SUNCOL*sunlit(p,vec3(0))*.018)*in_*smoothstep(B*.5,B*.3,d)*smoothstep(.25,.8,d)*(.3+s.y);}`;
export const moteF = `precision highp float;in vec3 c;out vec4 o;void main(){vec2 q=gl_PointCoord*2.-1.;o=vec4(c*max(0.,1.-dot(q,q)),0.);}`;

// ---- after the picture is drawn ----
export const downF = HEAD + `in vec2 uv;uniform sampler2D src;uniform vec2 px2;uniform float first;out vec4 o;vec3 t(float x,float y){vec3 c=min(texture(src,uv+vec2(x,y)*px2).rgb,vec3(60.));return c;}float w(vec3 c){return first>.5?1./(1.+max(c.r,max(c.g,c.b))):1.;}
void main(){vec3 a=t(-1.,-1.),b=t(1.,-1.),c=t(-1.,1.),d=t(1.,1.),e=t(-2.,-2.),f=t(0.,-2.),g=t(2.,-2.),h=t(-2.,0.),i=t(0.,0.),j=t(2.,0.),k=t(-2.,2.),l=t(0.,2.),m=t(2.,2.);vec3 A=(a+b+c+d)*.25,B=(e+f+h+i)*.25,C=(f+g+i+j)*.25,D=(h+i+k+l)*.25,E=(i+j+l+m)*.25;float wa=.5*w(A),wb=.125*w(B),wc=.125*w(C),wd=.125*w(D),we=.125*w(E);o=vec4((A*wa+B*wb+C*wc+D*wd+E*we)/(wa+wb+wc+wd+we),1.);}`;
export const upF = HEAD + `in vec2 uv;uniform sampler2D src;uniform vec2 px2;out vec4 o;void main(){vec3 s=vec3(0);for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++)s+=texture(src,uv+vec2(x,y)*px2).rgb*float((2-abs(x))*(2-abs(y)));o=vec4(s/16.,1.);}`;
export const expF = HEAD + `in vec2 uv;uniform sampler2D src,old;uniform float dt;out vec4 o;void main(){float s=0.,n=0.;for(int y=0;y<8;y++)for(int x=0;x<8;x++){vec2 u=(vec2(x,y)+.5)/8.;float w=1.-.65*length(u*2.-1.)*.7;s+=log2(max(dot(texture(src,u).rgb,vec3(.2126,.7152,.0722)),.0008))*w;n+=w;}float t=exp2(s/n),p=texelFetch(old,ivec2(0),0).r;if(p<=0.||isnan(p))p=t;float k=t>p?3.2:1.3;o=vec4(p+(t-p)*(1.-exp(-dt*k)),0,0,1);}`;
export const finalF = HEAD + `in vec2 uv;uniform sampler2D src,blo,exb,fog;uniform vec2 res;uniform float time,frost,hurt,shock,wear,grain,flash,fogk,menu,bn;uniform vec4 fade;out vec4 o;
vec3 agx(vec3 c){c=mat3(.842479062253094,.0423282422610123,.0423756549057051,.0784335999999992,.878468636469772,.0784336,.0792237451477643,.0791661274605434,.879142973793104)*c;c=clamp((log2(max(c,1e-10))+12.47393)/16.5,0.,1.);vec3 x2=c*c,x4=x2*x2;c=15.5*x4*x2-40.14*x4*c+31.96*x4-6.868*x2*c+.4298*x2+.1191*c-.00232;
 vec3 s=vec3(1.18,1.18,1.17);float l=dot(c,vec3(.2126,.7152,.0722));c=pow(max(c,0.),vec3(1.22));l=dot(c,vec3(.2126,.7152,.0722));c=l+1.24*(c-l);
 c=mat3(1.19687900512017,-.0528968517574562,-.0529716355144438,-.0980208811401368,1.15190312990417,-.0980434501171241,-.0990297440797205,-.0989611768448433,1.15107367264116)*c;return sat(c);}
vec2 vor(vec2 p){vec2 i=floor(p),f=fract(p);float a=9.,b=9.;for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){vec2 g=vec2(x,y);vec2 r=g+vec2(h2(i+g),h2(i+g+31.7))-f;float d=dot(r,r);if(d<a){b=a;a=d;}else if(d<b)b=d;}return vec2(sqrt(a),sqrt(b));}
// one blow to the glass: jagged rays from a point, with short broken rings between them
float star(vec2 p,float R,float s){float r=length(p);if(R<.03||r>R)return 0.;float n=13.,k=(atan(p.y,p.x)/6.28318+.5+(ns(vec3(p*5.,s))-.5)*.10*sat(r*3.))*n,i=mod(floor(k),n),f=fract(k),ln=R*(.3+.7*h1(i*3.1+s)),d=abs(f-.3-.4*h1(i+s))*6.28318/n*r,l=smoothstep(.0045,.0005,d)*step(r,ln)*(1.-.6*r/ln);
 for(int m=0;m<3;m++){float t=float(m),q=R*(.10+.17*t)*(.8+.4*h1(i+t*7.+s))+(f-.5)*R*.09*(h1(i*5.+t+s)-.5);l=max(l,smoothstep(.004,.0005,abs(r-q))*step(.35+.15*t,h1(i*2.3+t*11.+s))*.7);}return max(l,smoothstep(.022,.0,r)*.8);}
void main(){vec2 u=uv,c=uv*2.-1.;float asp=res.x/res.y;float r=length(c*vec2(.78,.92));
 // cracks grow in from the corners as the suit fails
 float crack=0.;if(wear>.02){vec2 q=c*vec2(asp,1.);crack=max(star(q-vec2(asp*.93,-.62),wear*1.15,3.),max(star(q-vec2(-asp*.9,.72),wear*1.25-.25,17.),star(q-vec2(asp*.62,.93),wear*1.3-.55,31.)));u+=vec2(.004,-.003)*crack;}
 vec3 h=texture(src,u).rgb;if(shock>.01){vec2 d=c*.0035*shock;h.r=texture(src,u+d).r;h.b=texture(src,u-d).b;}
 h+=texture(fog,u).rgb*fogk;vec3 b=texture(blo,u).rgb*bn;h=mix(h,b,.075+.05*crack);
 float ex=texelFetch(exb,ivec2(0),0).r;ex=clamp(.17/pow(max(ex,1e-4),.72)*.62,.34,5.5);h*=ex*mix(1.,.9,menu);
 // the inside of the visor: a faint rim, then frost
 float rim=smoothstep(.93,1.32,r);h*=1.-.62*rim;h+=vec3(.010,.013,.017)*smoothstep(1.02,1.10,r)*smoothstep(1.24,1.12,r)*(1.-menu)*(.6+.4*sin(c.x*3.+1.));
 if(frost>.005){vec2 q=c*vec2(asp,1.);float n=fbm(vec3(q*5.,2.),4),k=vor(q*14.+n*3.).x;float f=smoothstep(1.28-frost*.62,1.52-frost*.42,r+(n-.5)*.5);f*=.55+.45*k;vec3 fr=vec3(.55,.66,.76)*(.18+.5*dot(b,vec3(.33))*ex+.12*k);h=mix(h,fr,f*.82);}
 h+=vec3(.75,.85,.95)*crack*(.05+.35*dot(b,vec3(.3))*ex);h=mix(h,vec3(dot(h,vec3(.3)))*vec3(1.,.16,.09)+vec3(.10,.004,0.),smoothstep(.45,1.25,r)*sat(hurt)*.75);
 h+=flash*vec3(1.,.93,.82);h*=1.-.20*dot(c,c)*.5;vec3 k=agx(h);float g=(h2(gl_FragCoord.xy+fract(time)*vec2(311.,173.))-.5);k+=g*grain*(1.-.6*dot(k,vec3(.33)));k=mix(k,fade.rgb,fade.a);k+=(ign(gl_FragCoord.xy+7.)-.5)/255.;o=vec4(sat(k),dot(sat(k),vec3(.299,.587,.114)));}`;
export const fxaaF = HEAD + `in vec2 uv;uniform sampler2D src;uniform vec2 px2;uniform float sharp;out vec4 o;float L(vec2 d){return textureLod(src,uv+d*px2,0.).a;}
void main(){vec4 m=texture(src,uv);float n=L(vec2(0,1)),s=L(vec2(0,-1)),e=L(vec2(1,0)),w=L(vec2(-1,0)),mx=max(m.a,max(max(n,s),max(e,w))),mn=min(m.a,min(min(n,s),min(e,w))),r=mx-mn;vec3 c=m.rgb;if(r>max(.045,mx*.11)){float nw=L(vec2(-1,1)),ne=L(vec2(1,1)),sw=L(vec2(-1,-1)),se=L(vec2(1,-1));vec2 d=vec2(-((nw+ne)-(sw+se)),(nw+sw)-(ne+se));float k=1./(min(abs(d.x),abs(d.y))+max((nw+ne+sw+se)*.03125,.0078));d=clamp(d*k,-8.,8.)*px2;d.y=d.y;vec3 a=.5*(texture(src,uv+d*(1./3.-.5)).rgb+texture(src,uv+d*(2./3.-.5)).rgb),b=a*.5+.25*(texture(src,uv-d*.5).rgb+texture(src,uv+d*.5).rgb);float l=dot(b,vec3(.299,.587,.114));c=l<mn||l>mx?a:b;}
 else if(sharp>0.){vec3 bl=(texture(src,uv+vec2(px2.x,0)).rgb+texture(src,uv-vec2(px2.x,0)).rgb+texture(src,uv+vec2(0,px2.y)).rgb+texture(src,uv-vec2(0,px2.y)).rgb)*.25;c=clamp(c+(c-bl)*sharp,0.,1.);}o=vec4(c,1.);}`;
export const packF = HEAD + `in vec2 uv;uniform sampler2D src;uniform float mode,aspect;out vec4 o;vec4 f(vec2 c){return texture(src,(c+clamp(vec2(uv.x,1.-uv.y),.0006,.9994))/vec2(3.,2.));}void main(){if(mode<.5)o=vec4(f(vec2(0,0)).g,f(vec2(1,0)).g,f(vec2(2,0)).g,f(vec2(0,1)).g);else o=vec4(f(vec2(1,1)).g,f(vec2(2,1)).g,0.,1.);}`;
export const copyF = HEAD + `in vec2 uv;uniform sampler2D src;out vec4 o;void main(){o=texture(src,uv);}`;

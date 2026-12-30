// Halaman JRG IDE++ (ide.html dan id/ide.html): dua adegan WebGL, tur layar, tombol unduh, dan siang jadi malam saat digulir.
// Dua adegan WebGL halaman IDE: HP yang bayangannya laptop, dan lapisan APK yang menutup.
// Bayangannya dihitung langsung di shader dari bentuknya, jadi tepinya tetap halus di ukuran berapa pun.
(function () {
  var VS = '#version 300 es\nin vec2 p;void main(){gl_Position=vec4(p,0.,1.);}';
  var KEPALA = '#version 300 es\nprecision highp float;out vec4 o;uniform vec2 R;uniform float T,N;\n' +
    'float kotak(vec2 p,vec2 b,float r){vec2 q=abs(p)-b+r;return length(max(q,0.))+min(max(q.x,q.y),0.)-r;}\n' +
    'float acak(vec2 p){return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453);}\n' +
    'vec2 lewat(vec3 a,vec3 d,vec3 h){vec3 i=1./d,n=-i*a,k=abs(i)*h,x=n-k,y=n+k;return vec2(max(max(x.x,x.y),x.z),min(min(y.x,y.y),y.z));}\n' +
    'float dekat=0.;\n' +
    'const vec3 SIANG=vec3(.949,.949,.945),MALAM=vec3(.102,.110,.129),JINGGA=vec3(.93,.36,.14);\n';

  // HP berdiri di lantai, dinding di belakangnya. Bayangan jatuh ke lantai (jadi papan ketik), lalu naik ke dinding (jadi layar).
  var HP = KEPALA + `
uniform sampler2D L;uniform float B,G,K,Z;uniform vec2 S;
const float D=1.35;const vec3 P=vec3(-.52,0.,0.);const vec2 H=vec2(.40,.866);const float TB=.05;
mat2 pu(float a){float c=cos(a),s=sin(a);return mat2(c,-s,s,c);}
float hp(vec3 p){vec2 d=vec2(kotak(p.xy,H-.012,.085),abs(p.z)-TB+.012);return min(max(d.x,d.y),0.)+length(max(d,0.))-.012;}
float t(float d,float w){return smoothstep(w,-w,d);}
// x: gelapnya bayangan; y: bagian yang tembus cahaya (layar, tuts)
vec2 bayang(float u,float v,float w){
  float b=B;
  float alasL=mix(.39,1.26,b),layarL=mix(.39,1.13,b),naik=mix(.72,1.5,b);
  float alas=kotak(vec2(u,v-D*.5-.02),vec2(alasL,D*.5+.02),mix(.05,.09,b));
  float layar=kotak(vec2(u,v-D-naik*.5+.06),vec2(layarL,naik*.5+.06),.07);
  float s=max(t(alas,w),t(layar,w));
  float buka=smoothstep(.45,1.,b);
  vec2 lp=vec2(u,v-D-.80);
  float lubang=kotak(lp,vec2(1.03,.575)*mix(.0,1.,buka),.035);
  float tembus=t(lubang,w)*step(.01,buka);
  // tanda siap ketik: siku dan kursor
  vec2 q=lp-vec2(-.72,.27);q.y=abs(q.y);
  vec2 g0=vec2(0.,.145),g1=vec2(.145,0.)-g0;float gh=clamp(dot(q-g0,g1)/dot(g1,g1),0.,1.);
  float siku=length(q-g0-g1*gh)-.027;
  float kur=kotak(lp-vec2(-.36,.13),vec2(.115,.026),.004);
  float tanda=max(t(siku,w*.7),t(kur,w*.7)*K)*buka;
  tembus*=1.-tanda;
  // papan ketik: empat baris tuts dan spasi, lalu bantalan sentuh
  float r=(v-.62)/.145,bar=floor(r);vec2 g=vec2(fract((u+1.08+.03*mod(bar,2.))/.154)-.5,fract(r)-.5);
  float tuts=kotak(g*vec2(.154,.145),vec2(.056,.048),.012);
  float ada=step(0.,bar)*step(bar,3.)*step(abs(u),1.09);
  float sp=kotak(vec2(u,v-.545),vec2(.42,.04),.012);
  float ban=abs(kotak(vec2(u,v-.27),vec2(.30,.155),.03))-.008;
  float kun=max(max(t(tuts,w)*ada,t(sp,w)),t(ban,w)*.8)*buka*.85;
  tembus=max(tembus,kun);
  return vec2(s*(1.-tembus),tembus*s);
}
vec3 warna(vec2 f){
  vec2 uv=(f-.5*R)/R.y*Z+S;
  vec3 a=vec3(.62,2.55,7.4),m=normalize(vec3(.62,.62,-.6)-a),k=normalize(cross(m,vec3(0,1,0))),y=cross(k,m);
  vec3 d=normalize(m*3.9+k*uv.x+y*uv.y);
  vec3 kertas=mix(SIANG,MALAM,N);
  // HP
  mat2 M=pu(-.30);vec3 pusat=P+vec3(0.,H.y,0.),ra=a-pusat,rd=d;ra.xz=M*ra.xz;rd.xz=M*rd.xz;
  bool kena=false;vec3 q;vec2 jk=lewat(ra,rd,vec3(H,TB)+.015);dekat=0.;
  if(jk.x<jk.y){dekat=1.;float x=jk.x;for(int i=0;i<44;i++){q=ra+rd*x;float h=hp(q);if(h<.0008){kena=true;break;}x+=h;if(x>jk.y)break;}}
  if(kena){
    vec2 e=vec2(.002,0.);vec3 n=normalize(vec3(hp(q+e.xyy)-hp(q-e.xyy),hp(q+e.yxy)-hp(q-e.yxy),hp(q+e.yyx)-hp(q-e.yyx)));
    vec3 s=normalize(vec3(-.62,.62,.72));s.xz=M*s.xz;
    float cah=max(dot(n,s),0.);
    vec3 c=mix(vec3(.60,.60,.605)+.40*cah,vec3(.12,.128,.15)+.06*max(n.y,0.),N);
    c+=N*JINGGA*.22*max(n.x,0.);
    vec2 i=H-vec2(.030,.030);float tepi=kotak(q.xy,i,.062);
    if(n.z>.7&&tepi<.004){vec2 st=vec2(q.x/i.x,-q.y/i.y)*.5+.5;
      vec3 l=texture(L,st).rgb;l=mix(l,l*1.12+.012,N);l+=(1.-N)*.035*smoothstep(-.4,1.2,q.y-q.x);c=mix(l,vec3(.05),smoothstep(-.012,-.004,tepi));}
    return c;
  }
  // lantai atau dinding
  float tl=-a.y/d.y,td=(-D-a.z)/d.z;bool lantai=d.y<0.&&tl<td;vec3 p=a+d*(lantai?tl:td);
  float jauh=lantai?max(-p.z,0.):D;float u=p.x-P.x-G*jauh,v=lantai?-p.z:D+p.y;
  float w=.007+.021*jauh/D;
  vec2 b=bayang(u,v,w);
  // kaki HP di lantai
  vec2 kk=M*(p.xz-P.xz);float kaki=lantai?kotak(kk,vec2(H.x-.03,TB),.02):9.;
  float ao=exp(-max(kaki,0.)*13.)*.42;
  float lipat=lantai?p.z+D:p.y;
  float sudut=.050*exp(-lipat*3.2);
  float pudar=lantai?exp(-max(p.z,0.)*.9):1.;
  vec3 siang=SIANG*(1.+(lantai?.012*pudar:0.))-sudut;
  siang*=mix(vec3(1.),vec3(.605,.61,.625),b.x*(lantai?1.:.94))*(1.-ao*.8);
  vec3 malam=MALAM*(lantai?1.05:1.)*(1.-ao)-sudut*.22;
  float dx=max(abs(u)-1.05,0.),dy=max(abs(v-D-.80)-.6,0.);
  float pijar=exp(-length(vec2(dx,dy))*1.7)*.13*B;
  float sorot=lantai?.42:.40+.42*exp(-dot(vec2(u,v-D-.45),vec2(u,v-D-.45))*.9);
  malam+=JINGGA*(b.y*sorot+pijar)*(1.-ao);
  malam*=1.-.35*b.x*B;
  return mix(siang,malam,N);
}
void main(){
  // tepi HP dan layarnya diambil empat contoh; bayangannya sudah halus dari rumusnya
  vec2 f=gl_FragCoord.xy;vec3 c=warna(f);
  if(dekat>.5)c=(warna(f+vec2(-.125,-.375))+warna(f+vec2(.375,-.125))+warna(f+vec2(.125,.375))+warna(f+vec2(-.375,.125)))*.25;
  o=vec4(c+(acak(f)-.5)/255.,1.);
}`;

  // Lima lapis APK dari atas; yang jingga berkas pemakai. A: 0 terpisah, 1 tertutup.
  var APK = KEPALA + `
uniform float A,Z;uniform vec2 S;
const int J=5;const float TT[5]=float[5](.10,.16,.075,.12,.36);
float pusatY(int i){float y=0.;for(int k=J-1;k>i;k--)y+=TT[k]*2.+.008;
  float n=float(J-1-i),b=smoothstep(0.,1.,clamp(A*1.7-n*.17,0.,1.));return y+TT[i]+(1.-b)*n*.40;}
float ys[5],puncak;
float lapis(vec3 p,int i){vec3 q=abs(p-vec3(0.,ys[i],0.))-vec3(.86,TT[i],1.18)+.03;return length(max(q,0.))+min(max(q.x,max(q.y,q.z)),0.)-.03;}
float peta(vec3 p,out int id){float m=9.;id=0;for(int i=0;i<J;i++){float d=lapis(p,i);if(d<m){m=d;id=i;}}return m;}
float peta(vec3 p){int i;return peta(p,i);}
const vec3 MT=vec3(-.52,.80,.30);
float teduh(vec3 p,vec3 s){vec2 j=lewat(p-vec3(0.,puncak*.5,0.),s,vec3(.86,puncak*.5,1.18)+.40);if(j.x>j.y||j.y<0.)return 1.;float r=1.,x=.03;for(int i=0;i<30;i++){float h=peta(p+s*x);r=min(r,9.*h/x);x+=clamp(h,.02,.30);if(r<.005||x>4.5)break;}r=clamp(r,0.,1.);return r*r*(3.-2.*r);}
vec3 warna(vec2 f){
  vec2 uv=(f-.5*R)/R.y*Z+S;
  vec3 m=normalize(vec3(-.70,-.56,-.72)),k=normalize(cross(m,vec3(0,1,0))),y=cross(k,m);
  vec3 a=vec3(.12,1.22,0.)-m*7.+k*uv.x+y*uv.y;
  vec3 s=normalize(MT),kertas=mix(SIANG,MALAM,N);
  float x=0.,tl=-a.y/m.y;int id=0;bool kena=false;vec2 jk=lewat(a-vec3(0.,puncak*.5,0.),m,vec3(.86,puncak*.5,1.18)+.02);dekat=0.;
  if(jk.x<jk.y){dekat=1.;x=jk.x;for(int i=0;i<60;i++){float h=peta(a+m*x,id);if(h<.0012){kena=true;break;}x+=h;if(x>jk.y)break;}}
  if(!kena){vec3 p=a+m*tl;float b=teduh(p,s);float ao=max(abs(p.x)-.86,abs(p.z)-1.18)>.13?1.:clamp(peta(p+vec3(0,.12,0))/.12,0.,1.);
    return kertas*mix(vec3(1.),mix(vec3(.60,.605,.62),vec3(.55),N),(1.-b)*.97)*mix(.86,1.,ao);}
  vec3 p=a+m*x;vec2 e=vec2(.002,0.);
  vec3 n=normalize(vec3(peta(p+e.xyy)-peta(p-e.xyy),peta(p+e.yxy)-peta(p-e.yxy),peta(p+e.yyx)-peta(p-e.yyx)));
  vec3 al=id==1?vec3(.90,.36,.15):vec3(.93,.93,.925);
  float b=max(dot(n,s),0.);if(b>0.)b*=teduh(p+n*.01,s);
  float ao=clamp(peta(p+n*.14)/.14,0.,1.);
  float amb=mix(.52,.64,n.y*.5+.5)+.15*max(n.z,0.);
  vec3 c=al*(amb*mix(.74,1.,ao)+.40*b);
  return mix(c,al*(.12+.20*b+.08*n.y)+(id==1?JINGGA*.38:vec3(0.)),N);
}
void main(){for(int i=0;i<J;i++)ys[i]=pusatY(i);puncak=ys[0]+TT[0];vec2 f=gl_FragCoord.xy;vec3 c=warna(f);if(dekat>.5)c=(c+warna(f+vec2(.33,.17))+warna(f+vec2(-.17,.33)))/3.;o=vec4(c+(acak(f)-.5)/255.,1.);}`;

  function pasang(kanvas, sumber, opsi) {
    var gl = kanvas.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'low-power' });
    if (!gl) return null;
    var pr = gl.createProgram();
    [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, sumber]].forEach(function (x) {
      var s = gl.createShader(x[0]); gl.shaderSource(s, x[1]); gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) console.error(gl.getShaderInfoLog(s));
      gl.attachShader(pr, s);
    });
    gl.linkProgram(pr);
    if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) { console.error(gl.getProgramInfoLog(pr)); return null; }
    gl.useProgram(pr);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0); gl.bindAttribLocation(pr, 0, 'p'); gl.vertexAttribPointer(gl.getAttribLocation(pr, 'p'), 2, gl.FLOAT, false, 0, 0);
    var letak = {}, skala = 1, lambat = 0, lalu = 0;
    function u(n) { return n in letak ? letak[n] : (letak[n] = gl.getUniformLocation(pr, n)); }
    function ukur() {
      var r = Math.min(devicePixelRatio || 1, opsi.rasio, Math.sqrt(2.2e6 / Math.max(1, kanvas.clientWidth * kanvas.clientHeight))) * skala, w = Math.round(kanvas.clientWidth * r), h = Math.round(kanvas.clientHeight * r);
      if (kanvas.width !== w || kanvas.height !== h) { kanvas.width = w; kanvas.height = h; }
      gl.viewport(0, 0, w, h);
    }
    return {
      gambar: function (nilai) {
        ukur(); gl.uniform2f(u('R'), kanvas.width, kanvas.height);
        for (var n in nilai) { var v = nilai[n]; if (v.length) gl.uniform2f(u(n), v[0], v[1]); else gl.uniform1f(u(n), v); }
        gl.drawArrays(gl.TRIANGLES, 0, 3);
      },
      // GPU lemah: kalau bingkainya terus terlambat, resolusinya diturunkan, bukan geraknya yang patah-patah
      ukurLaju: function (t) { var d = t - lalu; lalu = t; if (d > 22 && d < 200) lambat++; else if (lambat > 0) lambat -= .5; if (lambat > 14 && skala > .65) { skala *= .8; lambat = 0; } },
      tekstur: function (img) {
        gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img); gl.generateMipmap(gl.TEXTURE_2D);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        var e = gl.getExtension('EXT_texture_filter_anisotropic'); if (e) gl.texParameterf(gl.TEXTURE_2D, e.TEXTURE_MAX_ANISOTROPY_EXT, 4);
      }
    };
  }
  window.ADEGAN = { hp: function (k) { return pasang(k, HP, { rasio: 2 }); }, apk: function (k) { return pasang(k, APK, { rasio: 1.5 }); } };
})();

(function () {
const akar = document.documentElement, EN = akar.lang === 'en', $ = (s) => document.querySelector(s), $$ = (s) => [...document.querySelectorAll(s)];
const tenang = matchMedia('(prefers-reduced-motion: reduce)'), sempit = matchMedia('(max-width: 860px)');

// ── tur layar: daftar di samping dan bilah di dalam HP menggerakkan layar yang sama
const tukar = (l) => {
  $$('#layar img').forEach((i) => i.classList.toggle('tampil', i.dataset.l === l));
  $$('#tur-daftar button').forEach((b) => b.setAttribute('aria-pressed', b.dataset.l === l));
};
$$('#layar button, #tur-daftar button').forEach((b) => b.addEventListener('click', () => {
  const aktif = $('#layar img.tampil').dataset.l;
  tukar(b.dataset.l === aktif && b.closest('#layar') ? 'tulis' : b.dataset.l);
}));

// ── sistem pengunjung: tombol utama dan baris unduhan yang terbuka
const ua = navigator.userAgent, os = /Android/.test(ua) ? 'android' : /Windows/.test(ua) ? 'windows' : /Mac/.test(ua) && !/iPhone|iPad/.test(ua) ? 'macos' : /Linux/.test(ua) ? 'linux' : '';
// macOS punya dua berkas dan sistem lain tidak punya paketnya: tombolnya menuju daftar unduhan di halaman ini.
const utama = $('#unduh-utama'), berkas = $$(`.unduh [data-os="${os}"] .tombol`);
utama.textContent = os ? (EN ? 'Download for ' : 'Unduh untuk ') + { android: 'Android', windows: 'Windows', macos: 'macOS', linux: 'Linux' }[os] : EN ? 'Pick a system' : 'Pilih sistem';
utama.href = berkas.length === 1 ? berkas[0].href : '#unduh';
$$('.unduh details').forEach((d) => { d.open = d.dataset.os === (os || 'android'); });

// ── siang jadi malam saat digulir; pilihan pembaca menang (kunci yang sama dengan situs.js)
let kunci = null;
try { kunci = localStorage.getItem('jrg-tema'); } catch (e) { /* tanpa penyimpanan */ }
if (!kunci && matchMedia('(prefers-color-scheme: dark)').matches) kunci = 'gelap';
const tema = () => { akar.dataset.tema = kunci || ($('#malam-mulai').getBoundingClientRect().top < innerHeight + 60 ? 'gelap' : 'terang'); };
$('[data-aksi="tema"]').onclick = (e) => {
  e.stopPropagation(); // supaya situs.js tidak ikut membalik temanya
  kunci = akar.dataset.tema === 'gelap' ? 'terang' : 'gelap';
  try { localStorage.setItem('jrg-tema', kunci); } catch (e) { /* tanpa penyimpanan */ }
  tema(); bangun();
};

// ── adegan
const halus = (x) => { x = Math.min(1, Math.max(0, x)); return x * x * x * (x * (x * 6 - 15) + 10); };
// tanpa WebGL2, atau kalau GPU-nya diambil kembali oleh sistem: gambar diam yang sama
const cadangan = (k, jenis) => { const d = document.createElement('div'); d.className = 'cadangan ' + jenis; d.id = k.id; d.setAttribute('role', 'img'); d.setAttribute('aria-label', k.getAttribute('aria-label')); k.replaceWith(d); };
const buat = (id, jenis) => {
  const k = $(id), a = ADEGAN[jenis](k);
  if (!a) { cadangan(k, jenis); return null; }
  const s = { k, a, tampak: false };
  k.addEventListener('webglcontextlost', () => { s.mati = true; s.tampak = false; cadangan(k, jenis); });
  return s;
};
const siang = buat('#siang', 'hp'), malam = buat('#malam', 'hp'), apk = buat('#lapisan', 'apk');
const semua = [siang, malam, apk].filter(Boolean);
let mulai = 0, gelap = akar.dataset.tema === 'gelap' ? 1 : 0, tutup = 0, lalu = 0, hidup = false, siap = false, nyala = 0;

// APK di HP: kanvasnya pindah ke antara judul dan daftar
const letakApk = () => { const m = $('#apk-muat'), g = $('#lapisan'); if (sempit.matches) m.insertBefore(g, m.querySelector('.bawah')); else $('#apk').prepend(g); };
letakApk(); sempit.addEventListener('change', letakApk);

// bidikan kamera: di layar lebar adegannya di kanan supaya teks punya tempat
const bidik = (k, kecil) => kecil ? { Z: 1.8, S: [.06, -.05] } : k.clientWidth / k.clientHeight < 1.65 ? { Z: 2.12, S: [-.82, -.16] } : { Z: 1.9, S: [-.80, -.15] };

function bingkai(t) {
  const d = Math.min(50, t - lalu); lalu = t;
  const kecil = sempit.matches, diam = tenang.matches;
  const mau = akar.dataset.tema === 'gelap' ? 1 : 0;
  gelap = diam ? mau : gelap + (mau - gelap) * (1 - Math.exp(-d / 260));
  if (Math.abs(mau - gelap) < .002) gelap = mau;
  const kedip = diam || t % 1100 < 620 ? 1 : 0, ayun = diam ? 0 : Math.sin(t / 4200) * .09;
  let perlu = false;
  if (siang && siang.tampak && siap) {
    if (!mulai) mulai = t;
    const p = diam ? 1 : halus((t - mulai - 700) / 1700), awal = diam ? 1 : halus((t - mulai) / 2600);
    siang.a.ukurLaju(t);
    siang.a.gambar({ N: gelap, B: p, G: .62 + .42 * awal + ayun, K: p === 1 ? kedip : 1, ...bidik(siang.k, kecil) });
    perlu = true;
  }
  if (malam && malam.tampak && siap) {
    nyala = diam ? 1 : Math.min(1, nyala + d / 1500);
    malam.a.ukurLaju(t);
    malam.a.gambar({ N: gelap, B: halus(nyala), G: 1.04 + ayun, K: kedip, ...bidik(malam.k, kecil) });
    perlu = true;
  } else nyala = 0;
  if (apk && apk.tampak) {
    const r = apk.k.getBoundingClientRect(), a = diam ? 1 : (innerHeight * .72 - r.top) / (innerHeight * .44);
    const tuju = Math.min(1, Math.max(0, a)); tutup += (tuju - tutup) * (diam ? 1 : 1 - Math.exp(-d / 110));
    if (Math.abs(tuju - tutup) > .0008 || gelap !== mau || apk.kotor) {
      apk.kotor = false; apk.a.ukurLaju(t);
      apk.a.gambar({ N: gelap, A: tutup, Z: kecil ? 4.5 : 5.0, S: kecil ? [.12, .12] : [-1.9, .15] });
    }
    perlu = true;
  }
  if (perlu && !diam) requestAnimationFrame(bingkai); else hidup = false;
}
function bangun() { if (!hidup) { hidup = true; lalu = performance.now(); requestAnimationFrame(bingkai); } }
const lihat = new IntersectionObserver((e) => { e.forEach((x) => { const s = semua.find((q) => q.k === x.target); s.tampak = x.isIntersecting && !s.mati; s.kotor = true; }); bangun(); }, { rootMargin: '80px 0px' });
semua.forEach((s) => lihat.observe(s.k));
const ukuran = new ResizeObserver(() => { if (apk) apk.kotor = true; bangun(); }); semua.forEach((s) => ukuran.observe(s.k));
// teksturnya gambar yang sama dengan tur layar, jadi tidak ada unduhan tambahan
const layarHp = $('#layar img');
const pakai = (g) => { [siang, malam].forEach((s) => s && !s.mati && s.a.tekstur(g)); siap = true; bangun(); };
layarHp.decode().then(() => pakai(layarHp)).catch(() => [siang, malam].forEach((s) => { if (s && !s.mati) { s.mati = true; s.tampak = false; cadangan(s.k, 'hp'); } }));

let minta = false;
addEventListener('scroll', () => { if (!minta) { minta = true; requestAnimationFrame(() => { minta = false; tema(); bangun(); }); } }, { passive: true });
tema();
})();

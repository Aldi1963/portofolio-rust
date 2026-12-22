use rusqlite::Connection;
use std::collections::HashMap;

use crate::db::{query_one, query_rows, setting, v_f64, v_i64, v_str, Row};
use crate::icons::{has_icon, icon, icon_filled};
use crate::util::{esc, excerpt, format_date_id, render_content, rupiah};

pub type Settings = HashMap<String, String>;

/// Background jaringan globe bergerak (canvas 2D, tanpa library):
/// titik Fibonacci di permukaan bola + garis antar titik dekat,
/// proyeksi ortografik, bola besar terpotong tepi layar.
pub const GLOBE_SCRIPT: &str = r#"<script>
(function(){
  var cvs=document.querySelectorAll('.globe-canvas'); if(!cvs.length) return;
  var reduced=window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  function colors(){
    var cs=getComputedStyle(document.documentElement);
    var rgb=(cs.getPropertyValue('--globe-rgb')||'96,165,250').trim();
    var strong=(cs.getPropertyValue('--globe-strong')||rgb).trim();
    var light=document.documentElement.getAttribute('data-theme')==='light';
    return {rgb:rgb,strong:strong,scale:light?0.62:1};
  }
  cvs.forEach(function(cv){
    var ctx=cv.getContext('2d'); if(!ctx) return;
    var W=0,H=0,DPR=1,pts=[],links=[],yaw=0.6,running=false,raf=0,last=0,visible=true,col=colors();
    // Reaksi kursor/sentuh: target -1..1, dikejar halus (lerp) di frame.
    var tx=0,ty=0,px=0,py=0;
    if(!reduced){
      var host=cv.parentElement;
      var aim=function(clientX,clientY){
        var r=host.getBoundingClientRect(); if(!r.width||!r.height)return;
        tx=Math.max(-1,Math.min(1,((clientX-r.left)/r.width-0.5)*2));
        ty=Math.max(-1,Math.min(1,((clientY-r.top)/r.height-0.5)*2));
      };
      host.addEventListener('pointermove',function(e){aim(e.clientX,e.clientY);},{passive:true});
      host.addEventListener('touchmove',function(e){if(e.touches[0])aim(e.touches[0].clientX,e.touches[0].clientY);},{passive:true});
      host.addEventListener('pointerleave',function(){tx=0;ty=0;});
    }
    var fpsN=0,fpsT=0;
    function build(){
      var N=W<640?170:220, GA=Math.PI*(3-Math.sqrt(5)); pts=[];
      for(var i=0;i<N;i++){var y=1-(i/(N-1))*2,r=Math.sqrt(Math.max(0,1-y*y)),t=GA*i;
        pts.push({x:Math.cos(t)*r,y:y,z:Math.sin(t)*r,node:(i%7===0),ph:(i*1.37)%6.283});}
      links=[];
      for(var a=0;a<N;a++){var near=[];
        for(var b=0;b<N;b++){if(b===a)continue;
          var d=pts[a].x*pts[b].x+pts[a].y*pts[b].y+pts[a].z*pts[b].z;
          if(d>0.90)near.push({b:b,d:d});}
        near.sort(function(p,q){return q.d-p.d});
        for(var k=0;k<Math.min(5,near.length);k++){var j=near[k].b; if(a<j)links.push([a,j]);}
      }
    }
    function resize(){
      var r=cv.parentElement.getBoundingClientRect();
      W=Math.max(1,r.width); H=Math.max(1,r.height);
      DPR=Math.min(window.devicePixelRatio||1,W<640?1.5:2);
      cv.width=Math.round(W*DPR); cv.height=Math.round(H*DPR);
      ctx.setTransform(DPR,0,0,DPR,0,0);
      build(); if(reduced||!running)draw(0);
    }
    function draw(t){
      var cx=W*0.68+px*W*0.035, cy=H*0.62+py*H*0.05, R=Math.hypot(W,H)*0.52;
      var tilt=0.38+Math.sin(t*0.00007)*0.05+py*0.14;
      var cyaw=Math.cos(yaw),syaw=Math.sin(yaw),ct=Math.cos(tilt),st=Math.sin(tilt);
      var P=new Array(pts.length);
      for(var i=0;i<pts.length;i++){var p=pts[i];
        var x=p.x*cyaw+p.z*syaw, z=-p.x*syaw+p.z*cyaw;
        var y=p.y*ct-z*st; z=p.y*st+z*ct;
        P[i]={x:cx+x*R,y:cy-y*R,z:z};}
      ctx.clearRect(0,0,W,H);
      var s=col.scale, base=Math.max(0.9,R/330);
      ctx.strokeStyle='rgba('+col.rgb+','+(0.13*s)+')'; ctx.lineWidth=1;
      ctx.beginPath(); ctx.arc(cx,cy,R,0,6.283); ctx.stroke();
      ctx.lineWidth=1;
      var buckets=[[],[],[]];
      for(var l=0;l<links.length;l++){var A=P[links[l][0]],B=P[links[l][1]];
        var zmin=Math.min(A.z,B.z), zavg=(A.z+B.z)/2;
        var bk=zmin<0?0:(zavg<0.45?1:2);
        buckets[bk].push(A,B);}
      var alphas=[0.05*s,0.16*s,0.30*s];
      for(var b2=0;b2<3;b2++){if(!buckets[b2].length)continue;
        ctx.strokeStyle='rgba('+col.rgb+','+alphas[b2]+')'; ctx.beginPath();
        for(var m=0;m<buckets[b2].length;m+=2){ctx.moveTo(buckets[b2][m].x,buckets[b2][m].y);ctx.lineTo(buckets[b2][m+1].x,buckets[b2][m+1].y);}
        ctx.stroke();}
      var db=[[],[],[]];
      for(var d2=0;d2<P.length;d2++){var q=P[d2],bk2=q.z<0?0:(q.z<0.5?1:2); db[bk2].push(d2);}
      var da=[0.12*s,0.38*s,0.62*s];
      for(var b3=0;b3<3;b3++){ctx.fillStyle='rgba('+col.rgb+','+da[b3]+')'; ctx.beginPath();
        for(var n=0;n<db[b3].length;n++){var i2=db[b3][n],q2=P[i2];
          var rr=base*(0.7+0.6*Math.max(0,q2.z));
          if(pts[i2].node){rr*=1.9+0.5*Math.sin(t*0.0016+pts[i2].ph);}
          ctx.moveTo(q2.x+rr,q2.y); ctx.arc(q2.x,q2.y,rr,0,6.283);}
        ctx.fill();}
      ctx.fillStyle='rgba('+col.strong+','+(0.85*s)+')'; ctx.beginPath();
      for(var n2=0;n2<P.length;n2++){var q3=P[n2]; if(!pts[n2].node||q3.z<0.25)continue;
        var rr2=base*(1.1+0.35*Math.sin(t*0.0016+pts[n2].ph));
        ctx.moveTo(q3.x+rr2,q3.y); ctx.arc(q3.x,q3.y,rr2,0,6.283);}
      ctx.fill();
    }
    function frame(t){
      if(!running)return;
      var dt=Math.min(50,t-(last||t)); last=t;
      px+=(tx-px)*0.045; py+=(ty-py)*0.045;
      yaw+=dt*(0.00007+px*0.00022);
      draw(t);
      fpsN++; if(t-fpsT>=1000){window.__globeFps=Math.round(fpsN*1000/(t-fpsT)); fpsN=0; fpsT=t;}
      raf=requestAnimationFrame(frame);
    }
    function start(){if(running||reduced)return; running=true; last=0; raf=requestAnimationFrame(frame);}
    function stop(){running=false; if(raf)cancelAnimationFrame(raf);}
    function gate(){if(visible&&!document.hidden)start(); else stop();}
    resize();
    if('IntersectionObserver' in window){
      new IntersectionObserver(function(es){visible=es[0].isIntersecting; gate();},{threshold:0.02}).observe(cv);
    }
    document.addEventListener('visibilitychange',gate);
    var rz; window.addEventListener('resize',function(){clearTimeout(rz); rz=setTimeout(resize,150);});
    new MutationObserver(function(){col=colors(); if(reduced||!running)draw(0);})
      .observe(document.documentElement,{attributes:true,attributeFilter:['data-theme']});
    if(reduced){draw(0);} else {gate();}
  });
})();
</script>"#;

/// Animasi penuh situs (tetap ringan, tanpa library): peran berganti efek
/// ketik, reveal scroll, angka statistik + persen skill menghitung, partikel
/// latar, parallax hero, kartu tilt 3D + shine, tombol magnetik, kursor
/// cincin desktop, scroll progress, transisi halaman. Semua dekoratif mati
/// bila prefers-reduced-motion; scroll progress tetap jalan (indikator).
pub const ANIM_SCRIPT: &str = r#"<script>
(function(){
  var reduced=window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  var fine=window.matchMedia('(pointer: fine)').matches;
  // Scroll progress (indikator fungsional: tetap tampil saat reduced).
  var bar=document.querySelector('.scroll-progress i');
  if(bar){
    var ticking=false;
    var updBar=function(){
      ticking=false;
      var max=document.documentElement.scrollHeight-window.innerHeight;
      var p=max>0?Math.min(1,window.scrollY/max):0;
      bar.style.transform='scaleX('+p+')';
    };
    window.addEventListener('scroll',function(){if(!ticking){ticking=true;requestAnimationFrame(updBar);}},{passive:true});
    window.addEventListener('resize',updBar); updBar();
  }
  if(reduced) return;
  // Peran berganti teks dengan efek ketik.
  var role=document.querySelector('.role-rot');
  if(role){
    var roles=(role.getAttribute('data-roles')||'').split('|').filter(Boolean);
    if(roles.length>1){
      var ri=0, ci=roles[0].length, del=false;
      role.textContent=roles[0];
      (function tick(){
        var word=roles[ri], wait;
        if(!del){
          if(ci<word.length){ci++; role.textContent=word.slice(0,ci); wait=55;}
          else {del=true; wait=2100;}
        } else {
          if(ci>0){ci--; role.textContent=word.slice(0,ci); wait=28;}
          else {del=false; ri=(ri+1)%roles.length; wait=350;}
        }
        setTimeout(tick,wait);
      })();
    }
  }
  // Hitung naik sekali (statistik + persen skill).
  function countUp(el,target,suf){
    if(!el||el.dataset.counted)return; el.dataset.counted='1';
    var t0=null;
    (function step(t){
      if(!t0)t0=t;
      var p=Math.min(1,(t-t0)/1100), ease=1-Math.pow(1-p,3);
      el.textContent=Math.round(target*ease)+suf;
      if(p<1)requestAnimationFrame(step);
    })(performance.now());
  }
  // Muncul bertahap saat scroll (stagger per induk).
  var sel='.card,.stat,.section-head,.skills-card,.cta-card,.skill-row,.service,.skill,.info-card';
  var els=[].slice.call(document.querySelectorAll(sel));
  function reveal(el){
    if(el.classList.contains('in'))return;
    var sibs=el.parentElement?[].slice.call(el.parentElement.children).filter(function(x){return x.matches(sel);}):[];
    var delay=Math.min(Math.max(sibs.indexOf(el),0),7)*80;
    el.style.transitionDelay=delay+'ms';
    el.classList.add('in');
    setTimeout(function(){el.style.transitionDelay='';},750+delay);
    if(el.classList.contains('stat')){
      var b=el.querySelector('b');
      if(b){var m=b.textContent.match(/^(\d+)(\+?)$/); if(m)countUp(b,+m[1],m[2]);}
    }
    var pct=el.querySelector?el.querySelector('.skill-pct,.skill .head span'):null;
    if(el.classList.contains('skill-row')||el.classList.contains('skills-card')||el.classList.contains('skill')){
      (el.classList.contains('skills-card')?[].slice.call(el.querySelectorAll('.skill-pct')):(pct?[pct]:[]))
        .forEach(function(p){var mm=p.textContent.match(/^(\d+)%$/); if(mm)countUp(p,+mm[1],'%');});
    }
  }
  if('IntersectionObserver' in window && els.length){
    var io=new IntersectionObserver(function(entries){
      entries.forEach(function(e){ if(e.isIntersecting){io.unobserve(e.target); reveal(e.target);} });
    },{threshold:0,rootMargin:'0px 0px 10% 0px'});
    els.forEach(function(el){io.observe(el);});
    // Pengaman: elemen yang sudah masuk layar tidak boleh tetap tersembunyi
    // bila IntersectionObserver gagal memicu (mis. lompat anchor/scroll cepat).
    var sapu=function(){
      els.forEach(function(el){
        if(el.classList.contains('in'))return;
        var r=el.getBoundingClientRect();
        if(r.top<window.innerHeight*0.95&&r.bottom>0)reveal(el);
      });
    };
    window.addEventListener('scroll',sapu,{passive:true});
    setTimeout(sapu,600);setTimeout(sapu,1800);
  } else {
    els.forEach(reveal);
  }
  // Partikel latar halus: canvas tetap, DPR 1, maks ~30fps, jeda saat tab
  // tersembunyi. Jumlah kecil di HP agar tidak berat.
  (function(){
    var cv=document.createElement('canvas');
    cv.className='particle-canvas'; cv.setAttribute('aria-hidden','true');
    document.body.appendChild(cv);
    var ctx=cv.getContext('2d'); if(!ctx)return;
    var W=0,H=0,parts=[],last=0,raf=0;
    function colors(){
      var cs=getComputedStyle(document.documentElement);
      return (cs.getPropertyValue('--globe-rgb')||'96,165,250').trim();
    }
    var rgb=colors();
    function build(){
      W=window.innerWidth; H=window.innerHeight;
      cv.width=W; cv.height=H;
      var N=W<640?18:30; parts=[];
      for(var i=0;i<N;i++)parts.push({
        x:Math.random()*W, y:Math.random()*H,
        r:0.8+Math.random()*1.7, s:0.08+Math.random()*0.22,
        drift:(Math.random()-0.5)*0.12, ph:Math.random()*6.283
      });
    }
    function frame(t){
      raf=requestAnimationFrame(frame);
      if(document.hidden||t-last<42)return;
      last=t;
      ctx.clearRect(0,0,W,H);
      for(var i=0;i<parts.length;i++){var p=parts[i];
        p.y-=p.s; p.x+=p.drift+Math.sin(t*0.0006+p.ph)*0.08;
        if(p.y<-4){p.y=H+4;p.x=Math.random()*W;}
        if(p.x<-4)p.x=W+4; if(p.x>W+4)p.x=-4;
        var a=0.10+0.13*(0.5+0.5*Math.sin(t*0.001+p.ph));
        ctx.fillStyle='rgba('+rgb+','+a.toFixed(3)+')';
        ctx.beginPath(); ctx.arc(p.x,p.y,p.r,0,6.283); ctx.fill();
      }
    }
    build(); raf=requestAnimationFrame(frame);
    var rz; window.addEventListener('resize',function(){clearTimeout(rz); rz=setTimeout(build,180);});
    new MutationObserver(function(){rgb=colors();})
      .observe(document.documentElement,{attributes:true,attributeFilter:['data-theme']});
  })();
  // Parallax hero: isi melambat + memudar saat scroll, bergeser halus
  // mengikuti kursor (desktop).
  (function(){
    var hero=document.querySelector('.hero'); if(!hero)return;
    var inner=hero.querySelector('.container'), grid=hero.querySelector('.hero-grid');
    var ticking=false;
    var onScroll=function(){
      ticking=false;
      var y=window.scrollY, h=hero.offsetHeight||1;
      if(y>h+80)return;
      var p=Math.min(1,y/h);
      if(inner){inner.style.transform='translateY('+(y*0.16).toFixed(1)+'px)'; inner.style.opacity=String(1-p*0.55);}
    };
    window.addEventListener('scroll',function(){if(!ticking){ticking=true;requestAnimationFrame(onScroll);}},{passive:true});
    if(fine&&grid){
      hero.addEventListener('pointermove',function(e){
        var r=hero.getBoundingClientRect();
        var dx=(e.clientX-r.left)/r.width-0.5, dy=(e.clientY-r.top)/r.height-0.5;
        grid.style.transform='translate('+(dx*-10).toFixed(1)+'px,'+(dy*-7).toFixed(1)+'px)';
      },{passive:true});
      hero.addEventListener('pointerleave',function(){grid.style.transform='';});
    }
  })();
  // Kartu tilt 3D + shine mengikuti kursor (desktop saja).
  if(fine){
    document.querySelectorAll('.card').forEach(function(card){
      card.addEventListener('pointermove',function(e){
        if(e.pointerType!=='mouse')return;
        var r=card.getBoundingClientRect();
        var dx=(e.clientX-r.left)/r.width, dy=(e.clientY-r.top)/r.height;
        card.style.setProperty('--mx',(dx*100).toFixed(1)+'%');
        card.style.setProperty('--my',(dy*100).toFixed(1)+'%');
        card.style.transition='transform .16s ease-out,border-color .3s,box-shadow .3s';
        card.style.transform='perspective(900px) rotateX('+((0.5-dy)*7).toFixed(2)+'deg) rotateY('+((dx-0.5)*9).toFixed(2)+'deg) translateY(-6px)';
      });
      card.addEventListener('pointerleave',function(){
        card.style.transition='transform .45s cubic-bezier(.22,1,.36,1),border-color .3s,box-shadow .3s';
        card.style.transform='';
      });
    });
    // Tombol magnetik halus (semua .btn).
    document.querySelectorAll('.btn').forEach(function(btn){
      btn.addEventListener('mousemove',function(ev){
        var r=btn.getBoundingClientRect();
        var dx=(ev.clientX-r.left-r.width/2)/r.width, dy=(ev.clientY-r.top-r.height/2)/r.height;
        btn.style.transform='translate('+(dx*6).toFixed(1)+'px,'+(dy*4-2).toFixed(1)+'px)';
      });
      btn.addEventListener('mouseleave',function(){btn.style.transform='';});
    });
    // Kursor cincin ringan mengikuti dengan jeda halus; membesar di tautan.
    (function(){
      var ring=document.createElement('div'); ring.className='cursor-ring'; ring.setAttribute('aria-hidden','true');
      var dot=document.createElement('div'); dot.className='cursor-dot'; dot.setAttribute('aria-hidden','true');
      document.body.appendChild(ring); document.body.appendChild(dot);
      var mx=innerWidth/2,my=innerHeight/2,rx=mx,ry=my,shown=false;
      document.addEventListener('mousemove',function(e){
        mx=e.clientX; my=e.clientY;
        dot.style.transform='translate('+(mx-2.5)+'px,'+(my-2.5)+'px)';
        if(!shown){shown=true; ring.style.opacity='1'; dot.style.opacity='1';}
        var hot=e.target.closest&&e.target.closest('a,button,summary,input,select,textarea,.card');
        ring.classList.toggle('hot',!!hot);
      },{passive:true});
      document.addEventListener('mouseleave',function(){shown=false; ring.style.opacity='0'; dot.style.opacity='0';});
      var looping=false;
      function loop(){
        rx+=(mx-rx)*0.16; ry+=(my-ry)*0.16;
        ring.style.transform='translate('+(rx-ring.offsetWidth/2)+'px,'+(ry-ring.offsetHeight/2)+'px)';
        if(Math.abs(mx-rx)>0.4||Math.abs(my-ry)>0.4){requestAnimationFrame(loop);}
        else{looping=false;}
      }
      document.addEventListener('mousemove',function(){
        if(!looping){looping=true;requestAnimationFrame(loop);}
      },{passive:true});
    })();
  }
  // Transisi antar halaman: pudar keluar singkat sebelum navigasi internal.
  document.addEventListener('click',function(e){
    if(e.defaultPrevented||e.button!==0||e.metaKey||e.ctrlKey||e.shiftKey||e.altKey)return;
    var a=e.target.closest&&e.target.closest('a[href]'); if(!a)return;
    if(a.target==='_blank'||a.hasAttribute('download'))return;
    var url;
    try{url=new URL(a.href,location.href);}catch(err){return;}
    if(url.origin!==location.origin)return;
    if(url.pathname===location.pathname&&url.hash)return;
    e.preventDefault();
    document.body.classList.add('page-leaving');
    setTimeout(function(){location.href=url.href;},170);
  });
})();
</script>"#;

fn nav_link(active: &str, key: &str, href: &str, label: &str) -> String {
    let cls = if active == key { " class=\"active\"" } else { "" };
    format!("<a href=\"{}\"{}>{}</a>", href, cls, label)
}

/// Basis URL publik situs untuk URL absolut OG/kanonis.
/// Diambil dari pengaturan `site_url`; bawaan domain utama portofolio.
pub fn site_base(s: &Settings) -> String {
    let u = setting(s, "site_url", "https://aldi.clidi.net");
    let u = u.trim().trim_end_matches('/');
    if u.is_empty() {
        "https://aldi.clidi.net".to_string()
    } else {
        u.to_string()
    }
}

/// Ubah jalur lokal ("/uploads/x.jpg" / "uploads/x.jpg") menjadi URL absolut.
/// URL yang sudah absolut diteruskan apa adanya.
pub fn abs_url(s: &Settings, path: &str) -> String {
    let p = path.trim();
    if p.starts_with("http://") || p.starts_with("https://") {
        return p.to_string();
    }
    format!("{}/{}", site_base(s), p.trim_start_matches('/'))
}

pub fn layout(s: &Settings, title: &str, desc: &str, active: &str, body: &str) -> String {
    // Setiap halaman publik wajib punya gambar pratinjau tautan (WhatsApp,
    // Telegram, Facebook membaca og:image; tanpa itu pratinjau tampil polos).
    let (path, img) = match active {
        "home" => ("/", "/uploads/og-default.jpg"),
        "about" => ("/about", "/uploads/og-about.jpg"),
        "portfolio" => ("/portfolio", "/uploads/og-default.jpg"),
        "blog" => ("/blog", "/uploads/og-default.jpg"),
        "services" => ("/services", "/uploads/og-default.jpg"),
        "contact" => ("/contact", "/uploads/og-default.jpg"),
        _ => ("", "/uploads/og-default.jpg"),
    };
    let og_image = abs_url(s, img);
    let canonical = if path.is_empty() {
        None
    } else {
        Some(abs_url(s, path))
    };
    layout_og(
        s,
        title,
        desc,
        active,
        body,
        Some(&og_image),
        canonical.as_deref(),
        "website",
    )
}

/// Layout dengan gambar OG + URL kanonis opsional (halaman detail proyek/blog).
pub fn layout_og(
    s: &Settings,
    title: &str,
    desc: &str,
    active: &str,
    body: &str,
    og_image: Option<&str>,
    canonical: Option<&str>,
    og_type: &str,
) -> String {
    let site_name = setting(s, "site_name", "Aldi Portfolio");
    let owner = setting(s, "owner_name", "Aldi");
    let wa = setting(s, "whatsapp_number", "");
    let wa_msg = setting(s, "whatsapp_message", "Hello!");
    let wa_float = if wa.is_empty() {
        String::new()
    } else {
        format!(
            "<a class=\"wa-float\" href=\"https://wa.me/{}?text={}\" target=\"_blank\" rel=\"noopener\" aria-label=\"Chat WhatsApp\">{}</a>",
            esc(wa),
            esc(&wa_msg.replace(' ', "%20")),
            icon("message-circle", 27)
        )
    };
    let socials = [
        ("social_github", "github", "GitHub"),
        ("social_linkedin", "linkedin", "LinkedIn"),
        ("social_twitter", "twitter", "Twitter"),
        ("social_instagram", "instagram", "Instagram"),
    ]
    .iter()
    .filter_map(|(k, ic, label)| {
        let url = setting(s, k, "");
        if url.is_empty() {
            None
        } else {
            Some(format!(
                "<a class=\"social-link\" href=\"{}\" target=\"_blank\" rel=\"noopener\" aria-label=\"{}\">{}</a>",
                esc(url),
                label,
                icon(ic, 18)
            ))
        }
    })
    .collect::<Vec<_>>()
    .join("");

    let full_title = if active == "home" {
        format!("{} — {}", owner, setting(s, "owner_title", "Software Developer"))
    } else {
        format!("{} — {}", title, site_name)
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{full_title}</title>
<meta name="description" content="{desc}">
<meta property="og:title" content="{full_title}">
<meta property="og:description" content="{desc}">
<meta property="og:type" content="{og_type}">
<meta property="og:site_name" content="{site_name}">
<meta property="og:locale" content="id_ID">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="{full_title}">
<meta name="twitter:description" content="{desc}">
{og_extra}<link rel="icon" href="/favicon.svg?v=biru" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700;800;900&family=JetBrains+Mono:wght@400;500;600&display=swap" rel="stylesheet">
<link rel="stylesheet" href="/assets/style.css?v={cssv}">
<script>try{{document.documentElement.dataset.theme=localStorage.getItem('theme')||'light';}}catch(e){{document.documentElement.dataset.theme='light';}}try{{if(!window.matchMedia('(prefers-reduced-motion: reduce)').matches)document.documentElement.classList.add('js-anim');}}catch(e){{}}</script>
</head>
<body>
<div class="scroll-progress" aria-hidden="true"><i></i></div>
<header class="nav" id="navbar"><div class="container nav-inner">
<a class="logo" href="/">{owner}<span>.</span></a>
<button class="burger" onclick="document.getElementById('menu').classList.toggle('open')" aria-label="Menu">{burger}</button>
<nav class="menu" id="menu">
{nav}
</nav>
</div></header>
<main>{body}</main>
<footer class="site"><div class="container">
<div class="foot-grid">
<div>
<a class="footer-brand" href="/">{owner}<span>.</span></a>
<p>{tagline}</p>
<div class="footer-social">{socials}</div>
</div>
<div><h4>Navigasi</h4><ul>
<li><a href="/">Beranda</a></li>
<li><a href="/about">Tentang</a></li>
<li><a href="/portfolio">Portofolio</a></li>
<li><a href="/blog">Blog</a></li>
</ul></div>
<div><h4>Layanan</h4><ul>
<li><a href="/services">Semua Layanan</a></li>
<li><a href="/portfolio">Portofolio</a></li>
<li><a href="/contact">Hubungi Saya</a></li>
</ul></div>
<div><h4>Newsletter</h4>
<p>Dapatkan update tulisan dan proyek terbaru langsung ke email Anda.</p>
<form class="newsletter" method="post" action="/newsletter">
<input type="email" name="email" placeholder="Alamat email" required>
<button type="submit" aria-label="Berlangganan">{send}</button>
</form>
</div>
</div>
<div class="foot-bottom">
<span>{footer}</span>
<span>{zap} Dibangun dengan Rust — satu binary ringan.</span>
</div>
</div></footer>
<button class="theme-toggle" onclick="toggleTheme()" aria-label="Ganti tema"><span class="ic-moon">{moon}</span><span class="ic-sun">{sun}</span></button>
<button class="back-top" id="backTop" onclick="window.scrollTo({{top:0,behavior:'smooth'}})" aria-label="Kembali ke atas">{up}</button>
{wa_float}
<script>
function toggleTheme(){{var h=document.documentElement;var t=h.dataset.theme==='dark'?'light':'dark';h.dataset.theme=t;try{{localStorage.setItem('theme',t)}}catch(e){{}}}}
window.addEventListener('scroll',function(){{
  document.getElementById('navbar').classList.toggle('scrolled',window.scrollY>40);
  document.getElementById('backTop').classList.toggle('visible',window.scrollY>500);
}});
document.querySelectorAll('#menu a').forEach(function(a){{a.addEventListener('click',function(){{document.getElementById('menu').classList.remove('open')}})}});
</script>
{anim}
</body>
</html>"#,
        anim = ANIM_SCRIPT,
        cssv = crate::style::css_version(),
        full_title = esc(&full_title),
        desc = esc(desc),
        og_type = esc(og_type),
        site_name = esc(&site_name),
        og_extra = {
            // Gambar pratinjau selalu ada: halaman tanpa gambar khusus
            // memakai og-default 1200x630 agar WhatsApp/Telegram/Facebook
            // menampilkan foto, bukan kartu polos.
            let img_owned;
            let img = match og_image {
                Some(i) if !i.trim().is_empty() => i,
                _ => {
                    img_owned = abs_url(s, "/uploads/og-default.jpg");
                    &img_owned
                }
            };
            let img_abs = abs_url(s, img);
            let is_default = img_abs.ends_with("/uploads/og-default.jpg")
                || img_abs.ends_with("/uploads/og-about.jpg");
            let mut x = format!(
                "<meta property=\"og:image\" content=\"{u}\">\n\
<meta property=\"og:image:secure_url\" content=\"{u}\">\n\
<meta property=\"og:image:alt\" content=\"{alt}\">\n\
<meta name=\"twitter:image\" content=\"{u}\">\n",
                u = esc(&img_abs),
                alt = esc(&full_title),
            );
            if img_abs.ends_with(".jpg") || img_abs.ends_with(".jpeg") {
                x.push_str("<meta property=\"og:image:type\" content=\"image/jpeg\">\n");
            } else if img_abs.ends_with(".png") {
                x.push_str("<meta property=\"og:image:type\" content=\"image/png\">\n");
            }
            if is_default {
                x.push_str(
                    "<meta property=\"og:image:width\" content=\"1200\">\n\
<meta property=\"og:image:height\" content=\"630\">\n",
                );
            }
            if let Some(url) = canonical {
                if !url.is_empty() {
                    x.push_str(&format!(
                        "<meta property=\"og:url\" content=\"{}\">\n<link rel=\"canonical\" href=\"{}\">\n",
                        esc(url),
                        esc(url)
                    ));
                }
            }
            x
        },
        owner = esc(owner),
        nav = [
            nav_link(active, "home", "/", "Beranda"),
            nav_link(active, "about", "/about", "Tentang"),
            nav_link(active, "portfolio", "/portfolio", "Portofolio"),
            nav_link(active, "blog", "/blog", "Blog"),
            nav_link(active, "services", "/services", "Layanan"),
            nav_link(active, "contact", "/contact", "Kontak"),
        ]
        .join(""),
        tagline = esc(setting(s, "site_tagline", "")),
        socials = socials,
        footer = esc(setting(s, "footer_text", "")),
        wa_float = wa_float,
        burger = icon("menu", 24),
        moon = icon("moon", 20),
        sun = icon("sun", 20),
        zap = icon("zap", 14),
        send = icon("send", 18),
        up = icon("arrow-up", 20),
        body = body,
    )
}

fn thumb(row: &Row, icon_name: &str, badge: &str) -> String {
    let t = v_str(row, "thumbnail");
    let badge_html = if badge.is_empty() {
        String::new()
    } else {
        format!("<span class=\"thumb-badge\">{}</span>", esc(badge))
    };
    if t.is_empty() {
        format!("<div class=\"thumb\">{}{}</div>", badge_html, icon(icon_name, 54))
    } else {
        format!(
            "<div class=\"thumb\">{}<img src=\"{}\" alt=\"{}\" loading=\"lazy\"></div>",
            badge_html,
            esc(&t),
            esc(&v_str(row, "title"))
        )
    }
}

pub fn project_card(row: &Row) -> String {
    let techs = v_str(row, "technologies")
        .split(',')
        .filter(|t| !t.trim().is_empty())
        .take(4)
        .map(|t| crate::tech_icons::tech_chip(t.trim()))
        .collect::<Vec<_>>()
        .join("");
    let cat = v_str(row, "category_name");
    let cat_html = if cat.is_empty() {
        String::new()
    } else {
        format!("<div class=\"cat\">{}</div>", esc(&cat))
    };
    format!(
        r#"<article class="card">{thumb}<div class="body">
{cat}
<h3><a href="/portfolio/{slug}">{title}</a></h3>
<p>{desc}</p>
<div>{techs}</div>
<div class="meta"><span>{eye} {views}</span><a href="/portfolio/{slug}">Lihat detail {arrow}</a></div>
</div></article>"#,
        thumb = thumb(row, "folder-git-2", &cat),
        cat = cat_html,
        slug = esc(&v_str(row, "slug")),
        title = esc(&v_str(row, "title")),
        desc = esc(&excerpt(
            &{
                let sd = v_str(row, "short_description");
                if sd.is_empty() {
                    v_str(row, "description")
                } else {
                    sd
                }
            },
            120
        )),
        techs = techs,
        views = v_i64(row, "views"),
        eye = icon("eye", 15),
        arrow = icon("arrow-right", 15),
    )
}

pub fn blog_card(row: &Row) -> String {
    let cat = v_str(row, "category_name");
    format!(
        r#"<article class="card">{thumb}<div class="body">
<div class="meta" style="margin:0;padding:0;justify-content:flex-start;gap:16px"><span>{cal} {date}</span><span>{eye} {views}</span></div>
<h3><a href="/blog/{slug}">{title}</a></h3>
<p>{desc}</p>
<div class="meta"><a href="/blog/{slug}">Baca selengkapnya {arrow}</a></div>
</div></article>"#,
        thumb = thumb(row, "newspaper", &cat),
        slug = esc(&v_str(row, "slug")),
        title = esc(&v_str(row, "title")),
        desc = esc(&excerpt(
            &{
                let ex = v_str(row, "excerpt");
                if ex.is_empty() {
                    v_str(row, "content")
                } else {
                    ex
                }
            },
            130
        )),
        date = esc(&format_date_id(&v_str(row, "published_at"))),
        views = v_i64(row, "views"),
        cal = icon("calendar", 15),
        eye = icon("eye", 15),
        arrow = icon("arrow-right", 15),
    )
}

const PROJECT_SELECT: &str = "SELECT p.*, c.name AS category_name FROM projects p LEFT JOIN categories c ON c.id = p.category_id";
const BLOG_SELECT: &str = "SELECT b.*, c.name AS category_name FROM blogs b LEFT JOIN categories c ON c.id = b.category_id";

pub fn home(conn: &Connection, s: &Settings) -> String {
    let featured = query_rows(
        conn,
        &format!(
            "{} WHERE p.is_active = 1 ORDER BY p.is_featured DESC, p.sort_order, p.id DESC LIMIT 6",
            PROJECT_SELECT
        ),
        &[],
    );
    let posts = query_rows(
        conn,
        &format!(
            "{} WHERE b.status = 'published' ORDER BY b.published_at DESC LIMIT 3",
            BLOG_SELECT
        ),
        &[],
    );
    let testimonials = query_rows(
        conn,
        "SELECT * FROM testimonials WHERE is_active = 1 ORDER BY sort_order, id LIMIT 3",
        &[],
    );
    let skills = query_rows(
        conn,
        "SELECT * FROM skills WHERE is_active = 1 ORDER BY sort_order, id LIMIT 8",
        &[],
    );

    // Hero model sapaan: "Halo Semua 👋, Saya" + nama besar + baris peran.
    let owner_name = setting(s, "owner_name", "Aldi Irawan");
    // Nama muncul per huruf (stagger CSS); pembaca layar membaca aria-label utuh.
    let letters = |word: &str, start: usize| -> String {
        word.chars()
            .enumerate()
            .map(|(i, c)| {
                format!(
                    "<span class=\"ltr\" style=\"--i:{}\" aria-hidden=\"true\">{}</span>",
                    start + i,
                    esc(&c.to_string())
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };
    let hero_name = match owner_name.split_once(' ') {
        Some((first, rest)) => format!(
            "{}<br>{}",
            letters(first, 0),
            letters(rest, first.chars().count() + 1)
        ),
        None => letters(owner_name, 0),
    };
    // Hero beranda tanpa foto profil — foto hanya tampil di halaman Tentang.
    let wa_num = setting(s, "whatsapp_number", "");
    let contact_btn = if wa_num.trim().is_empty() {
        "<a class=\"btn ghost lg\" href=\"/contact\">Hubungi Saya</a>".to_string()
    } else {
        format!(
            "<a class=\"btn ghost lg\" href=\"https://wa.me/{}?text={}\" target=\"_blank\" rel=\"noopener\">Hubungi Saya</a>",
            esc(wa_num),
            esc(&setting(s, "whatsapp_message", "Halo Aldi, saya ingin diskusi proyek.").replace(' ', "%20"))
        )
    };

    let stat = |icon_name: &str, key: &str, label: &str| {
        format!(
            "<div class=\"stat\">{}<b>{}+</b><span>{}</span></div>",
            icon(icon_name, 28),
            esc(setting(s, key, "0")),
            label
        )
    };

    // Marquee teknologi berjalan: nama skill nyata dari DB + tumpukan inti.
    let mut tech_names: Vec<String> = skills
        .iter()
        .map(|r| v_str(r, "name"))
        .filter(|n| !n.trim().is_empty())
        .collect();
    for extra in ["Rust", "Go", "Next.js", "MySQL", "Redis", "Docker", "Telegram Bot", "QRIS"] {
        if !tech_names.iter().any(|n| n.eq_ignore_ascii_case(extra)) {
            tech_names.push(extra.to_string());
        }
    }
    let marquee = tech_names
        .iter()
        .map(|n| format!("<span class=\"marquee-item\">{}<i aria-hidden=\"true\"></i></span>", esc(n)))
        .collect::<Vec<_>>()
        .join("");

    let body = format!(
        r#"
<section class="hero">
<canvas class="globe-canvas" aria-hidden="true"></canvas>
<div class="container"><div class="hero-grid">
<div class="hero-text">
<p class="hero-greet">Halo Semua <span class="wave" aria-hidden="true">👋</span>, Saya</p>
<h1 aria-label="{owner_name}">{hero_name}</h1>
<p class="hero-role"><span class="role-rot" data-roles="{owner_title}|Marketplace Builder|Payment Gateway Builder|UMKM App Builder">{owner_title}</span><span class="caret" aria-hidden="true"></span> <a href="https://clidi.net" target="_blank" rel="noopener">Clipku Market (clidi.net)</a></p>
<p class="desc">{hero_desc}</p>
</div>
<div class="hero-cta">
<div class="hero-buttons">
<a class="btn lg" href="/portfolio">Lihat Proyek</a>
{contact_btn}
</div>
<div class="hero-social">{socials}</div>
</div>
</div></div>
</section>

<section class="stats-section"><div class="container">
<div class="stats">{stats}</div>
</div></section>

<div class="marquee" aria-label="Teknologi yang dipakai"><div class="marquee-track">{marquee}{marquee}</div></div>

<section class="block"><div class="container">
<div class="section-head"><div class="kicker">Portofolio</div><h2>Proyek Pilihan</h2>
<p>Beberapa proyek terbaik yang pernah saya kerjakan.</p></div>
<div class="grid">{projects}</div>
<div class="section-foot"><a class="btn ghost" href="/portfolio">Semua Proyek</a></div>
</div></section>

<section class="block alt"><div class="container">
<div class="section-head"><div class="kicker">Keahlian</div><h2>Skill Utama</h2></div>
<div class="skills-card"><div class="skill-rows">{skills}</div></div>
</div></section>

{testimonials_section}

<section class="block alt"><div class="container">
<div class="section-head"><div class="kicker">Blog</div><h2>Tulisan Terbaru</h2></div>
<div class="grid">{posts}</div>
<div class="section-foot"><a class="btn ghost" href="/blog">Semua Tulisan</a></div>
</div></section>

<section class="block"><div class="container">
<div class="cta-card">
<h2>Punya Proyek dalam Pikiran?</h2>
<p>Mari wujudkan ide Anda menjadi produk digital yang berkualitas. Konsultasi gratis, tanpa komitmen.</p>
<div class="cta-buttons">
<a class="btn lg" href="/contact">Mulai Proyek</a>
<a class="btn ghost lg" href="/services">Lihat Layanan</a>
</div>
</div>
</div></section>
{globe}"#,
        socials = [
            ("social_github", "github", "GitHub"),
            ("social_linkedin", "linkedin", "LinkedIn"),
            ("social_twitter", "twitter", "Twitter"),
            ("social_instagram", "instagram", "Instagram"),
        ]
        .iter()
        .filter_map(|(k, ic, label)| {
            let url = setting(s, k, "");
            if url.is_empty() {
                None
            } else {
                Some(format!(
                    "<a class=\"social-link\" href=\"{}\" target=\"_blank\" rel=\"noopener\" aria-label=\"{}\">{}</a>",
                    esc(url),
                    label,
                    icon(ic, 18)
                ))
            }
        })
        .collect::<Vec<_>>()
        .join(""),
        hero_name = hero_name,
        owner_name = esc(owner_name),
        owner_title = esc(setting(s, "owner_title", "Software Developer")),
        contact_btn = contact_btn,
        globe = GLOBE_SCRIPT,
        marquee = marquee,
        hero_desc = esc(setting(s, "hero_description", "")),
        stats = [
            stat("folder-git-2", "stats_projects", "Proyek Dibangun"),
            stat("rocket", "stats_clients", "Produk Live"),
            stat("layers", "stats_experience", "Teknologi Inti"),
            stat("github", "stats_awards", "Repo GitHub"),
        ]
        .join(""),
        projects = featured.iter().map(project_card).collect::<Vec<_>>().join(""),
        skills = skills
            .iter()
            .map(|r| {
                format!(
                    "<div class=\"skill-row\"><div class=\"skill-row-head\"><b class=\"skill-name\">{}<span>{}</span></b><span class=\"skill-pct\">{}%</span></div><div class=\"bar thin\"><i style=\"width:{}%\"></i></div></div>",
                    crate::tech_icons::skill_icons(&v_str(r, "name"), 18),
                    esc(&v_str(r, "name")),
                    v_i64(r, "percentage"),
                    v_i64(r, "percentage").clamp(0, 100)
                )
            })
            .collect::<Vec<_>>()
            .join(""),
        testimonials_section = if testimonials.is_empty() {
            String::new()
        } else {
            format!(
                "<section class=\"block\"><div class=\"container\">\n<div class=\"section-head\"><div class=\"kicker\">Testimoni</div><h2>Kata Klien</h2></div>\n<div class=\"grid\">{}</div>\n</div></section>",
                testimonials
                    .iter()
                    .map(|r| {
                        let rating = v_i64(r, "rating").clamp(0, 5);
                        let stars = icon_filled("star", 16).repeat(rating as usize)
                            + &format!("<span class=\"empty\">{}</span>", icon("star", 16))
                                .repeat((5 - rating) as usize);
                        let initial = v_str(r, "client_name")
                            .chars()
                            .next()
                            .unwrap_or('K')
                            .to_uppercase()
                            .to_string();
                        format!(
                            "<article class=\"card testi\"><div class=\"stars\">{}</div><p>“{}”</p><div class=\"who\"><div class=\"avatar\">{}</div><div><b>{}</b><span>{}{}</span></div></div></article>",
                            stars,
                            esc(&v_str(r, "content")),
                            esc(&initial),
                            esc(&v_str(r, "client_name")),
                            esc(&v_str(r, "client_position")),
                            if v_str(r, "client_company").is_empty() {
                                String::new()
                            } else {
                                format!(", {}", esc(&v_str(r, "client_company")))
                            }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("")
            )
        },
        posts = posts.iter().map(blog_card).collect::<Vec<_>>().join(""),
    );
    layout(
        s,
        setting(s, "site_tagline", "Beranda"),
        setting(s, "site_description", ""),
        "home",
        &body,
    )
}

/// "2026-12-01" -> "Des 2026" (gaya badge tanggal repo PHP).
fn short_date_id(d: &str) -> String {
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];
    let parts: Vec<&str> = d.split('-').collect();
    if parts.len() >= 2 {
        if let Ok(m) = parts[1].parse::<usize>() {
            if (1..=12).contains(&m) {
                return format!("{} {}", M[m - 1], parts[0]);
            }
        }
    }
    d.to_string()
}

/// Escape lalu ubah **teks** menjadi <strong> (kata kunci ditebalkan).
fn boldify(text: &str) -> String {
    let e = esc(text);
    let mut out = String::new();
    let mut rest = e.as_str();
    loop {
        match rest.find("**") {
            Some(i) => match rest[i + 2..].find("**") {
                Some(j) => {
                    out.push_str(&rest[..i]);
                    out.push_str("<strong>");
                    out.push_str(&rest[i + 2..i + 2 + j]);
                    out.push_str("</strong>");
                    rest = &rest[i + 2 + j + 2..];
                }
                None => {
                    out.push_str(rest);
                    break;
                }
            },
            None => {
                out.push_str(rest);
                break;
            }
        }
    }
    out
}

/// Timeline pengalaman gaya repo PHP: spine + penanda berikon + kartu
/// bertingkat (chip periode/jenis, judul bold, organisasi miring muted,
/// deskripsi ber-kata-kunci, poin pencapaian, chip teknologi).
/// Desktop zigzag mengelilingi spine tengah; HP spine kiri.
fn timeline_html(experience: &[Row]) -> String {
    experience
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let typ = v_str(r, "type");
            let (type_label, type_icon) = match typ.as_str() {
                "education" => ("Pendidikan", "graduation-cap"),
                "certification" => ("Sertifikasi", "award"),
                _ => ("Pengalaman", "briefcase"),
            };
            let current = v_i64(r, "is_current") == 1;
            let start = v_str(r, "start_date");
            let period = if current {
                format!(
                    "{} — <span class=\"badge-current\">Sekarang</span>",
                    esc(&short_date_id(&start))
                )
            } else if start.trim().is_empty() {
                // Tanpa tahun mulai yang pasti: tampilkan tahun lulus saja.
                format!("Lulus {}", esc(&short_date_id(&v_str(r, "end_date"))))
            } else {
                format!(
                    "{} — {}",
                    esc(&short_date_id(&start)),
                    esc(&short_date_id(&v_str(r, "end_date")))
                )
            };
            let org = {
                let company = v_str(r, "company");
                let loc = v_str(r, "location");
                if company.is_empty() && loc.is_empty() {
                    String::new()
                } else {
                    let loc_html = if loc.is_empty() {
                        String::new()
                    } else {
                        format!("<span class=\"tl2-loc\">{} {}</span>", icon("map-pin", 13), esc(&loc))
                    };
                    format!(
                        "<p class=\"tl2-org\">{} <em>{}</em>{}</p>",
                        icon("building-2", 14),
                        esc(&company),
                        loc_html
                    )
                }
            };
            let desc = {
                let d = v_str(r, "description");
                if d.trim().is_empty() {
                    String::new()
                } else {
                    format!("<p class=\"tl2-desc\">{}</p>", boldify(&d))
                }
            };
            let highlights: Vec<String> = v_str(r, "highlights")
                .lines()
                .map(|l| l.trim().trim_start_matches("- ").trim_start_matches("• ").trim().to_string())
                .filter(|l| !l.is_empty())
                .map(|l| format!("<li>{}<span>{}</span></li>", icon("circle-check", 16), boldify(&l)))
                .collect();
            let highlights_html = if highlights.is_empty() {
                String::new()
            } else {
                format!("<ul class=\"tl2-points\">{}</ul>", highlights.join(""))
            };
            let techs: Vec<String> = v_str(r, "technologies")
                .split(',')
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .map(|t| crate::tech_icons::tech_chip(&t))
                .collect();
            let techs_html = if techs.is_empty() {
                String::new()
            } else {
                format!("<div class=\"tl2-techs\">{}</div>", techs.join(""))
            };
            format!(
                "<div class=\"tl2-item {side}\" data-type=\"{typ}\">\
<div class=\"tl2-marker{cur}\">{marker_icon}</div>\
<article class=\"tl2-card\">\
<div class=\"tl2-head\"><span class=\"tl2-date\">{cal} {period}</span><span class=\"tl2-type badge-{typ}\">{type_label}</span></div>\
<h3 class=\"tl2-title\">{title}</h3>{org}{desc}{highlights}{techs}\
</article></div>",
                side = if i % 2 == 0 { "left" } else { "right" },
                typ = esc(&typ),
                cur = if current { " current" } else { "" },
                marker_icon = icon(type_icon, 15),
                cal = icon("calendar", 14),
                period = period,
                type_label = type_label,
                title = esc(&v_str(r, "title")),
                org = org,
                desc = desc,
                highlights = highlights_html,
                techs = techs_html,
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

pub fn about(conn: &Connection, s: &Settings) -> String {
    let skills = query_rows(
        conn,
        "SELECT * FROM skills WHERE is_active = 1 ORDER BY sort_order, id",
        &[],
    );
    let experience = query_rows(
        conn,
        "SELECT * FROM experience ORDER BY sort_order, start_date DESC",
        &[],
    );
    let avatar = setting(s, "owner_avatar", "");
    let avatar_html = if avatar.is_empty() {
        String::new()
    } else {
        format!(
            "<img src=\"{}\" alt=\"{}\" style=\"width:170px;height:170px;object-fit:cover;border-radius:50%;margin:0 auto 22px;border:4px solid var(--accent)\">",
            esc(avatar),
            esc(setting(s, "owner_name", ""))
        )
    };
    let body = format!(
        r#"
<section class="page-head"><canvas class="globe-canvas" aria-hidden="true"></canvas><div class="container">
{avatar}
<h1>Tentang Saya</h1>
<p><b>{name}</b> — {title}</p>
</div></section>
<section class="block"><div class="container">
<div class="article"><p class="prose">{bio}</p>
<div class="grid two mt">
<div class="info-card">{mail}<h3>Email</h3><p>{email}</p></div>
<div class="info-card">{pin}<h3>Lokasi</h3><p>{address}</p></div>
</div></div>
</div></section>
<section class="block alt"><div class="container">
<div class="section-head"><div class="kicker">Keahlian</div><h2>Skill &amp; Teknologi</h2></div>
<div class="skills-card"><div class="skill-rows">{skills}</div></div>
</div></section>
<section class="block"><div class="container">
<div class="section-head"><div class="kicker">Perjalanan</div><h2>Pengalaman &amp; Pendidikan</h2></div>
<div class="tl-tabs" role="tablist">
<button class="tl-tab active" data-type="all" type="button">Semua</button>
<button class="tl-tab" data-type="work" type="button">Pengalaman</button>
<button class="tl-tab" data-type="education" type="button">Pendidikan</button>
<button class="tl-tab" data-type="certification" type="button">Sertifikasi</button>
</div>
<div class="timeline2">{timeline}</div>
<script>
(function(){{
  var tabs=document.querySelectorAll('.tl-tab');
  tabs.forEach(function(t){{t.addEventListener('click',function(){{
    tabs.forEach(function(x){{x.classList.remove('active')}});t.classList.add('active');
    var f=t.getAttribute('data-type');
    document.querySelectorAll('.tl2-item').forEach(function(it){{
      it.style.display=(f==='all'||it.getAttribute('data-type')===f)?'':'none';
    }});
  }})}});
  var items=document.querySelectorAll('.tl2-item');
  if('IntersectionObserver' in window && !window.matchMedia('(prefers-reduced-motion: reduce)').matches){{
    var io=new IntersectionObserver(function(es){{es.forEach(function(e){{if(e.isIntersecting){{e.target.classList.add('in');io.unobserve(e.target)}}}})}},{{threshold:0,rootMargin:'0px 0px 10% 0px'}});
    items.forEach(function(it,i){{it.style.transitionDelay=(i%3)*90+'ms';io.observe(it)}});
  }}else{{items.forEach(function(it){{it.classList.add('in')}})}}
}})();
</script>
{globe}
</div></section>"#,
        avatar = avatar_html,
        name = esc(setting(s, "owner_name", "Aldi")),
        title = esc(setting(s, "owner_title", "")),
        bio = esc(setting(s, "owner_bio", "")),
        email = esc(setting(s, "owner_email", "")),
        address = esc(setting(s, "owner_address", "")),
        mail = icon("mail", 32),
        pin = icon("map-pin", 32),
        skills = skills
            .iter()
            .map(|r| {
                format!(
                    "<div class=\"skill-row\"><div class=\"skill-row-head\"><b class=\"skill-name\">{}<span>{}</span></b><span class=\"skill-pct\">{}%</span></div><div class=\"bar thin\"><i style=\"width:{}%\"></i></div></div>",
                    crate::tech_icons::skill_icons(&v_str(r, "name"), 18),
                    esc(&v_str(r, "name")),
                    v_i64(r, "percentage"),
                    v_i64(r, "percentage").clamp(0, 100)
                )
            })
            .collect::<Vec<_>>()
            .join(""),
        timeline = timeline_html(&experience),
        globe = GLOBE_SCRIPT,
    );
    layout(s, "Tentang", setting(s, "owner_bio", ""), "about", &body)
}

pub fn portfolio_list(conn: &Connection, s: &Settings, cat_slug: &str) -> String {
    let cats = query_rows(
        conn,
        "SELECT * FROM categories WHERE type = 'project' AND is_active = 1 ORDER BY sort_order, id",
        &[],
    );
    let projects = if cat_slug.is_empty() {
        query_rows(
            conn,
            &format!(
                "{} WHERE p.is_active = 1 ORDER BY p.sort_order, p.id DESC",
                PROJECT_SELECT
            ),
            &[],
        )
    } else {
        query_rows(
            conn,
            &format!(
                "{} WHERE p.is_active = 1 AND c.slug = ?1 ORDER BY p.sort_order, p.id DESC",
                PROJECT_SELECT
            ),
            &[&cat_slug],
        )
    };
    let mut filters = format!(
        "<a href=\"/portfolio\"{}>Semua</a>",
        if cat_slug.is_empty() { " class=\"active\"" } else { "" }
    );
    for c in &cats {
        let slug = v_str(c, "slug");
        filters.push_str(&format!(
            "<a href=\"/portfolio?kategori={}\"{}>{}</a>",
            esc(&slug),
            if slug == cat_slug { " class=\"active\"" } else { "" },
            esc(&v_str(c, "name"))
        ));
    }
    let grid = if projects.is_empty() {
        "<p class=\"center\">Belum ada proyek di kategori ini.</p>".to_string()
    } else {
        format!(
            "<div class=\"grid\">{}</div>",
            projects.iter().map(project_card).collect::<Vec<_>>().join("")
        )
    };
    let body = format!(
        r#"<section class="page-head"><div class="container">
<h1>Portofolio</h1><p>Kumpulan proyek yang pernah saya kerjakan.</p>
</div></section>
<section class="block"><div class="container">
<div class="filters">{}</div>{}
</div></section>"#,
        filters, grid
    );
    layout(s, "Portofolio", "Kumpulan proyek pilihan", "portfolio", &body)
}

/// Satu seksi studi kasus; kosong berarti tidak dirender.
fn case_section(kicker: &str, title: &str, inner: &str) -> String {
    if inner.trim().is_empty() {
        return String::new();
    }
    format!(
        "<section class=\"case-sec\"><div class=\"kicker\">{}</div><h2>{}</h2>{}</section>",
        esc(kicker),
        esc(title),
        inner
    )
}

pub fn portfolio_detail(conn: &Connection, s: &Settings, slug: &str, base_url: &str) -> Option<String> {
    let row = query_one(
        conn,
        &format!("{} WHERE p.slug = ?1 AND p.is_active = 1", PROJECT_SELECT),
        &[&slug],
    )?;
    conn.execute(
        "UPDATE projects SET views = views + 1 WHERE id = ?1",
        rusqlite::params![v_i64(&row, "id")],
    )
    .ok();
    let title = v_str(&row, "title");
    let views = v_i64(&row, "views") + 1;
    let page_url = format!("{}/portfolio/{}", base_url.trim_end_matches('/'), slug);
    let og_image = {
        let t = v_str(&row, "thumbnail");
        if t.trim().is_empty() {
            abs_url(s, "/uploads/og-default.jpg")
        } else {
            abs_url(s, &t)
        }
    };

    // --- 1. Kepala studi kasus: banner + overlay judul/kategori + tombol ---
    let mut head_links = String::new();
    if !v_str(&row, "demo_url").is_empty() {
        head_links.push_str(&format!(
            "<a class=\"btn\" href=\"{}\" target=\"_blank\" rel=\"noopener\">{} Lihat Demo</a>",
            esc(&v_str(&row, "demo_url")),
            icon("external-link", 16)
        ));
    }
    if !v_str(&row, "github_url").is_empty() {
        head_links.push_str(&format!(
            "<a class=\"btn ghost on-img\" href=\"{}\" target=\"_blank\" rel=\"noopener\">{} GitHub</a>",
            esc(&v_str(&row, "github_url")),
            icon("github", 16)
        ));
    }
    let cat_chip = if v_str(&row, "category_name").is_empty() {
        String::new()
    } else {
        format!("<span class=\"chip on-img\">{}</span>", esc(&v_str(&row, "category_name")))
    };
    let short = v_str(&row, "short_description");
    let head_inner = format!(
        "<div class=\"case-head-inner\">{cat}<h1>{title}</h1>{short}<div class=\"case-head-btns\">{links}</div></div>",
        cat = cat_chip,
        title = esc(&title),
        short = if short.trim().is_empty() {
            String::new()
        } else {
            format!("<p class=\"case-short\">{}</p>", esc(&short))
        },
        links = head_links,
    );
    // Banner hero tanpa teks (<slug>-hero.jpg) lebih diutamakan agar judul
    // overlay tidak bertabrakan dengan teks bawaan banner kartu.
    let hero_src = {
        let hero_file = format!("uploads/{}-hero.jpg", slug);
        if std::path::Path::new(&hero_file).exists() {
            format!("/uploads/{}-hero.jpg", slug)
        } else {
            v_str(&row, "thumbnail")
        }
    };
    let case_head = if hero_src.is_empty() {
        format!("<div class=\"case-head no-img\">{}</div>", head_inner)
    } else {
        format!(
            "<div class=\"case-head\"><img class=\"case-banner\" src=\"{}\" alt=\"{}\"><div class=\"case-shade\"></div>{}</div>",
            esc(&hero_src),
            esc(&title),
            head_inner
        )
    };

    // --- 2. Bar info proyek ---
    let year = v_str(&row, "project_date").chars().take(4).collect::<String>();
    let info_item = |label: &str, value: &str| -> String {
        if value.trim().is_empty() {
            String::new()
        } else {
            format!(
                "<div class=\"info-item\"><span>{}</span><b>{}</b></div>",
                esc(label),
                esc(value)
            )
        }
    };
    let info_bar = format!(
        "<div class=\"info-bar\">{}{}{}{}{}<div class=\"info-item\"><span>Dilihat</span><b class=\"views-b\">{} {} kali</b></div></div>",
        info_item("Peran", &v_str(&row, "role")),
        info_item("Tahun", &year),
        info_item("Kategori", &v_str(&row, "category_name")),
        info_item("Status", &v_str(&row, "status")),
        info_item("Klien", &v_str(&row, "client_name")),
        icon("eye", 15),
        views,
    );

    // --- 3. Seksi studi kasus ---
    let summary = case_section(
        "Ringkasan",
        "Tentang Proyek Ini",
        &format!("<div class=\"prose\">{}</div>", render_content(&v_str(&row, "description"))),
    );
    let problem = {
        let p = v_str(&row, "problem");
        if p.trim().is_empty() {
            String::new()
        } else {
            case_section("Masalah", "Tantangan yang Dihadapi", &format!("<div class=\"prose\">{}</div>", render_content(&p)))
        }
    };
    let solution = {
        let p = v_str(&row, "solution");
        if p.trim().is_empty() {
            String::new()
        } else {
            case_section("Solusi", "Cara Saya Menyelesaikannya", &format!("<div class=\"prose\">{}</div>", render_content(&p)))
        }
    };
    let features = {
        let items: Vec<String> = v_str(&row, "features")
            .lines()
            .map(|l| l.trim().trim_start_matches("- ").trim_start_matches("• ").trim().to_string())
            .filter(|l| !l.is_empty())
            .map(|l| format!("<li>{}<span>{}</span></li>", icon("circle-check", 18), esc(&l)))
            .collect();
        if items.is_empty() {
            String::new()
        } else {
            case_section("Fitur Utama", "Yang Dibangun", &format!("<ul class=\"feat-list\">{}</ul>", items.join("")))
        }
    };
    let results = {
        let p = v_str(&row, "results");
        if p.trim().is_empty() {
            String::new()
        } else {
            case_section("Hasil", "Hasil & Bukti", &format!("<div class=\"prose\">{}</div>", render_content(&p)))
        }
    };

    // --- 4. Galeri screenshot (pola repo PHP: gambar utama + thumbnail) ---
    let gallery = {
        let srcs: Vec<String> = v_str(&row, "gallery")
            .lines()
            .flat_map(|l| l.split(','))
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .take(4)
            .collect();
        if srcs.is_empty() {
            String::new()
        } else {
            let thumbs: Vec<String> = srcs
                .iter()
                .enumerate()
                .map(|(i, src)| {
                    format!(
                        "<button class=\"gal-thumb{}\" type=\"button\" data-src=\"{}\" aria-label=\"Tangkapan layar {}\"><img src=\"{}\" alt=\"\" loading=\"lazy\"></button>",
                        if i == 0 { " active" } else { "" },
                        esc(src),
                        i + 1,
                        esc(src)
                    )
                })
                .collect();
            case_section(
                "Galeri",
                "Tangkapan Layar",
                &format!(
                    "<div class=\"gal-main\"><img id=\"galMain\" src=\"{}\" alt=\"{} — tangkapan layar 1\"></div>\
<div class=\"gal-thumbs\">{}</div>\
<script>(function(){{var m=document.getElementById('galMain');document.querySelectorAll('.gal-thumb').forEach(function(t){{t.addEventListener('click',function(){{m.src=t.getAttribute('data-src');document.querySelectorAll('.gal-thumb').forEach(function(x){{x.classList.remove('active')}});t.classList.add('active')}})}})}})();</script>",
                    esc(&srcs[0]),
                    esc(&title),
                    thumbs.join("")
                ),
            )
        }
    };

    // --- 5. Teknologi menonjol ---
    let tech_cards: Vec<String> = v_str(&row, "technologies")
        .split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .map(|t| {
            let ic = crate::tech_icons::tech_icon(&t, 26).unwrap_or_else(|| icon("code", 26));
            let role = crate::tech_icons::tech_role(&t)
                .map(|r| format!("<small>{}</small>", esc(r)))
                .unwrap_or_default();
            format!(
                "<div class=\"tech-card\"><span class=\"tech-card-ic\">{}</span><span class=\"tech-card-tx\"><b>{}</b>{}</span></div>",
                ic,
                esc(&t),
                role
            )
        })
        .collect();
    let tech_section = if tech_cards.is_empty() {
        String::new()
    } else {
        case_section(
            "Teknologi",
            "Stack yang Dipakai",
            &format!("<div class=\"tech-grid\">{}</div>", tech_cards.join("")),
        )
    };

    // --- 9. Bagikan ---
    let share_text = format!("{} — portofolio Aldi Irawan", title);
    let share = format!(
        "<div class=\"share-row\"><span>Bagikan:</span>\
<a class=\"share-btn\" href=\"https://wa.me/?text={}\" target=\"_blank\" rel=\"noopener\" aria-label=\"Bagikan ke WhatsApp\">{}</a>\
<a class=\"share-btn\" href=\"https://t.me/share/url?url={}&text={}\" target=\"_blank\" rel=\"noopener\" aria-label=\"Bagikan ke Telegram\">{}</a>\
<button class=\"share-btn\" type=\"button\" onclick=\"copyLink(this)\" aria-label=\"Salin tautan\">{}</button></div>\
<script>function copyLink(b){{var u='{}';function done(){{b.classList.add('copied');b.setAttribute('aria-label','Tautan tersalin');setTimeout(function(){{b.classList.remove('copied')}},1600)}}if(navigator.clipboard&&navigator.clipboard.writeText){{navigator.clipboard.writeText(u).then(done).catch(done)}}else{{var t=document.createElement('textarea');t.value=u;document.body.appendChild(t);t.select();try{{document.execCommand('copy')}}catch(e){{}}t.remove();done()}}}}</script>",
        esc(&format!("{} {}", share_text, page_url).replace(' ', "%20")),
        icon("message-circle", 18),
        esc(&page_url),
        esc(&share_text.replace(' ', "%20")),
        icon("send", 18),
        icon("link", 18),
        esc(&page_url),
    );

    // --- 6. Sebelumnya/berikutnya + proyek terkait ---
    let ordered = query_rows(
        conn,
        &format!("{} WHERE p.is_active = 1 ORDER BY p.sort_order, p.id DESC", PROJECT_SELECT),
        &[],
    );
    let pos = ordered.iter().position(|r| v_i64(r, "id") == v_i64(&row, "id"));
    let nav_card = |r: &Row, dir: &str, arrow: &str| -> String {
        format!(
            "<a class=\"pn-card\" href=\"/portfolio/{}\"><span class=\"pn-dir\">{} {}</span><b>{}</b></a>",
            esc(&v_str(r, "slug")),
            arrow,
            dir,
            esc(&v_str(r, "title"))
        )
    };
    let prev_next = match pos {
        Some(i) => {
            let prev = if i > 0 { nav_card(&ordered[i - 1], "Sebelumnya", &icon("arrow-left", 15)) } else { String::new() };
            let next = if i + 1 < ordered.len() { nav_card(&ordered[i + 1], "Berikutnya", &icon("arrow-right", 15)) } else { String::new() };
            if prev.is_empty() && next.is_empty() {
                String::new()
            } else {
                format!("<nav class=\"pn-nav\">{}{}</nav>", prev, next)
            }
        }
        None => String::new(),
    };
    let related = {
        let cat_id = v_i64(&row, "category_id");
        let mut rel: Vec<&Row> = ordered
            .iter()
            .filter(|r| v_i64(r, "id") != v_i64(&row, "id") && cat_id > 0 && v_i64(r, "category_id") == cat_id)
            .collect();
        if rel.len() < 3 {
            for r in ordered.iter().filter(|r| v_i64(r, "id") != v_i64(&row, "id") && v_i64(r, "is_featured") == 1) {
                if !rel.iter().any(|x| v_i64(x, "id") == v_i64(r, "id")) {
                    rel.push(r);
                }
                if rel.len() >= 3 {
                    break;
                }
            }
        }
        rel.truncate(3);
        if rel.is_empty() {
            String::new()
        } else {
            format!(
                "<section class=\"case-sec wide\"><div class=\"kicker\">Jelajahi</div><h2>Proyek Terkait</h2><div class=\"grid\">{}</div></section>",
                rel.iter().map(|r| project_card(r)).collect::<Vec<_>>().join("")
            )
        }
    };

    // --- 7. CTA penutup ---
    let wa = setting(s, "whatsapp_number", "");
    let cta = {
        let wa_btn = if wa.is_empty() {
            String::new()
        } else {
            let msg = format!(
                "Halo Aldi, saya melihat proyek {} di portofolio Anda dan ingin diskusi proyek serupa.",
                title
            );
            format!(
                "<a class=\"btn\" href=\"https://wa.me/{}?text={}\" target=\"_blank\" rel=\"noopener\">{} Diskusi via WhatsApp</a>",
                esc(wa),
                esc(&msg.replace(' ', "%20")),
                icon("message-circle", 16)
            )
        };
        format!(
            "<section class=\"cta-box\"><h2>Punya proyek serupa?</h2><p>Saya membantu membangun marketplace, aplikasi UMKM, bot Telegram, dan integrasi QRIS — dari ide sampai live dan terawat.</p><div class=\"case-head-btns\">{}<a class=\"btn ghost\" href=\"/contact\">Hubungi Saya</a></div></section>",
            wa_btn
        )
    };

    let body = format!(
        r#"<section class="block case-top"><div class="container">
<nav class="breadcrumb" aria-label="Breadcrumb"><a href="/">Beranda</a><span class="sep">{chev}</span><a href="/portfolio">Portofolio</a><span class="sep">{chev}</span><span class="current">{title}</span></nav>
{case_head}
{info_bar}
<article class="case-body">
{summary}
{problem}
{solution}
{features}
{gallery}
{results}
{tech_section}
{share}
</article>
{prev_next}
{related}
{cta}
</div></section>"#,
        chev = icon("chevron-right", 14),
        title = esc(&title),
        case_head = case_head,
        info_bar = info_bar,
        summary = summary,
        problem = problem,
        solution = solution,
        features = features,
        gallery = gallery,
        results = results,
        tech_section = tech_section,
        share = share,
        prev_next = prev_next,
        related = related,
        cta = cta,
    );
    Some(layout_og(
        s,
        &title,
        &excerpt(&short, 150),
        "portfolio",
        &body,
        Some(&og_image),
        Some(&page_url),
        "article",
    ))
}

pub fn blog_list(conn: &Connection, s: &Settings, cat_slug: &str, q: &str) -> String {
    let cats = query_rows(
        conn,
        "SELECT * FROM categories WHERE type = 'blog' AND is_active = 1 ORDER BY sort_order, id",
        &[],
    );
    let like = format!("%{}%", q);
    let posts = query_rows(
        conn,
        &format!(
            "{} WHERE b.status = 'published' AND (?1 = '' OR c.slug = ?1) AND (?2 = '' OR b.title LIKE ?3 OR b.content LIKE ?3) ORDER BY b.published_at DESC",
            BLOG_SELECT
        ),
        &[&cat_slug, &q, &like],
    );
    let mut filters = format!(
        "<a href=\"/blog\"{}>Semua</a>",
        if cat_slug.is_empty() { " class=\"active\"" } else { "" }
    );
    for c in &cats {
        let slug = v_str(c, "slug");
        filters.push_str(&format!(
            "<a href=\"/blog?kategori={}\"{}>{}</a>",
            esc(&slug),
            if slug == cat_slug { " class=\"active\"" } else { "" },
            esc(&v_str(c, "name"))
        ));
    }
    let grid = if posts.is_empty() {
        "<p class=\"center\">Tidak ada tulisan yang cocok.</p>".to_string()
    } else {
        format!(
            "<div class=\"grid\">{}</div>",
            posts.iter().map(blog_card).collect::<Vec<_>>().join("")
        )
    };
    let body = format!(
        r#"<section class="page-head"><div class="container">
<h1>Blog</h1><p>Catatan, tutorial, dan tips seputar pengembangan web.</p>
<form method="get" action="/blog" style="max-width:480px;margin:26px auto 0;display:flex;gap:8px">
<input type="text" name="q" value="{q}" placeholder="Cari tulisan…" style="flex:1;padding:12px 16px;border:1px solid var(--border);border-radius:999px;background:var(--card);color:var(--text);font:inherit">
<button class="btn" type="submit">Cari</button>
</form>
</div></section>
<section class="block"><div class="container">
<div class="filters">{filters}</div>{grid}
</div></section>"#,
        q = esc(q),
        filters = filters,
        grid = grid
    );
    layout(s, "Blog", "Tulisan dan tutorial", "blog", &body)
}

pub fn blog_detail(conn: &Connection, s: &Settings, slug: &str, flash: &str) -> Option<String> {
    let row = query_one(
        conn,
        &format!("{} WHERE b.slug = ?1 AND b.status = 'published'", BLOG_SELECT),
        &[&slug],
    )?;
    conn.execute(
        "UPDATE blogs SET views = views + 1 WHERE id = ?1",
        rusqlite::params![v_i64(&row, "id")],
    )
    .ok();
    let comments = query_rows(
        conn,
        "SELECT * FROM comments WHERE blog_id = ?1 AND is_approved = 1 ORDER BY created_at",
        &[&v_i64(&row, "id")],
    );
    let tags = v_str(&row, "tags")
        .split(',')
        .filter(|t| !t.trim().is_empty())
        .map(|t| format!("<span class=\"tag\">#{}</span>", esc(t.trim())))
        .collect::<Vec<_>>()
        .join("");
    let thumb_html = if v_str(&row, "thumbnail").is_empty() {
        String::new()
    } else {
        format!(
            "<img class=\"hero-img\" src=\"{}\" alt=\"{}\">",
            esc(&v_str(&row, "thumbnail")),
            esc(&v_str(&row, "title"))
        )
    };
    let flash_html = if flash.is_empty() {
        String::new()
    } else {
        format!("<div class=\"alert ok\">{}</div>", esc(flash))
    };
    let comments_html = if comments.is_empty() {
        "<p style=\"color:var(--muted)\">Belum ada komentar. Jadilah yang pertama!</p>".to_string()
    } else {
        comments
            .iter()
            .map(|c| {
                format!(
                    "<div class=\"comment\"><span class=\"who\">{}</span><span class=\"when\">{}</span><p>{}</p></div>",
                    esc(&v_str(c, "name")),
                    esc(&format_date_id(&v_str(c, "created_at"))),
                    esc(&v_str(c, "content"))
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };
    let body = format!(
        r#"<section class="block" style="padding-top:130px"><div class="container"><article class="article">
<a href="/blog">{back} Kembali ke Blog</a>
<h1>{title}</h1>
<div class="meta">{cat}<span>{cal} {date}</span><span>{eye} {views} kali dibaca</span></div>
{thumb}
<div class="prose">{content}</div>
<div class="mt">{tags}</div>
<hr style="border:none;border-top:1px solid var(--border);margin:44px 0">
<h2 style="margin-bottom:20px">Komentar ({count})</h2>
{flash}
{comments}
<h3 style="margin:30px 0 16px">Tulis Komentar</h3>
<form method="post" action="/blog/{slug}/comment">
<div class="form-grid">
<div class="field"><label>Nama *</label><input type="text" name="name" required maxlength="100"></div>
<div class="field"><label>Email *</label><input type="email" name="email" required maxlength="100"></div>
</div>
<div class="field"><label>Komentar *</label><textarea name="content" required maxlength="2000"></textarea></div>
<input type="text" name="website" style="display:none" tabindex="-1" autocomplete="off">
<button class="btn" type="submit">Kirim Komentar</button>
<p style="color:var(--muted);font-size:.88rem;margin-top:10px">Komentar tampil setelah disetujui admin.</p>
</form>
</article></div></section>"#,
        title = esc(&v_str(&row, "title")),
        cat = if v_str(&row, "category_name").is_empty() {
            String::new()
        } else {
            format!("<span class=\"chip\">{}</span>", esc(&v_str(&row, "category_name")))
        },
        date = esc(&format_date_id(&v_str(&row, "published_at"))),
        views = v_i64(&row, "views") + 1,
        thumb = thumb_html,
        content = render_content(&v_str(&row, "content")),
        tags = tags,
        count = comments.len(),
        flash = flash_html,
        comments = comments_html,
        slug = esc(slug),
        back = icon("arrow-left", 16),
        cal = icon("calendar", 15),
        eye = icon("eye", 15),
    );
    let og_image = {
        let t = v_str(&row, "thumbnail");
        if t.trim().is_empty() {
            abs_url(s, "/uploads/og-default.jpg")
        } else {
            abs_url(s, &t)
        }
    };
    let page_url = abs_url(s, &format!("/blog/{}", slug));
    Some(layout_og(
        s,
        &v_str(&row, "title"),
        &excerpt(&v_str(&row, "excerpt"), 150),
        "blog",
        &body,
        Some(&og_image),
        Some(&page_url),
        "article",
    ))
}

pub fn services_page(conn: &Connection, s: &Settings) -> String {
    let services = query_rows(
        conn,
        "SELECT * FROM services WHERE is_active = 1 ORDER BY sort_order, id",
        &[],
    );
    let faqs = query_rows(
        conn,
        "SELECT * FROM faqs WHERE is_active = 1 ORDER BY sort_order, id",
        &[],
    );
    let cards = services
        .iter()
        .map(|r| {
            let features = v_str(r, "features")
                .split(',')
                .filter(|f| !f.trim().is_empty())
                .map(|f| format!("<li>{}</li>", esc(f.trim())))
                .collect::<Vec<_>>()
                .join("");
            let price = v_f64(r, "price");
            let price_html = if price > 0.0 {
                format!(
                    "<div class=\"price\">{}</div><div class=\"per\">mulai dari / {}</div>",
                    rupiah(price),
                    esc(&v_str(r, "price_unit"))
                )
            } else {
                "<div class=\"price\">Hubungi saya</div>".to_string()
            };
            format!(
                r#"<article class="card service">
<div class="icon">{icon}</div>
<h3>{title}</h3>
<p>{desc}</p>
{price}
<ul>{features}</ul>
<a class="btn" href="/contact?subjek={subject}">Pesan Layanan</a>
</article>"#,
                icon = {
                    let i = v_str(r, "icon");
                    if has_icon(&i) {
                        icon(&i, 38)
                    } else if i.is_empty() || i.starts_with("fa") {
                        icon("code", 38)
                    } else {
                        esc(&i)
                    }
                },
                title = esc(&v_str(r, "title")),
                desc = esc(&v_str(r, "description")),
                price = price_html,
                features = features,
                subject = esc(&v_str(r, "title").replace(' ', "%20")),
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let faq_html = faqs
        .iter()
        .map(|r| {
            format!(
                "<details><summary>{}{}</summary><p>{}</p></details>",
                esc(&v_str(r, "question")),
                icon("chevron-down", 20),
                esc(&v_str(r, "answer"))
            )
        })
        .collect::<Vec<_>>()
        .join("");
    let body = format!(
        r#"<section class="page-head"><div class="container">
<h1>Layanan</h1><p>Apa yang bisa saya bantu untuk proyek Anda.</p>
</div></section>
<section class="block"><div class="container"><div class="grid">{}</div></div></section>
<section class="block alt"><div class="container">
<div class="section-head"><div class="kicker">FAQ</div><h2>Sering Ditanyakan</h2></div>
<div class="faq">{}</div>
</div></section>"#,
        cards, faq_html
    );
    layout(s, "Layanan", "Layanan pengembangan web", "services", &body)
}

pub fn contact_page(s: &Settings, flash: &str, subject: &str) -> String {
    let flash_html = if flash.is_empty() {
        String::new()
    } else if flash.starts_with("ERR:") {
        format!("<div class=\"alert err\">{}</div>", esc(&flash[4..]))
    } else {
        format!("<div class=\"alert ok\">{}</div>", esc(flash))
    };
    let wa = setting(s, "whatsapp_number", "");
    let wa_card = if wa.is_empty() {
        String::new()
    } else {
        format!(
            "<div class=\"info-card\">{}<h3>WhatsApp</h3><p><a href=\"https://wa.me/{}\" target=\"_blank\" rel=\"noopener\">+{}</a></p></div>",
            icon("message-circle", 32),
            esc(wa),
            esc(wa)
        )
    };
    let body = format!(
        r#"<section class="page-head"><div class="container">
<h1>Kontak</h1><p>Punya proyek atau pertanyaan? Kirim pesan, saya balas secepatnya.</p>
</div></section>
<section class="block"><div class="container"><div class="contact-grid">
<div>
<div class="info-card">{mail}<h3>Email</h3><p>{email}</p></div>
<div class="info-card">{phone_ic}<h3>Telepon</h3><p>{phone}</p></div>
<div class="info-card">{pin}<h3>Alamat</h3><p>{address}</p></div>
{wa_card}
</div>
<div class="panel">
{flash}
<form method="post" action="/contact">
<div class="form-grid">
<div class="field"><label>Nama *</label><input type="text" name="name" required maxlength="100"></div>
<div class="field"><label>Email *</label><input type="email" name="email" required maxlength="100"></div>
<div class="field"><label>Telepon</label><input type="text" name="phone" maxlength="30"></div>
<div class="field"><label>Subjek *</label><input type="text" name="subject" required maxlength="200" value="{subject}"></div>
</div>
<div class="field"><label>Pesan *</label><textarea name="message" required maxlength="5000"></textarea></div>
<input type="text" name="website" style="display:none" tabindex="-1" autocomplete="off">
<button class="btn" type="submit">Kirim Pesan</button>
</form>
</div>
</div></div></section>"#,
        email = esc(setting(s, "owner_email", "")),
        phone = esc(setting(s, "owner_phone", "")),
        address = esc(setting(s, "owner_address", "")),
        wa_card = wa_card,
        flash = flash_html,
        subject = esc(subject),
        mail = icon("mail", 32),
        phone_ic = icon("phone", 32),
        pin = icon("map-pin", 32),
    );
    layout(s, "Kontak", "Hubungi saya", "contact", &body)
}

pub fn not_found(s: &Settings) -> String {
    let body = format!(
        r#"<section class="error-section"><div class="container">
<div class="error-code">404</div>
<h1>Halaman Tidak Ditemukan</h1>
<p>Halaman yang Anda cari tidak ada atau sudah dipindahkan.</p>
<a class="btn lg" href="/">Kembali ke Beranda</a>
</div></section>"#
    );
    layout(s, "404", "Halaman tidak ditemukan", "", &body)
}

pub fn maintenance(s: &Settings) -> String {
    let body = format!(
        r#"<section class="error-section"><div class="container">
<div style="color:var(--accent);margin-bottom:16px">{construction}</div>
<h1>Sedang Maintenance</h1>
<p>Website sedang dalam perawatan. Silakan kembali lagi nanti.</p>
</div></section>"#,
        construction = icon("construction", 72)
    );
    layout(s, "Maintenance", "Sedang maintenance", "", &body)
}

pub fn sitemap_xml(conn: &Connection, base: &str) -> String {
    let mut urls = vec![
        ("/".to_string(), "1.0"),
        ("/about".to_string(), "0.8"),
        ("/portfolio".to_string(), "0.9"),
        ("/blog".to_string(), "0.9"),
        ("/services".to_string(), "0.8"),
        ("/contact".to_string(), "0.7"),
    ];
    for r in query_rows(conn, "SELECT slug FROM projects WHERE is_active = 1", &[]) {
        urls.push((format!("/portfolio/{}", v_str(&r, "slug")), "0.7"));
    }
    for r in query_rows(conn, "SELECT slug FROM blogs WHERE status = 'published'", &[]) {
        urls.push((format!("/blog/{}", v_str(&r, "slug")), "0.7"));
    }
    let items = urls
        .iter()
        .map(|(u, p)| {
            format!(
                "<url><loc>{}{}</loc><priority>{}</priority></url>",
                esc(base),
                esc(u),
                p
            )
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{}</urlset>",
        items
    )
}

pub fn feed_xml(conn: &Connection, s: &Settings, base: &str) -> String {
    let posts = query_rows(
        conn,
        "SELECT * FROM blogs WHERE status = 'published' ORDER BY published_at DESC LIMIT 20",
        &[],
    );
    let items = posts
        .iter()
        .map(|r| {
            format!(
                "<item><title>{}</title><link>{}/blog/{}</link><guid>{}/blog/{}</guid><pubDate>{}</pubDate><description>{}</description></item>",
                esc(&v_str(r, "title")),
                esc(base),
                esc(&v_str(r, "slug")),
                esc(base),
                esc(&v_str(r, "slug")),
                esc(&v_str(r, "published_at")),
                esc(&excerpt(&v_str(r, "excerpt"), 200))
            )
        })
        .collect::<Vec<_>>()
        .join("");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\"><channel><title>{}</title><link>{}</link><description>{}</description>{}</channel></rss>",
        esc(setting(s, "site_name", "Blog")),
        esc(base),
        esc(setting(s, "site_description", "")),
        items
    )
}

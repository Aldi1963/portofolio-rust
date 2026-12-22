//! CSS website — mengikuti desain versi PHP aslinya:
//! tema biru-putih (aksen biru admin #0066ff), terang default, mode gelap biru-navy,
//! font Inter + JetBrains Mono. Mode terang tetap tersedia.

/// Versi CSS dari hash isi — URL stylesheet berubah tiap deploy agar
/// cache browser/CDN (max-age 86400) tidak menyajikan CSS lama.
pub fn css_version() -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in CSS.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:x}", h)
}

pub const CSS: &str = r#"
:root{
  --bg:#0b1220; --bg2:#101a2e; --bg3:#16233d;
  --card:rgba(255,255,255,.03); --text:#f1f5f9; --text2:#b8c6dd; --muted:#9db0cc;
  --accent:#5b9dff; --accent-light:#8dbcff; --accent-dark:#0066ff;
  --accent-btn:#0066ff; --accent-btn-hover:#0052cc;
  --accent-glow:rgba(0,102,255,.18);
  --border:rgba(255,255,255,.05); --border-soft:rgba(255,255,255,.035); --border-strong:rgba(255,255,255,.1); --glass:rgba(255,255,255,.05);
  --glass-border:rgba(255,255,255,.09);
  --shadow-card:0 1px 2px rgba(0,0,0,.25),0 10px 30px rgba(0,0,0,.16); --shadow-hover:0 14px 34px rgba(0,0,0,.3);
  --focus-ring:0 0 0 3px rgba(91,157,255,.25); --accent-line:rgba(91,157,255,.45);
  --success:#10b981; --warning:#eab308; --danger:#ef4444;
  --nav-bg:rgba(6,12,24,.65); --nav-bg-scrolled:rgba(6,12,24,.75); --nav-bright:.82; --nav-logo:#a8ccff;
  --nav-shadow:0 10px 34px rgba(2,6,16,.38),0 2px 8px rgba(2,6,16,.22);
  --adm-topbar-bg:rgba(8,15,30,.7);
  --footer-bg:#0d1626; --input-bg:#16233d;
  --font:'Inter',-apple-system,'Segoe UI',sans-serif;
  --mono:'JetBrains Mono',ui-monospace,monospace;
  --radius:12px; --transition:all .3s cubic-bezier(.4,0,.2,1);
  --adm-bg:#0b1220; --adm-surface:#101a2e; --adm-surface2:#16233d; --adm-surface3:#1e2e4f; --adm-menu:#131f38;
  --adm-text:#f1f5f9; --adm-text2:#b8c6dd; --adm-muted:#9db0cc;
  --adm-border:rgba(255,255,255,.05); --adm-border-soft:rgba(255,255,255,.035); --adm-border-strong:rgba(255,255,255,.1);
  --adm-hover:rgba(255,255,255,.04); --adm-accent:#0066ff; --adm-accent-hover:#0052cc; --adm-accent-text:#5b9dff;
  --adm-input:#16233d; --adm-sticky:#0b1220; --adm-sticky-hover:#101a2e;
  --adm-shadow:0 18px 44px rgba(0,0,0,.5); --adm-card-shadow:0 1px 2px rgba(0,0,0,.25),0 10px 30px rgba(0,0,0,.16);
  --adm-focus:0 0 0 3px rgba(0,102,255,.22);
  --globe-rgb:96,165,250; --globe-strong:147,197,253;
}
html[data-theme="light"]{
  --accent:#0052cc; --accent-light:#0047b3; --accent-dark:#0052cc;
  --accent-btn:#0066ff; --accent-btn-hover:#0052cc;
  --bg:#f8fafc; --bg2:#fff; --bg3:#eef4fc;
  --card:#ffffff; --text:#0f1f3d; --text2:#3d4c66; --muted:#55677f;
  --border:rgba(15,23,42,.07); --border-soft:rgba(15,23,42,.05); --border-strong:rgba(15,23,42,.12); --glass:rgba(255,255,255,.7);
  --glass-border:rgba(15,23,42,.09);
  --shadow-card:0 1px 2px rgba(15,23,42,.04),0 10px 30px rgba(15,23,42,.05); --shadow-hover:0 14px 34px rgba(15,23,42,.1);
  --focus-ring:0 0 0 3px rgba(0,102,255,.18); --accent-line:rgba(0,102,255,.4);
  --adm-bg:#f8fafc; --adm-surface:#fff; --adm-surface2:#fff; --adm-surface3:#f1f5f9; --adm-menu:#fff;
  --adm-text:#0f1f3d; --adm-text2:#3d4c66; --adm-muted:#55677f;
  --adm-border:rgba(15,23,42,.07); --adm-border-soft:rgba(15,23,42,.05); --adm-border-strong:rgba(15,23,42,.12);
  --adm-hover:rgba(15,23,42,.04); --adm-accent-text:#0052cc; --adm-input:#f1f5f9;
  --adm-sticky:#f8fafc; --adm-sticky-hover:#eef2f7;
  --adm-shadow:0 18px 44px rgba(15,23,42,.16); --adm-card-shadow:0 1px 2px rgba(15,23,42,.04),0 10px 30px rgba(15,23,42,.05);
  --nav-bg:rgba(255,255,255,.6); --nav-bg-scrolled:rgba(255,255,255,.7); --nav-bright:1.05; --nav-logo:#002b6b;
  --nav-shadow:0 10px 34px rgba(15,23,42,.1),0 2px 8px rgba(15,23,42,.06);
  --adm-topbar-bg:rgba(255,255,255,.62);
  --footer-bg:#fff; --input-bg:#f1f5f9;
  --globe-rgb:37,99,235; --globe-strong:29,78,216;
}
*{margin:0;padding:0;box-sizing:border-box}
html{scroll-behavior:smooth;scroll-padding-top:104px}
body{font-family:var(--font);background:var(--bg);color:var(--text);line-height:1.7;overflow-x:hidden;-webkit-font-smoothing:antialiased}
a{text-decoration:none;color:var(--accent);transition:var(--transition)}
a:hover{color:var(--accent-light)}
img{max-width:100%;height:auto;display:block}
ul{list-style:none}
.container{max-width:1200px;margin:0 auto;padding:0 20px}
.ic{display:inline-block;vertical-align:-3px;flex:none}
.center{text-align:center}
.unread-dot{display:inline-block;width:9px;height:9px;border-radius:50%;background:#2563eb;margin-right:6px;vertical-align:1px}
a:focus-visible,button:focus-visible,input:focus-visible,select:focus-visible,textarea:focus-visible,summary:focus-visible{outline:2px solid var(--accent);outline-offset:2px}

/* ===== Buttons ===== */
.btn{display:inline-flex;align-items:center;gap:8px;padding:11px 24px;border-radius:6px;font-weight:600;font-size:.9rem;cursor:pointer;border:none;transition:var(--transition);background:var(--accent-btn);color:#fff;white-space:nowrap;font-family:var(--font)}
.btn:hover{background:var(--accent-btn-hover);color:#fff;transform:translateY(-2px);box-shadow:0 6px 16px rgba(0,102,255,.25)}
.btn.ghost{background:transparent;border:1px solid var(--accent-line);color:var(--accent)}
.btn.ghost:hover{background:var(--accent-btn);color:#fff}
.btn.lg{padding:13px 28px;font-size:1rem}
.btn.small{padding:8px 16px;font-size:.85rem}
.btn.block{display:flex;justify-content:center;width:100%}

/* ===== Navbar: pill melengkung mengambang, transparan blur ===== */
.nav{position:fixed;top:14px;left:0;right:0;z-index:9999;padding:0 16px;background:transparent;pointer-events:none}
.nav-inner{display:flex;align-items:center;justify-content:space-between;gap:16px;max-width:1200px;margin:0 auto;padding:10px 12px 10px 24px;background:var(--nav-bg);backdrop-filter:blur(26px) saturate(1.7) brightness(var(--nav-bright));-webkit-backdrop-filter:blur(26px) saturate(1.7) brightness(var(--nav-bright));border:1px solid var(--glass-border);border-radius:999px;box-shadow:var(--nav-shadow);pointer-events:auto;transition:background .3s cubic-bezier(.4,0,.2,1),box-shadow .3s cubic-bezier(.4,0,.2,1),max-width .45s cubic-bezier(.4,0,.2,1),padding .3s cubic-bezier(.4,0,.2,1);animation:nav-mengembang .55s cubic-bezier(.34,1.3,.5,1) both}
@keyframes nav-mengembang{from{opacity:0;transform:translateY(-12px) scale(.97)}to{opacity:1;transform:none}}
.nav.scrolled .nav-inner{max-width:1120px;padding-top:7px;padding-bottom:7px;background:var(--nav-bg-scrolled);backdrop-filter:blur(30px) saturate(1.75) brightness(var(--nav-bright));-webkit-backdrop-filter:blur(30px) saturate(1.75) brightness(var(--nav-bright))}
.logo{font-family:var(--mono);font-size:1.4rem;font-weight:700;color:var(--nav-logo)}
.logo span{color:var(--nav-logo)}
.menu{display:flex;align-items:center;gap:5px}
.menu a{padding:8px 18px;color:var(--text);font-weight:500;font-size:.9rem;border-radius:999px;transition:var(--transition)}
.menu a:hover{color:var(--text);background:var(--glass)}
.menu a.active{color:#fff;background:var(--accent-btn)}
.burger{display:none;background:none;border:none;color:var(--text);cursor:pointer;padding:6px;z-index:10001}

/* ===== Hero ===== */
.hero{position:relative;overflow:hidden;padding:118px 0 56px}
.globe-canvas{position:absolute;inset:0;width:100%;height:100%;z-index:0;pointer-events:none}
.page-head{position:relative;overflow:hidden}
.page-head .container{position:relative;z-index:2}
.hero .container{position:relative;z-index:2}
.hero-grid{display:grid;grid-template-columns:minmax(0,780px);grid-template-areas:"text" "cta";gap:26px;align-items:start}
.hero-text{grid-area:text}
.hero-cta{grid-area:cta}
.hero-greet{color:var(--accent);font-weight:700;font-size:1.06rem;margin-bottom:10px}
.hero h1{font-size:clamp(2.7rem,7vw,4.6rem);font-weight:800;letter-spacing:-.02em;line-height:1.05;margin-bottom:14px;color:var(--text)}
.hero-role{font-size:1.14rem;color:var(--text2);margin-bottom:14px;line-height:1.55}
.hero-role a{color:var(--text);font-weight:600;text-decoration:underline;text-underline-offset:4px;text-decoration-color:var(--accent-line)}
.hero-role a:hover{color:var(--accent)}
.hero .desc{font-size:1rem;color:var(--text2);max-width:620px;line-height:1.65}
.hero-buttons{display:flex;gap:12px;flex-wrap:wrap;margin-bottom:24px}
.hero-social{display:flex;gap:10px}
.social-link{width:40px;height:40px;display:flex;align-items:center;justify-content:center;border-radius:50%;background:var(--glass);border:1px solid var(--glass-border);color:var(--text2);transition:var(--transition)}
.social-link:hover{background:var(--accent-btn);color:#fff;transform:translateY(-3px);border-color:var(--accent-btn)}

/* ===== Animasi hero & reveal (mati saat prefers-reduced-motion) ===== */
.hero h1 .ltr{display:inline-block}
.js-anim .hero h1 .ltr{opacity:0;animation:ltr-naik .65s cubic-bezier(.22,1,.36,1) forwards;animation-delay:calc(120ms + var(--i)*55ms)}
@keyframes ltr-naik{from{opacity:0;transform:translateY(.45em) rotate(4deg);filter:blur(6px)}to{opacity:1;transform:none;filter:blur(0)}}
.js-anim .hero-greet,.js-anim .hero-role,.js-anim .hero .desc,.js-anim .hero-cta{opacity:0;animation:naik-halus .7s cubic-bezier(.22,1,.36,1) forwards}
.js-anim .hero-greet{animation-delay:.05s}
.js-anim .hero-role{animation-delay:.85s}
.js-anim .hero .desc{animation-delay:1s}
.js-anim .hero-cta{animation-delay:1.15s}
@keyframes naik-halus{from{opacity:0;transform:translateY(16px)}to{opacity:1;transform:none}}
.wave{display:inline-block;transform-origin:70% 70%}
.js-anim .wave{animation:lambai 1.6s ease-in-out .4s 3}
@keyframes lambai{0%,100%{transform:rotate(0)}20%{transform:rotate(16deg)}40%{transform:rotate(-8deg)}60%{transform:rotate(14deg)}80%{transform:rotate(-4deg)}}
.role-rot{font-weight:600;color:var(--text)}
.hero-role{min-height:1.55em}
@media (max-width:640px){.hero-role{min-height:3.1em}}
.caret{display:inline-block;width:2px;height:1em;margin-left:2px;vertical-align:-2px;background:var(--accent);opacity:0}
.js-anim .caret{animation:kedip 1s steps(1) infinite}
@keyframes kedip{0%,55%{opacity:1}56%,100%{opacity:0}}
.js-anim .card,.js-anim .stat,.js-anim .section-head,.js-anim .skills-card,.js-anim .cta-card,.js-anim .service,.js-anim .skill,.js-anim .info-card{opacity:0;transform:translateY(20px);transition:opacity .65s cubic-bezier(.22,1,.36,1),transform .65s cubic-bezier(.22,1,.36,1),border-color .3s,box-shadow .3s}
.js-anim .card.in,.js-anim .stat.in,.js-anim .section-head.in,.js-anim .skills-card.in,.js-anim .cta-card.in,.js-anim .service.in,.js-anim .skill.in,.js-anim .info-card.in{opacity:1;transform:none}
.js-anim .card.in:hover{transform:translateY(-6px)}
.js-anim .skill-row .bar i{transform:scaleX(0);transform-origin:left;transition:transform 1.1s cubic-bezier(.22,1,.36,1)}
.js-anim .skills-card.in .skill-row .bar i,.js-anim .skill-row.in .bar i{transform:scaleX(1)}
@media (prefers-reduced-motion: reduce){
  .hero h1 .ltr,.hero-greet,.hero-role,.hero .desc,.hero-cta,.wave,.caret{animation:none!important;opacity:1!important}
  .card,.stat,.section-head,.skills-card,.cta-card,.service,.skill,.info-card{opacity:1!important;transform:none!important}
  .skill-row .bar i{transform:none!important}
  html{scroll-behavior:auto}
}

/* ===== Lapisan animasi penuh (hidup tapi ringan) ===== */
@view-transition{navigation:auto}
::view-transition-old(root){animation:vt-keluar .18s ease both}
::view-transition-new(root){animation:vt-masuk .32s cubic-bezier(.22,1,.36,1) both}
@keyframes vt-keluar{to{opacity:0}}
@keyframes vt-masuk{from{opacity:0;transform:translateY(10px)}to{opacity:1;transform:none}}
main,footer.site{position:relative;z-index:1}
.js-anim main{animation:halaman-masuk .45s cubic-bezier(.22,1,.36,1) both}
@keyframes halaman-masuk{from{opacity:0}to{opacity:1}}
body.page-leaving main,body.page-leaving footer.site{opacity:0;transform:translateY(8px);transition:opacity .17s ease,transform .17s ease}
.scroll-progress{position:fixed;top:0;left:0;right:0;height:3px;z-index:10002;background:transparent;pointer-events:none}
.scroll-progress i{display:block;height:100%;background:linear-gradient(90deg,var(--accent-btn),var(--accent-light));transform:scaleX(0);transform-origin:left}
/* Aurora latar: dua pendaran biru melayang sangat pelan (transform saja). */
body::before{content:'';position:fixed;inset:0;z-index:0;pointer-events:none;
  background:radial-gradient(38% 30% at 18% 12%,rgba(0,102,255,.10),transparent 70%),radial-gradient(34% 28% at 84% 78%,rgba(91,157,255,.09),transparent 70%)}
.particle-canvas{position:fixed;inset:0;z-index:0;pointer-events:none}
.hero-grid{transition:transform .35s cubic-bezier(.22,1,.36,1);will-change:transform}
.hero .container{will-change:transform,opacity}
/* Marquee teknologi */
.marquee{overflow:hidden;padding:6px 0 26px;-webkit-mask-image:linear-gradient(90deg,transparent,#000 8%,#000 92%,transparent);mask-image:linear-gradient(90deg,transparent,#000 8%,#000 92%,transparent)}
.marquee-track{display:flex;width:max-content;will-change:transform}
.js-anim .marquee-track{animation:marquee-jalan 30s linear infinite}
.marquee:hover .marquee-track{animation-play-state:paused}
@keyframes marquee-jalan{to{transform:translateX(-50%)}}
.marquee-item{display:inline-flex;align-items:center;gap:26px;padding-right:26px;font-family:var(--mono);font-size:.92rem;font-weight:600;color:var(--muted);white-space:nowrap}
.marquee-item i{width:6px;height:6px;border-radius:50%;background:var(--accent);opacity:.55;flex:none}
/* Shine kartu mengikuti kursor */
.card{--mx:50%;--my:50%}
.card::after{content:'';position:absolute;inset:0;border-radius:inherit;pointer-events:none;opacity:0;transition:opacity .3s;
  background:radial-gradient(420px circle at var(--mx) var(--my),rgba(91,157,255,.16),transparent 65%)}
.card:hover::after{opacity:1}
.card .thumb img{will-change:transform}
/* Kursor cincin desktop (kursor asli tetap tampil) */
.cursor-ring{position:fixed;top:0;left:0;width:34px;height:34px;border-radius:50%;border:1.5px solid var(--accent);opacity:0;pointer-events:none;z-index:10003;transition:width .22s,height .22s,border-color .22s,background .22s,opacity .3s}
.cursor-ring.hot{width:52px;height:52px;background:rgba(0,102,255,.07)}
.cursor-dot{position:fixed;top:0;left:0;width:5px;height:5px;border-radius:50%;background:var(--accent);opacity:0;pointer-events:none;z-index:10003;transition:opacity .3s}
@media (pointer:coarse){.cursor-ring,.cursor-dot{display:none}}
@media (prefers-reduced-motion: reduce){
  .marquee-track{animation:none!important;flex-wrap:wrap;width:auto}
  body::before{animation:none!important}
  main{animation:none!important}
  .cursor-ring,.cursor-dot,.particle-canvas{display:none!important}
  ::view-transition-old(root),::view-transition-new(root){animation:none!important}
}

/* ===== Stats ===== */
.stats-section{padding:40px 0}
.stats{display:grid;grid-template-columns:repeat(4,1fr);gap:16px}
.stat{text-align:center;padding:24px 16px;background:var(--card);border:1px solid var(--border);border-radius:var(--radius);box-shadow:var(--shadow-card);transition:var(--transition)}
.stat:hover{transform:translateY(-4px);border-color:var(--accent-line)}
.stat .ic{color:var(--accent);margin-bottom:8px}
.stat b{display:block;font-size:2.2rem;font-weight:800;line-height:1.2}
.stat span{font-size:.75rem;color:var(--muted);text-transform:uppercase;letter-spacing:1px}

/* ===== Sections ===== */
.block{padding:60px 0}
.block.alt{background:var(--bg2)}
.section-head{text-align:center;margin-bottom:36px}
.kicker{display:inline-flex;align-items:center;gap:12px;font-size:.8rem;color:var(--accent);font-weight:600;text-transform:uppercase;letter-spacing:2px;margin-bottom:8px}
.kicker::before,.kicker::after{content:'';width:24px;height:1px;background:var(--accent)}
.section-head h2{font-size:clamp(1.6rem,3.5vw,2.2rem);font-weight:800;margin-bottom:8px}
.section-head p{font-size:.92rem;color:var(--text2);max-width:600px;margin:0 auto}
.section-foot{text-align:center;margin-top:40px}

/* ===== Page header ===== */
.page-header{padding:130px 0 40px;background:var(--bg2);text-align:center}
.page-header h1{font-size:clamp(1.7rem,5vw,2.6rem);font-weight:800;line-height:1.2;margin-bottom:12px}
.page-header p{color:var(--text2);font-size:1.05rem;max-width:600px;margin:0 auto 16px}
.breadcrumb{display:flex;align-items:center;justify-content:center;gap:10px;font-size:.85rem;color:var(--muted)}
.breadcrumb a{color:var(--text2)}
.breadcrumb a:hover{color:var(--accent)}
.breadcrumb .current{color:var(--accent)}

/* ===== Cards ===== */
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(330px,1fr));gap:20px}
.card{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);box-shadow:var(--shadow-card);overflow:hidden;transition:var(--transition);display:flex;flex-direction:column;position:relative}
.card:hover{transform:translateY(-6px);border-color:var(--accent-line);box-shadow:var(--shadow-hover)}
.card .thumb{height:190px;background:var(--bg3);display:flex;align-items:center;justify-content:center;color:var(--accent);position:relative;overflow:hidden}
.card .thumb img{width:100%;height:100%;object-fit:cover;transition:all .5s cubic-bezier(.4,0,.2,1)}
.card:hover .thumb img{transform:scale(1.05)}
.thumb-badge{position:absolute;top:12px;right:12px;padding:4px 12px;background:var(--accent-btn);color:#fff;font-size:.72rem;font-weight:600;border-radius:20px;z-index:2;box-shadow:0 4px 12px rgba(0,0,0,.25)}
.card .body{padding:18px;display:flex;flex-direction:column;gap:8px;flex:1}
.card .cat{font-size:.72rem;color:var(--accent);font-weight:600;text-transform:uppercase;letter-spacing:1px}
.card h3{font-size:1.05rem;font-weight:700;line-height:1.4}
.card h3 a{color:var(--text)}
.card h3 a:hover{color:var(--accent)}
.card p{font-size:.82rem;color:var(--text2)}
.card .meta{margin-top:auto;padding-top:10px;display:flex;justify-content:space-between;align-items:center;gap:10px;font-size:.8rem;color:var(--muted)}
.card .meta a{font-weight:600;font-size:.85rem}
.chip{display:inline-block;align-self:flex-start;padding:4px 12px;background:rgba(0,102,255,.1);color:var(--accent);border-radius:20px;font-size:.72rem;font-weight:600}
html[data-theme="light"] .chip{color:#0052cc}
.tags{display:flex;flex-wrap:wrap;gap:6px}
.tag{padding:3px 8px;background:var(--bg3);border:1px solid var(--border-soft);border-radius:4px;font-size:.7rem;color:var(--text2);font-weight:500;white-space:nowrap}
.tech-tag{display:inline-flex;align-items:center;gap:5px;border:1px solid var(--border)}
.tech-ic{flex:none;display:block}
.skill-name{display:inline-flex;align-items:center;gap:7px}
.skill-name .tech-ic{flex:none}

/* Filter */
.filter{display:flex;justify-content:center;flex-wrap:wrap;gap:10px;margin-bottom:36px}
.filter a{padding:10px 22px;background:var(--glass);border:1px solid var(--glass-border);border-radius:50px;color:var(--text2);font-size:.85rem;font-weight:500;transition:var(--transition)}
.filter a:hover,.filter a.active{background:var(--accent-btn);color:#fff;border-color:var(--accent)}

/* Search */
.searchbar{display:flex;gap:10px;max-width:560px;margin:0 auto 30px}
.searchbar input{flex:1;padding:12px 20px;background:var(--glass);border:1px solid var(--glass-border);border-radius:50px;color:var(--text);font-size:.9rem;font-family:var(--font)}
.searchbar input:focus{border-color:var(--accent-line);outline:none;box-shadow:var(--focus-ring)}

/* Testimonials */
.testi{padding:24px}
.testi::before{content:'\201C';position:absolute;top:8px;right:20px;font-size:3rem;color:rgba(0,102,255,.12);font-family:Georgia,serif;line-height:1}
.testi .stars{color:#fbbf24;display:flex;gap:2px;margin-bottom:14px}
.testi .stars .empty{color:var(--muted)}
.testi p{font-size:.88rem;color:var(--text2);line-height:1.8;font-style:italic;margin-bottom:16px}
.testi .who{display:flex;align-items:center;gap:12px;margin-top:auto}
.avatar{width:48px;height:48px;border-radius:50%;background:var(--accent-btn);color:#fff;font-weight:700;font-size:1.2rem;display:flex;align-items:center;justify-content:center;flex:none;overflow:hidden}
.avatar img{width:100%;height:100%;object-fit:cover}
.testi .who b{display:block;font-size:.9rem}
.testi .who span{font-size:.8rem;color:var(--muted)}

/* Services / pricing */
.service{padding:36px 28px;text-align:center;align-items:center;overflow:visible}
.service:hover{transform:translateY(-8px)}
.service .icon{color:var(--accent);margin-bottom:16px;line-height:1}
.service h3{font-size:1.3rem;margin-bottom:8px}
.service p{font-size:.9rem;color:var(--text2);margin-bottom:20px}
.service .price{font-size:1.8rem;font-weight:800;color:var(--accent);line-height:1.2}
.service .per{font-size:.85rem;color:var(--muted);margin-bottom:24px}
.service ul{text-align:left;margin-bottom:28px;width:100%}
.service ul li{padding:8px 0 8px 30px;position:relative;font-size:.9rem;color:var(--text2)}
.service ul li::before{content:"";position:absolute;left:0;top:10px;width:18px;height:18px;background:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%2310b981' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'%3E%3Ccircle cx='12' cy='12' r='10'/%3E%3Cpath d='m9 12 2 2 4-4'/%3E%3C/svg%3E") center/contain no-repeat}
.service .btn{margin-top:auto}

/* FAQ */
.faq{max-width:700px;margin:0 auto}
.faq details{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);box-shadow:var(--shadow-card);margin-bottom:12px;overflow:hidden}
.faq summary{padding:20px 24px;cursor:pointer;font-size:1rem;font-weight:600;list-style:none;display:flex;justify-content:space-between;align-items:center;gap:12px}
.faq summary::-webkit-details-marker{display:none}
.faq summary .ic{color:var(--accent);transition:var(--transition)}
.faq details[open] summary .ic{transform:rotate(180deg)}
.faq details p{padding:0 24px 20px;color:var(--text2);font-size:.9rem;line-height:1.8}

/* CTA */
.cta-card{padding:40px 30px;text-align:center;background:var(--card);border:1px solid var(--accent-line);border-radius:var(--radius);box-shadow:var(--shadow-card)}
.cta-card h2{font-size:1.6rem;font-weight:800;margin-bottom:8px}
.cta-card p{color:var(--text2);font-size:.92rem;max-width:500px;margin:0 auto 20px}
.cta-buttons{display:flex;gap:12px;justify-content:center;flex-wrap:wrap}

/* About / skills / timeline */
.info-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:20px;margin-bottom:40px}
.info-card{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);box-shadow:var(--shadow-card);padding:28px;text-align:center;transition:var(--transition)}
.info-card:hover{transform:translateY(-5px);border-color:var(--accent-line)}
.info-card .ic{color:var(--accent)}
.info-card h3{font-weight:700;margin:10px 0 6px;font-size:1rem}
.info-card p{font-size:.9rem;color:var(--text2);word-break:break-word}
.skills{display:grid;grid-template-columns:repeat(auto-fill,minmax(280px,1fr));gap:20px}
.skill{padding:20px;background:var(--glass);border:1px solid var(--glass-border);border-radius:var(--radius);box-shadow:var(--shadow-card);transition:var(--transition)}
.skill:hover{transform:translateY(-3px);border-color:var(--accent-line)}
.skill .head{display:flex;justify-content:space-between;align-items:center;margin-bottom:12px}
.skill .head b{font-weight:600;font-size:.9rem}
.skill .head span{font-size:.85rem;color:var(--accent);font-weight:700}
.bar{height:6px;background:var(--bg3);border-radius:3px;overflow:hidden}
.bar i{display:block;height:100%;background:var(--accent);border-radius:3px}
.timeline{position:relative;max-width:800px;margin:0 auto;padding-left:40px}
.timeline::before{content:'';position:absolute;left:15px;top:0;bottom:0;width:1px;background:var(--border-strong)}
.t-item{position:relative;margin-bottom:30px;background:var(--card);border:1px solid var(--border);border-radius:var(--radius);box-shadow:var(--shadow-card);padding:24px;transition:var(--transition)}
.t-item:hover{transform:translateX(5px)}
.t-item::before{content:'';position:absolute;left:-33px;top:24px;width:16px;height:16px;border-radius:50%;background:var(--accent);border:2px solid var(--bg)}
.t-item .when{font-size:.8rem;color:var(--muted)}
.t-item h3{font-size:1.1rem;font-weight:700;margin:4px 0}
.t-item .org{font-size:.85rem;color:var(--text2);margin-bottom:8px}
.t-item p{font-size:.9rem;color:var(--muted)}

/* Detail / prose / comments */
.detail{max-width:820px;margin:0 auto}
.detail .meta{display:flex;flex-wrap:wrap;gap:16px;color:var(--muted);font-size:.85rem;margin:14px 0 26px}
.detail h1{font-size:clamp(1.55rem,5.8vw,2.2rem);font-weight:800;line-height:1.22;letter-spacing:-.01em}
.prose{line-height:1.9;color:var(--text2)}
.prose h2,.prose h3{color:var(--text);margin:28px 0 14px;font-weight:700}
.prose p{margin-bottom:16px}
.prose ul,.prose ol{margin:16px 0;padding-left:24px;list-style:disc}
.prose ol{list-style:decimal}
.prose li{margin-bottom:8px}
.prose code{background:var(--bg3);padding:2px 8px;border-radius:4px;font-family:var(--mono);font-size:.9rem}
.prose pre{background:var(--bg3);padding:20px;border-radius:var(--radius);overflow-x:auto;margin:20px 0}
.prose blockquote{border-left:2px solid var(--accent-line);padding:16px 20px;background:var(--glass);border-radius:0 8px 8px 0;margin:20px 0}
.prose img{border-radius:var(--radius);border:1px solid var(--border-soft)}
.comments{margin-top:40px;padding-top:30px;border-top:1px solid var(--border)}
.comment{display:flex;gap:16px;padding:20px 0;border-bottom:1px solid var(--border)}
.comment .avatar{width:40px;height:40px;font-size:1rem}
.comment b{font-size:.9rem}
.comment .when{font-size:.8rem;color:var(--muted);margin-left:8px}
.comment p{font-size:.9rem;color:var(--text2)}

/* Forms */
.form-card{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);box-shadow:var(--shadow-card);padding:36px;max-width:680px;margin:0 auto}
.field{margin-bottom:20px}
.field label{display:block;font-weight:600;font-size:.85rem;margin-bottom:6px;color:var(--text2)}
.field input,.field select,.field textarea{width:100%;padding:12px 16px;background:var(--input-bg);border:1px solid var(--border);border-radius:8px;color:var(--text);font-family:var(--font);font-size:.9rem;transition:var(--transition)}
.field input:focus,.field select:focus,.field textarea:focus{outline:none;border-color:var(--accent-line);box-shadow:var(--focus-ring)}
.field textarea{resize:vertical;min-height:120px}
.form-row{display:grid;grid-template-columns:1fr 1fr;gap:16px}
.flash{padding:14px 20px;border-radius:8px;margin-bottom:24px;font-size:.9rem;font-weight:500;background:rgba(16,185,129,.12);border:1px solid rgba(16,185,129,.28);color:#34d399}
.flash.err{background:rgba(239,68,68,.1);border-color:rgba(239,68,68,.28);color:#f87171}
.hp{position:absolute;left:-9999px;opacity:0;height:0;overflow:hidden}

/* Error page */
.error-section{min-height:80vh;display:flex;align-items:center;justify-content:center;text-align:center;padding:130px 0 60px}
.error-code{font-size:8rem;font-weight:900;color:var(--accent);opacity:.3;line-height:1}
.error-section h1{font-size:2rem;font-weight:700;margin:10px 0}
.error-section p{color:var(--text2);margin-bottom:24px}

/* Footer */
footer.site{padding:40px 0 0;background:var(--footer-bg);border-top:1px solid var(--border)}
.foot-grid{display:grid;grid-template-columns:1.5fr 1fr 1fr 1.5fr;gap:24px;padding-bottom:40px}
.footer-brand{font-family:var(--mono);font-size:1.3rem;font-weight:700;color:var(--accent);display:inline-block;margin-bottom:12px}
.footer-brand span{color:var(--accent)}
.foot-grid p{font-size:.85rem;color:var(--text2);margin-bottom:16px;line-height:1.7}
.foot-grid h4{font-size:1rem;font-weight:700;margin-bottom:16px}
.foot-grid ul li{margin-bottom:10px}
.foot-grid ul a{color:var(--text2);font-size:.9rem}
.foot-grid ul a:hover{color:var(--accent);padding-left:5px}
.footer-social{display:flex;gap:10px}
.footer-social a{width:36px;height:36px;border-radius:50%;background:var(--glass);border:1px solid var(--glass-border);display:flex;align-items:center;justify-content:center;color:var(--text2);transition:var(--transition)}
.footer-social a:hover{background:var(--accent-btn);color:#fff;border-color:var(--accent)}
.newsletter{display:flex}
.newsletter input{flex:1;padding:12px 16px;background:var(--input-bg);border:1px solid var(--border);border-right:none;border-radius:8px 0 0 8px;color:var(--text);font-family:var(--font);font-size:.9rem;min-width:0}
.newsletter input:focus{outline:none;border-color:var(--accent-line);box-shadow:var(--focus-ring)}
.newsletter button{padding:12px 18px;background:var(--accent-btn);color:#fff;border:none;border-radius:0 8px 8px 0;cursor:pointer;transition:var(--transition);display:flex;align-items:center}
.newsletter button:hover{background:var(--accent-btn-hover)}
.foot-bottom{display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap;padding:20px 0;border-top:1px solid var(--border);font-size:.85rem;color:var(--muted)}

/* Floating buttons */
.wa-float{position:fixed;bottom:30px;right:30px;width:56px;height:56px;border-radius:50%;background:#25d366;color:#fff;display:flex;align-items:center;justify-content:center;z-index:999;box-shadow:0 4px 20px rgba(37,211,102,.4);transition:var(--transition)}
.wa-float:hover{transform:scale(1.1);color:#fff}
.theme-toggle{position:fixed;bottom:100px;right:34px;width:48px;height:48px;border-radius:50%;background:var(--glass);backdrop-filter:blur(10px);border:1px solid var(--glass-border);color:var(--text);cursor:pointer;z-index:1000;display:flex;align-items:center;justify-content:center;transition:var(--transition)}
.theme-toggle:hover{background:var(--accent-btn);color:#fff;transform:scale(1.1)}
.ic-sun{display:none}
html[data-theme="dark"] .ic-sun{display:inline-flex}
html[data-theme="dark"] .ic-moon{display:none}
.back-top{position:fixed;bottom:30px;left:30px;width:44px;height:44px;border-radius:50%;background:var(--glass);border:1px solid var(--glass-border);color:var(--text);cursor:pointer;z-index:999;display:flex;align-items:center;justify-content:center;opacity:0;visibility:hidden;transition:var(--transition)}
.back-top.visible{opacity:1;visibility:visible}
.back-top:hover{background:var(--accent-btn);color:#fff}

/* ===== Admin (token --adm-*; terang/gelap satu kunci theme) ===== */
.admin-body{background:var(--adm-bg);color:var(--adm-text);font-family:var(--font)}
.admin-side{position:fixed;left:0;top:0;width:260px;height:100vh;background:var(--adm-surface);border-right:1px solid var(--adm-border);z-index:1000;overflow-y:auto;transition:var(--transition);display:flex;flex-direction:column}
.admin-side .brand{padding:20px 24px;border-bottom:1px solid var(--adm-border);font-family:var(--mono);font-size:1.2rem;font-weight:700;color:var(--adm-text)}
.admin-side .brand span{color:var(--adm-accent)}
.admin-side nav{padding:16px 12px;flex:1}
.admin-side nav a{display:flex;align-items:center;gap:10px;padding:10px 14px;color:var(--adm-text2);font-size:.9rem;font-weight:500;border-radius:8px;margin-bottom:2px;transition:var(--transition)}
.admin-side nav a:hover{color:var(--adm-text);background:var(--adm-hover)}
.admin-side nav a.active{color:#fff;background:var(--adm-accent)}
.admin-side .side-foot{padding:16px 12px;border-top:1px solid var(--adm-border)}
.admin-side .side-foot a{display:flex;align-items:center;gap:10px;padding:10px 14px;color:var(--adm-text2);font-size:.9rem;border-radius:8px}
.admin-side .side-foot a:hover{color:var(--adm-text);background:var(--adm-hover)}
.link-btn{background:none;border:none;cursor:pointer;font-family:var(--font);display:flex;align-items:center;gap:10px;padding:10px 14px;font-size:.9rem;width:100%;text-align:left;border-radius:8px;color:var(--adm-text)}
.link-btn:hover{background:var(--adm-hover)}
.admin-main{margin-left:260px;padding:32px;min-height:100vh;background:var(--adm-bg);color:var(--adm-text)}
.admin-topbar{display:none}
.admin-main h1{font-size:1.6rem;font-weight:800;margin-bottom:8px;color:var(--adm-text)}
.admin-main .sub{color:var(--adm-text2);font-size:.9rem;margin-bottom:24px}
.admin-stats{display:grid;grid-template-columns:repeat(auto-fill,minmax(210px,1fr));gap:16px;margin-bottom:28px}
.admin-stats .stat{background:var(--adm-surface);border:1px solid var(--adm-border);box-shadow:var(--adm-card-shadow);text-align:left;padding:20px}
.admin-stats .stat:hover{border-color:rgba(0,102,255,.5)}
.admin-stats .stat .ic{color:var(--adm-accent)}
.admin-stats .stat b{font-size:1.7rem;color:var(--adm-text)}
.admin-stats .stat span{color:var(--adm-muted)}
.panel{background:var(--adm-surface);border:1px solid var(--adm-border);border-radius:var(--radius);box-shadow:var(--adm-card-shadow);padding:24px;margin-bottom:24px}
.panel h2{font-size:1.05rem;font-weight:700;margin-bottom:16px;color:var(--adm-text)}
.table-wrap{overflow-x:auto}
table{width:100%;border-collapse:collapse;font-size:.9rem}
th{text-align:left;padding:12px 14px;color:var(--adm-muted);font-size:.75rem;text-transform:uppercase;letter-spacing:1px;border-bottom:1px solid var(--adm-border-strong);white-space:nowrap}
td{padding:12px 14px;border-bottom:1px solid var(--adm-border-soft);color:var(--adm-text);vertical-align:top}
tr:hover td{background:var(--adm-hover)}
td a{color:var(--adm-accent-text)}
td .del{color:#f87171;background:none;border:none;cursor:pointer;font-family:var(--font);font-size:.9rem;padding:0}
.admin-main table th:last-child,.admin-main table td:last-child{position:sticky;right:0;background:var(--adm-sticky);z-index:2}
.admin-main table tr:hover td:last-child{background:var(--adm-sticky-hover)}
.row-actions{display:flex;align-items:center;justify-content:flex-end;gap:8px}
.row-actions .btn.small{min-height:44px;box-sizing:border-box}
.no-actions{color:var(--adm-muted)}
.kebab-btn{display:inline-flex;align-items:center;justify-content:center;width:44px;height:44px;border-radius:10px;border:1px solid var(--adm-border-strong);background:var(--adm-surface2);color:var(--adm-text);cursor:pointer}
.kebab-btn:hover{background:var(--adm-surface3)}
.kebab-btn[aria-expanded="true"]{background:var(--adm-surface3);border-color:rgba(0,102,255,.55)}
.row-menu-list{position:fixed;z-index:10050;min-width:190px;max-width:calc(100vw - 16px);background:var(--adm-menu);border:1px solid var(--adm-border-strong);border-radius:12px;box-shadow:var(--adm-shadow);padding:6px}
.row-menu-list form{margin:0}
.menu-item{display:flex;align-items:center;gap:10px;width:100%;min-height:44px;padding:10px 12px;border:none;border-radius:8px;background:none;color:var(--adm-text);font-family:var(--font);font-size:.9rem;text-align:left;text-decoration:none;cursor:pointer;box-sizing:border-box}
.menu-item:hover{background:var(--adm-hover)}
.menu-item.danger{color:#f87171}
.menu-item.danger:hover{background:rgba(239,68,68,.12)}
.admin-main .menu-item{color:var(--adm-text)}
.admin-main .menu-item.danger{color:#f87171}
.btn.small.danger-btn{background:rgba(239,68,68,.12);color:#f87171;border:1px solid rgba(239,68,68,.28)}
.btn.small.danger-btn:hover{background:rgba(239,68,68,.2);box-shadow:none}
.logout-btn{color:#fca5a5}
.login-back{color:var(--adm-accent-text)}
.theme-btn{display:inline-flex;align-items:center;gap:10px;min-width:44px;height:44px;padding:0 12px;border-radius:10px;border:1px solid var(--adm-border-strong);background:var(--adm-surface2);color:var(--adm-text);cursor:pointer;font-family:var(--font);font-size:.9rem}
.theme-btn:hover{background:var(--adm-surface3)}
.admin-topbar .theme-btn{margin-left:auto}
.side-foot .theme-btn{width:100%;justify-content:flex-start;border:none;background:none;padding:10px 14px}
.side-foot .theme-btn:hover{background:var(--adm-hover)}
.pill{display:inline-block;padding:2px 10px;border-radius:20px;font-size:.75rem;font-weight:600;background:rgba(16,185,129,.14);color:#34d399}
.pill.no{background:rgba(239,68,68,.12);color:#f87171}
.pill.wait{background:rgba(0,102,255,.12);color:#5b9dff}
html[data-theme="light"] .pill{color:#047857}
html[data-theme="light"] .pill.no{color:#dc2626}
html[data-theme="light"] .pill.wait{color:#0052cc}
html[data-theme="light"] .logout-btn{color:#dc2626}
html[data-theme="light"] .menu-item.danger,html[data-theme="light"] .admin-main .menu-item.danger{color:#dc2626}
html[data-theme="light"] .btn.small.danger-btn{background:rgba(220,38,38,.08);color:#dc2626;border-color:rgba(220,38,38,.28)}
html[data-theme="light"] .btn.small.danger-btn:hover{background:rgba(220,38,38,.15)}
.admin-main .field label{color:var(--adm-text2)}
.admin-main .field input,.admin-main .field select,.admin-main .field textarea{background:var(--adm-input);border-color:var(--adm-border-strong);color:var(--adm-text)}
.admin-main .field input:focus,.admin-main .field select:focus,.admin-main .field textarea:focus{border-color:rgba(0,102,255,.55);box-shadow:var(--adm-focus)}
.admin-main .btn{background:var(--adm-accent)}
.admin-main .btn:hover{background:var(--adm-accent-hover);box-shadow:0 6px 16px rgba(0,102,255,.22)}
.admin-main .btn.ghost{background:transparent;border-color:rgba(0,102,255,.55);color:var(--adm-accent-text)}
.admin-main .btn.ghost:hover{background:var(--adm-accent);color:#fff}
.login-wrap{min-height:100vh;display:flex;align-items:center;justify-content:center;padding:20px;background:var(--adm-bg)}
.login-card{width:100%;max-width:400px;background:var(--adm-surface);border:1px solid var(--adm-border);border-radius:var(--radius);box-shadow:var(--adm-card-shadow);padding:36px}
.login-card .brand{font-family:var(--mono);font-size:1.3rem;font-weight:700;text-align:center;margin-bottom:6px;color:var(--adm-text)}
.login-card .brand span{color:var(--adm-accent)}
.login-card p{text-align:center;color:var(--adm-text2);font-size:.9rem;margin-bottom:24px}
.login-card .field label{color:var(--adm-text2)}
.login-card .field input{background:var(--adm-input);border-color:var(--adm-border-strong);color:var(--adm-text)}
.login-card .btn{background:var(--adm-accent);width:100%;justify-content:center}
.login-card .btn:hover{background:var(--adm-accent-hover)}
.overlay{display:none}

/* ===== Responsive ===== */
@media(max-width:1024px){
  .stats{grid-template-columns:repeat(2,1fr)}
  .foot-grid{grid-template-columns:repeat(2,1fr)}
}
@media(max-width:860px){
  .admin-side{transform:translateX(-100%)}
  .admin-side.open{transform:none;box-shadow:0 0 60px rgba(0,0,0,.6)}
  .admin-main{margin-left:0;padding:88px 16px 24px}
  .admin-topbar{display:flex;position:fixed;top:10px;left:12px;right:12px;height:56px;background:var(--adm-topbar-bg);backdrop-filter:blur(26px) saturate(1.7) brightness(var(--nav-bright));-webkit-backdrop-filter:blur(26px) saturate(1.7) brightness(var(--nav-bright));border:1px solid var(--adm-border);border-radius:999px;box-shadow:var(--adm-card-shadow);z-index:999;align-items:center;gap:14px;padding:0 18px}
  .admin-topbar .brand{font-family:var(--mono);font-weight:700;color:var(--adm-text)}
  .admin-topbar .brand span{color:var(--adm-accent)}
  .admin-topbar button{background:none;border:none;color:var(--adm-text);cursor:pointer;padding:6px;display:flex}
  .overlay{display:block;position:fixed;inset:0;background:rgba(0,0,0,.6);z-index:998;opacity:0;visibility:hidden;transition:var(--transition)}
  .overlay.show{opacity:1;visibility:visible}
  .admin-main table{display:block;overflow-x:auto;-webkit-overflow-scrolling:touch}
  .admin-main th,.admin-main td{white-space:nowrap}
}
@media(max-width:768px){
  .burger{display:block}
  .nav{top:10px;padding:0 12px}
  .nav-inner{padding:8px 8px 8px 20px}
  .menu{position:fixed;top:70px;left:12px;right:12px;background:var(--nav-bg-scrolled);backdrop-filter:blur(30px) saturate(1.75) brightness(var(--nav-bright));-webkit-backdrop-filter:blur(30px) saturate(1.75) brightness(var(--nav-bright));flex-direction:column;align-items:stretch;padding:12px;border-radius:26px;border:1px solid var(--glass-border);box-shadow:var(--nav-shadow);gap:4px;opacity:0;visibility:hidden;transform:translateY(-10px) scale(.985);transform-origin:top center;transition:opacity .25s cubic-bezier(.4,0,.2,1),transform .25s cubic-bezier(.4,0,.2,1),visibility .25s}
  .menu.open{opacity:1;visibility:visible;transform:none}
  .menu a{padding:12px 16px;font-size:1rem;border-radius:16px}
  .block{padding:40px 0}
  .hero{padding:100px 0 44px}
  .hero-grid{grid-template-columns:1fr;grid-template-areas:"text" "cta";gap:22px}
  .hero h1{font-size:2.55rem}
  .hero-role{font-size:1.05rem}
  .stats{gap:12px}
  .stat{padding:18px 12px}
  .stat b{font-size:1.8rem}
  .grid{grid-template-columns:1fr}
  .card .thumb{height:160px}
  .foot-grid{grid-template-columns:1fr;gap:30px}
  .foot-bottom{flex-direction:column;text-align:center}
  .form-row{grid-template-columns:1fr}
  .form-card{padding:24px}
  .cta-card{padding:28px 20px}
  .page-header{padding:110px 0 32px}
  .error-code{font-size:5rem}
  .theme-toggle{right:16px;bottom:96px}
  .wa-float{right:14px;bottom:24px}
  .back-top{left:14px;bottom:24px}
}
@media(max-width:480px){
  .hero-buttons{flex-direction:row;flex-wrap:wrap}
  .hero-buttons .btn{flex:1 1 auto;justify-content:center}
  .info-grid{grid-template-columns:1fr}
}

/* Alias class lama */
.page-head{padding:130px 0 40px;background:var(--bg2);text-align:center}
.page-head h1{font-size:clamp(1.7rem,5vw,2.6rem);font-weight:800;line-height:1.2;margin-bottom:12px}
.page-head p{color:var(--text2);font-size:1.05rem;max-width:600px;margin:0 auto}
.filters{display:flex;justify-content:center;flex-wrap:wrap;gap:10px;margin-bottom:36px}
.filters a{padding:10px 22px;background:var(--glass);border:1px solid var(--glass-border);border-radius:50px;color:var(--text2);font-size:.85rem;font-weight:500;transition:var(--transition)}
.filters a:hover,.filters a.active{background:var(--accent-btn);color:#fff;border-color:var(--accent)}
.alert{padding:14px 20px;border-radius:8px;margin-bottom:24px;font-size:.9rem;font-weight:500;background:rgba(16,185,129,.12);border:1px solid rgba(16,185,129,.28);color:#34d399}
.alert.err{background:rgba(239,68,68,.1);border-color:rgba(239,68,68,.28);color:#f87171}
.contact-grid{display:grid;grid-template-columns:1fr 1.4fr;gap:24px;align-items:start}
.contact-grid .info-card{margin-bottom:16px}
.form-grid{display:grid;grid-template-columns:1fr 1fr;gap:0 16px}
.grid.two{grid-template-columns:repeat(auto-fit,minmax(240px,1fr))}
.mt{margin-top:28px}
.article{max-width:820px;margin:0 auto}
.article h1{font-size:clamp(1.6rem,6.4vw,2.3rem);font-weight:800;line-height:1.22;letter-spacing:-.01em;margin:14px 0 12px}
.article .meta{display:flex;flex-wrap:wrap;gap:8px 18px;align-items:center;margin:4px 0 22px;color:var(--muted);font-size:.88rem}
.article .meta span{display:inline-flex;align-items:center;gap:6px}
.panel{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);box-shadow:var(--shadow-card);padding:32px}
.admin-main .panel{background:var(--adm-surface);border-color:var(--adm-border);box-shadow:var(--adm-card-shadow);padding:24px}
@media(max-width:768px){.contact-grid{grid-template-columns:1fr}.form-grid{grid-template-columns:1fr}.page-head{padding:110px 0 32px}}

/* ===== Detail proyek: studi kasus ===== */
.case-top{padding-top:110px}
.back-link{display:inline-flex;align-items:center;gap:6px;font-size:.9rem;font-weight:600;margin-bottom:18px}
.case-head{position:relative;border-radius:var(--radius);overflow:hidden;border:1px solid var(--glass-border);box-shadow:var(--shadow-card);background:var(--bg3)}
.case-banner{width:100%;aspect-ratio:16/9;object-fit:cover}
.case-shade{position:absolute;inset:0;background:linear-gradient(180deg,rgba(5,5,12,.18) 0%,rgba(5,5,12,.55) 55%,rgba(5,5,12,.88) 100%)}
.case-head-inner{position:absolute;left:0;right:0;bottom:0;padding:26px 28px;color:#fff}
.case-head.no-img .case-head-inner{position:static;color:var(--text)}
.case-head-inner h1{font-size:clamp(1.5rem,6vw,2.4rem);line-height:1.18;margin:10px 0 8px;color:#fff;letter-spacing:-.01em}
.case-head.no-img h1{color:var(--text)}
.case-short{color:rgba(255,255,255,.85);max-width:640px;margin-bottom:16px}
.case-head.no-img .case-short{color:var(--text2)}
.chip.on-img{background:rgba(0,82,204,.92);color:#fff}
.btn.ghost.on-img{border-color:rgba(255,255,255,.75);color:#fff}
.btn.ghost.on-img:hover{background:#fff;color:#0f1f3d}
.case-head-btns{display:flex;flex-wrap:wrap;gap:10px}
.info-bar{display:grid;grid-template-columns:repeat(3,1fr);gap:1px;background:var(--glass-border);border:1px solid var(--glass-border);border-radius:var(--radius);overflow:hidden;margin:22px 0 8px}
.info-item{background:var(--glass);padding:14px 16px;display:flex;flex-direction:column;gap:2px;min-width:0}
.info-item span{font-size:.72rem;text-transform:uppercase;letter-spacing:1.2px;color:var(--muted);font-weight:600}
.info-item b{font-size:.92rem;color:var(--text);line-height:1.4}
.views-b{display:inline-flex;align-items:center;gap:6px}
.case-body{max-width:680px;margin:0 auto}
.case-sec{margin-top:44px}
.case-sec.wide{max-width:none}
.case-sec h2{font-size:1.45rem;margin-bottom:14px;color:var(--text)}
.case-sec .kicker{margin-bottom:4px}
.feat-list{display:flex;flex-direction:column;gap:10px}
.feat-list li{display:flex;gap:10px;align-items:flex-start;color:var(--text2)}
.feat-list li .ic{color:var(--accent);margin-top:3px}
.gal-strip{display:flex;gap:14px;overflow-x:auto;scroll-snap-type:x mandatory;padding-bottom:10px;-webkit-overflow-scrolling:touch}
.gal-item{flex:0 0 min(78%,420px);scroll-snap-align:start;margin:0}
.gal-item img{width:100%;height:400px;border-radius:var(--radius);border:1px solid var(--border-soft);object-fit:contain;background:var(--bg3)}
.tech-grid{display:grid;grid-template-columns:1fr 1fr;gap:10px}
.tech-card{display:flex;align-items:center;gap:12px;padding:12px 14px;background:var(--glass);border:1px solid var(--glass-border);border-radius:var(--radius);box-shadow:var(--shadow-card)}
.tech-card-ic{flex:none;display:flex;align-items:center;justify-content:center;width:42px;height:42px;border-radius:10px;background:var(--bg3);color:var(--accent)}
.tech-card-tx{display:flex;flex-direction:column;min-width:0}
.tech-card-tx b{font-size:.92rem;color:var(--text)}
.tech-card-tx small{font-size:.78rem;color:var(--muted)}
.share-row{display:flex;align-items:center;gap:10px;margin-top:44px;color:var(--text2);font-size:.9rem;font-weight:600}
.share-btn{display:inline-flex;align-items:center;justify-content:center;width:44px;height:44px;border-radius:50%;background:var(--glass);border:1px solid var(--glass-border);color:var(--text);cursor:pointer;transition:var(--transition)}
.share-btn:hover{background:var(--accent-btn);color:#fff;border-color:var(--accent)}
.share-btn.copied{background:var(--success);color:#fff;border-color:var(--success)}
.pn-nav{display:grid;grid-template-columns:1fr 1fr;gap:14px;margin-top:48px}
.pn-card{display:flex;flex-direction:column;gap:4px;padding:18px;background:var(--glass);border:1px solid var(--glass-border);border-radius:var(--radius);box-shadow:var(--shadow-card);color:var(--text)}
.pn-card:last-child{text-align:right;align-items:flex-end}
.pn-card:hover{border-color:var(--accent-line);color:var(--text)}
.pn-dir{display:inline-flex;align-items:center;gap:6px;font-size:.75rem;text-transform:uppercase;letter-spacing:1.2px;color:var(--muted);font-weight:600}
.pn-card b{font-size:1rem;line-height:1.35}
.cta-box{margin-top:48px;padding:34px 28px;text-align:center;background:var(--glass);border:1px solid var(--glass-border);border-radius:var(--radius);box-shadow:var(--shadow-card)}
.cta-box h2{margin-bottom:10px;color:var(--text)}
.cta-box p{color:var(--text2);max-width:520px;margin:0 auto 20px}
.cta-box .case-head-btns{justify-content:center}
@media(max-width:640px){
  .case-head-inner{padding:18px}
  .case-banner{aspect-ratio:4/3}
  .info-bar{grid-template-columns:1fr 1fr}
  .tech-grid{grid-template-columns:1fr}
  .pn-nav{grid-template-columns:1fr}
  .pn-card:last-child{text-align:left;align-items:flex-start}
  .gal-item{flex-basis:82%}
}

/* ===== Skill: satu kartu, baris rapat ===== */
.skills-card{background:var(--glass);border:1px solid var(--glass-border);border-radius:var(--radius);box-shadow:var(--shadow-card);padding:8px 22px}
.skill-rows{display:grid;grid-template-columns:1fr;column-gap:36px}
.skill-row{padding:11px 0;border-bottom:1px solid var(--border-soft)}
.skill-row:last-child{border-bottom:none}
.skill-row-head{display:flex;justify-content:space-between;align-items:center;gap:10px;margin-bottom:6px}
.skill-row-head b{font-weight:600;font-size:.9rem}
.skill-pct{font-size:.85rem;color:var(--accent);font-weight:700;flex:none}
.bar.thin{height:5px}
@media(min-width:760px){
  .skill-rows{grid-template-columns:1fr 1fr}
  .skill-row:nth-last-child(2):nth-child(odd){border-bottom:none}
}

/* ===== Timeline pengalaman (pola repo PHP portofolio-) ===== */
.tl-tabs{display:flex;justify-content:center;gap:10px;margin-bottom:40px;flex-wrap:wrap}
.tl-tab{padding:8px 20px;background:var(--glass);border:1px solid var(--glass-border);border-radius:50px;color:var(--text2);font-size:.85rem;font-weight:600;cursor:pointer;transition:var(--transition);font-family:var(--font);min-height:44px}
.tl-tab.active,.tl-tab:hover{background:var(--accent-btn);color:#fff;border-color:var(--accent)}
.timeline2{position:relative;max-width:800px;margin:0 auto;padding-left:44px}
.timeline2::before{content:'';position:absolute;left:16px;top:6px;bottom:6px;width:1px;background:var(--accent-line)}
.tl2-item{position:relative;margin-bottom:26px;transition:opacity .55s ease,transform .55s ease}
.js-anim .tl2-item{opacity:0;transform:translateY(18px)}
.tl2-item.in{opacity:1;transform:none}
.tl2-marker{position:absolute;left:-44px;top:20px;width:34px;height:34px;border-radius:50%;background:var(--accent-btn);display:flex;align-items:center;justify-content:center;color:#fff;z-index:2;border:2px solid var(--bg);box-shadow:0 4px 14px rgba(0,102,255,.28)}
.tl2-marker.current::after{content:'';position:absolute;inset:-9px;border-radius:50%;border:1px solid var(--accent-line);opacity:.55;animation:tlpulse 1.8s ease-out infinite}
@keyframes tlpulse{0%{transform:scale(.7);opacity:.6}100%{transform:scale(1.25);opacity:0}}
.tl2-card{padding:22px 24px;background:var(--glass);border:1px solid var(--glass-border);border-radius:var(--radius);box-shadow:var(--shadow-card);transition:var(--transition)}
.tl2-card:hover{transform:translateX(5px);border-color:var(--accent-line)}
.tl2-head{display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;flex-wrap:wrap;gap:8px}
.tl2-date{font-size:.8rem;color:var(--text2);display:inline-flex;align-items:center;gap:6px;font-weight:600}
.badge-current{background:var(--success);color:#fff;padding:2px 9px;border-radius:10px;font-size:.7rem;font-weight:700}
.tl2-type{font-size:.7rem;padding:3px 11px;border-radius:10px;font-weight:700}
.tl2-type.badge-work{background:rgba(0,102,255,.14);color:var(--accent)}
.tl2-type.badge-education{background:rgba(16,185,129,.18);color:var(--success)}
.tl2-type.badge-certification{background:rgba(234,179,8,.16);color:var(--warning)}
.tl2-title{font-size:1.08rem;font-weight:700;margin-bottom:5px;color:var(--text);line-height:1.35}
.tl2-org{font-size:.86rem;color:var(--text2);margin-bottom:9px;display:flex;align-items:flex-start;gap:7px;flex-wrap:wrap}
.tl2-org>.ic{margin-top:3px;flex:none}
.tl2-org em{font-style:italic;font-weight:500;flex:1 1 auto}
.tl2-loc{display:inline-flex;align-items:center;gap:4px;font-size:.8rem;color:var(--muted);flex-basis:100%;padding-left:21px}
.tl2-desc{font-size:.9rem;color:var(--text2);line-height:1.75}
.tl2-desc strong{color:var(--text);font-weight:700}
.tl2-points{display:flex;flex-direction:column;gap:7px;margin-top:12px}
.tl2-points li{display:flex;gap:8px;align-items:flex-start;font-size:.87rem;color:var(--text2)}
.tl2-points li .ic{color:var(--accent);margin-top:3px}
.tl2-points strong{color:var(--text)}
.tl2-techs{display:flex;flex-wrap:wrap;gap:7px;margin-top:14px}
@media(min-width:900px){
  .timeline2{max-width:980px;padding-left:0}
  .timeline2::before{left:50%;margin-left:-1px}
  .tl2-item{width:calc(50% - 38px);margin-bottom:34px}
  .tl2-item.left{margin-right:auto}
  .tl2-item.right{margin-left:auto}
  .tl2-item.left .tl2-marker{left:auto;right:-55px}
  .tl2-item.right .tl2-marker{left:-55px}
  .tl2-item.left .tl2-card:hover{transform:translateX(-5px)}
}
@media(prefers-reduced-motion:reduce){
  .tl2-item{opacity:1;transform:none;transition:none}
  .tl2-marker.current::after{animation:none}
  .nav-inner{animation:none}
}

/* ===== Breadcrumb + galeri thumbnail (pola repo PHP) ===== */
.breadcrumb{display:flex;align-items:center;gap:7px;flex-wrap:wrap;font-size:.88rem;margin-bottom:18px;color:var(--muted)}
.breadcrumb a{font-weight:600}
.breadcrumb .sep{display:inline-flex;color:var(--muted)}
.breadcrumb .current{color:var(--text);font-weight:600}
.gal-main{border-radius:var(--radius);overflow:hidden;border:1px solid var(--glass-border);box-shadow:var(--shadow-card);background:var(--bg3)}
.gal-main img{width:100%;height:440px;object-fit:contain}
.gal-thumbs{display:flex;gap:10px;margin-top:12px;overflow-x:auto;padding-bottom:6px}
.gal-thumb{flex:0 0 92px;height:64px;padding:0;border:1px solid var(--glass-border);border-radius:10px;overflow:hidden;background:var(--bg3);cursor:pointer;transition:var(--transition)}
.gal-thumb img{width:100%;height:100%;object-fit:cover;object-position:top}
.gal-thumb.active{border-color:var(--accent)}
.gal-thumb:hover{border-color:var(--accent-light)}
@media(max-width:640px){.gal-main img{height:380px}}
"#;

pub const FAVICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect width="100" height="100" rx="22" fill="#0066ff"/><text x="50" y="70" font-size="58" font-family="Arial,sans-serif" font-weight="bold" fill="#ffffff" text-anchor="middle">A</text></svg>"##;

pub const CSS: &str = r#"
:root{
  --orange:#f97316; --orange-dark:#ea580c; --orange-soft:#fff3e8;
  --bg:#ffffff; --bg-soft:#faf7f4; --card:#ffffff; --text:#1c1917; --muted:#78716c;
  --border:#e7e0d9; --nav-bg:rgba(255,255,255,.88); --shadow:0 10px 30px rgba(28,25,23,.08);
  --radius:16px;
}
html[data-theme="dark"]{
  --orange-soft:#2a1c10;
  --bg:#121110; --bg-soft:#1a1816; --card:#1e1c1a; --text:#f5f0ea; --muted:#a8a29e;
  --border:#2e2a27; --nav-bg:rgba(18,17,16,.88); --shadow:0 10px 30px rgba(0,0,0,.45);
}
*{box-sizing:border-box;margin:0;padding:0}
html{scroll-behavior:smooth}
body{font-family:system-ui,-apple-system,"Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif;background:var(--bg);color:var(--text);line-height:1.65;transition:background .25s,color .25s}
a{color:var(--orange-dark);text-decoration:none}
a:hover{text-decoration:underline}
img{max-width:100%;display:block}
.container{max-width:1120px;margin:0 auto;padding:0 20px}
.btn{display:inline-block;background:var(--orange);color:#fff!important;padding:12px 26px;border-radius:999px;font-weight:600;border:2px solid var(--orange);cursor:pointer;font-size:1rem;transition:background .2s,transform .15s}
.btn:hover{background:var(--orange-dark);border-color:var(--orange-dark);text-decoration:none;transform:translateY(-1px)}
.btn.ghost{background:transparent;color:var(--orange-dark)!important}
.btn.ghost:hover{background:var(--orange-soft)}
.btn.small{padding:7px 16px;font-size:.9rem}
.btn.danger{background:#dc2626;border-color:#dc2626}
.btn.danger:hover{background:#b91c1c;border-color:#b91c1c}
.chip{display:inline-block;background:var(--orange-soft);color:var(--orange-dark);padding:3px 12px;border-radius:999px;font-size:.8rem;font-weight:600}
.ic{display:inline-block;vertical-align:-3px;flex:none}
.card .chip{align-self:flex-start}
.unread-dot{display:inline-block;width:9px;height:9px;border-radius:50%;background:#2563eb;margin-right:6px;vertical-align:1px}
.ic-sun{display:none}
html[data-theme="dark"] .ic-sun{display:inline-block}
html[data-theme="dark"] .ic-moon{display:none}
.admin-side a{display:flex;align-items:center;gap:10px}
.info-card h3 .ic{color:var(--orange);vertical-align:-4px}
.tag{display:inline-block;background:var(--bg-soft);border:1px solid var(--border);color:var(--muted);padding:2px 10px;border-radius:999px;font-size:.78rem;margin:2px 2px 2px 0}

/* nav */
header.nav{position:sticky;top:0;z-index:50;background:var(--nav-bg);backdrop-filter:blur(12px);border-bottom:1px solid var(--border)}
.nav-inner{display:flex;align-items:center;gap:28px;height:68px}
.logo{font-size:1.35rem;font-weight:800;color:var(--text)!important;letter-spacing:-.02em}
.logo span{color:var(--orange)}
nav.menu{display:flex;gap:24px;margin-left:auto}
nav.menu a{color:var(--text);font-weight:500}
nav.menu a:hover,nav.menu a.active{color:var(--orange-dark);text-decoration:none}
.theme-btn{background:var(--bg-soft);border:1px solid var(--border);color:var(--text);width:40px;height:40px;border-radius:50%;cursor:pointer;font-size:1.05rem;line-height:1}
.burger{display:none;background:none;border:none;font-size:1.5rem;color:var(--text);cursor:pointer;margin-left:auto}
@media(max-width:760px){
  nav.menu{display:none;position:absolute;top:68px;left:0;right:0;flex-direction:column;background:var(--bg);padding:16px 20px;border-bottom:1px solid var(--border);gap:14px}
  nav.menu.open{display:flex}
  .burger{display:block}
  .theme-btn{margin-left:0}
}

/* hero */
.hero{padding:84px 0 64px;background:var(--bg-soft)}
.hero .hello{color:var(--orange-dark);font-weight:700;letter-spacing:.08em;text-transform:uppercase;font-size:.85rem}
.hero h1{font-size:clamp(2.2rem,6vw,3.6rem);line-height:1.12;letter-spacing:-.02em;margin:10px 0}
.hero h1 .accent{color:var(--orange)}
.typing{font-size:clamp(1.15rem,3vw,1.5rem);font-weight:600;color:var(--muted);min-height:1.6em}
.typing .cursor{color:var(--orange);animation:blink 1s steps(1) infinite}
@keyframes blink{50%{opacity:0}}
.hero p.desc{max-width:620px;color:var(--muted);margin:16px 0 28px;font-size:1.08rem}
.hero .cta{display:flex;gap:14px;flex-wrap:wrap}
.stats{display:grid;grid-template-columns:repeat(4,1fr);gap:16px;margin-top:52px}
.stat{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);padding:22px;text-align:center;box-shadow:var(--shadow)}
.stat b{font-size:2rem;color:var(--orange);display:block;line-height:1.1}
.stat span{color:var(--muted);font-size:.9rem}
@media(max-width:760px){.stats{grid-template-columns:repeat(2,1fr)}}

section.block{padding:72px 0}
section.block.soft{background:var(--bg-soft)}
.sec-head{text-align:center;max-width:640px;margin:0 auto 44px}
.sec-head .kicker{color:var(--orange-dark);font-weight:700;letter-spacing:.08em;text-transform:uppercase;font-size:.82rem}
.sec-head h2{font-size:clamp(1.7rem,4vw,2.3rem);letter-spacing:-.02em;margin:6px 0}
.sec-head p{color:var(--muted)}

.grid{display:grid;grid-template-columns:repeat(3,1fr);gap:24px}
.grid.two{grid-template-columns:repeat(2,1fr)}
@media(max-width:900px){.grid{grid-template-columns:repeat(2,1fr)}}
@media(max-width:600px){.grid,.grid.two{grid-template-columns:1fr}}
.card{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);overflow:hidden;box-shadow:var(--shadow);display:flex;flex-direction:column;transition:transform .18s}
.card:hover{transform:translateY(-4px)}
.card .thumb{aspect-ratio:16/10;background:var(--orange-soft);display:flex;align-items:center;justify-content:center;color:var(--orange)}
.card .thumb img{width:100%;height:100%;object-fit:cover}
.card .body{padding:20px;display:flex;flex-direction:column;gap:8px;flex:1}
.card h3{font-size:1.18rem;line-height:1.35}
.card h3 a{color:var(--text)}
.card p{color:var(--muted);font-size:.95rem}
.card .meta{margin-top:auto;padding-top:8px;color:var(--muted);font-size:.85rem;display:flex;gap:12px;flex-wrap:wrap;align-items:center}
.filters{display:flex;gap:10px;flex-wrap:wrap;justify-content:center;margin-bottom:36px}
.filters a{padding:8px 18px;border-radius:999px;border:1px solid var(--border);color:var(--text);font-weight:500;background:var(--card)}
.filters a:hover{text-decoration:none;border-color:var(--orange)}
.filters a.active{background:var(--orange);border-color:var(--orange);color:#fff}

.skills{display:grid;grid-template-columns:repeat(2,1fr);gap:18px 40px}
@media(max-width:700px){.skills{grid-template-columns:1fr}}
.skill .row{display:flex;justify-content:space-between;font-weight:600;margin-bottom:6px}
.skill .bar{height:9px;background:var(--border);border-radius:99px;overflow:hidden}
.skill .fill{height:100%;background:var(--orange);border-radius:99px}

.timeline{max-width:760px;margin:0 auto;position:relative;padding-left:28px}
.timeline::before{content:"";position:absolute;left:8px;top:6px;bottom:6px;width:2px;background:var(--border)}
.tl-item{position:relative;padding-bottom:34px}
.tl-item::before{content:"";position:absolute;left:-27px;top:7px;width:14px;height:14px;border-radius:50%;background:var(--orange);border:3px solid var(--bg)}
.tl-item .when{color:var(--orange-dark);font-weight:700;font-size:.88rem}
.tl-item h3{margin:2px 0}
.tl-item .where{color:var(--muted);font-weight:500}
.tl-item p{color:var(--muted)}

.testi{padding:26px}
.testi .stars{color:var(--orange);display:flex;gap:2px}
.testi p{color:var(--text);font-size:1rem}
.testi .who{margin-top:auto;padding-top:14px}
.testi .who b{display:block}
.testi .who span{color:var(--muted);font-size:.88rem}

.service{padding:30px 26px;text-align:left;position:relative}
.service .icon{color:var(--orange);margin-bottom:12px;line-height:1}
.service .price{font-size:1.5rem;font-weight:800;color:var(--orange-dark);margin:12px 0 2px}
.service .per{color:var(--muted);font-size:.9rem}
.service ul{list-style:none;margin:16px 0 22px;display:grid;gap:8px}
.service ul li{padding-left:26px;position:relative}
.service ul li::before{content:"";position:absolute;left:0;top:3px;width:17px;height:17px;background:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%23f97316' stroke-width='2.5' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='M20 6 9 17l-5-5'/%3E%3C/svg%3E") center/contain no-repeat}
.service.popular{border:2px solid var(--orange)}
.service .badge{position:absolute;top:16px;right:16px}

.article{max-width:780px;margin:0 auto}
.article h1{font-size:clamp(1.9rem,5vw,2.7rem);line-height:1.2;letter-spacing:-.02em;margin:12px 0}
.article .meta{color:var(--muted);display:flex;gap:14px;flex-wrap:wrap;margin-bottom:26px}
.article .hero-img{border-radius:var(--radius);margin-bottom:30px;width:100%}
.prose{font-size:1.06rem}
.prose h2{margin:34px 0 12px;font-size:1.55rem}
.prose h3{margin:26px 0 10px;font-size:1.25rem}
.prose p{margin-bottom:16px}
.prose ul,.prose ol{margin:0 0 16px 22px}
.prose li{margin-bottom:6px}
.prose code{background:var(--bg-soft);border:1px solid var(--border);padding:1px 6px;border-radius:6px;font-size:.92em}
.prose pre{background:#1c1917;color:#faf7f4;padding:18px;border-radius:12px;overflow:auto;margin-bottom:16px}
.prose pre code{background:none;border:none;color:inherit;padding:0}
.prose blockquote{border-left:4px solid var(--orange);padding:4px 0 4px 18px;color:var(--muted);margin-bottom:16px}
.prose table{border-collapse:collapse;width:100%;margin-bottom:16px}
.prose th,.prose td{border:1px solid var(--border);padding:8px 12px;text-align:left}

form .field{margin-bottom:18px}
form label{display:block;font-weight:600;margin-bottom:6px}
form input[type=text],form input[type=email],form input[type=password],form input[type=number],form input[type=date],form input[type=url],form select,form textarea{
  width:100%;padding:12px 14px;border:1px solid var(--border);border-radius:12px;background:var(--card);color:var(--text);font:inherit}
form textarea{min-height:130px;resize:vertical}
form input:focus,form select:focus,form textarea:focus{outline:2px solid var(--orange);outline-offset:1px;border-color:var(--orange)}
.check{display:flex;align-items:center;gap:9px;font-weight:500}
.check input{width:18px;height:18px;accent-color:var(--orange)}
.alert{padding:14px 18px;border-radius:12px;margin-bottom:22px;font-weight:500}
.alert.ok{background:#dcfce7;color:#166534}
.alert.err{background:#fee2e2;color:#991b1b}
html[data-theme="dark"] .alert.ok{background:#14532d;color:#bbf7d0}
html[data-theme="dark"] .alert.err{background:#7f1d1d;color:#fecaca}
.contact-grid{display:grid;grid-template-columns:1fr 1.4fr;gap:40px;align-items:start}
@media(max-width:800px){.contact-grid{grid-template-columns:1fr}}
.info-card{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);padding:24px;box-shadow:var(--shadow);margin-bottom:18px}
.info-card h3{margin-bottom:6px}
.info-card p{color:var(--muted)}

.comment{border:1px solid var(--border);border-radius:12px;padding:16px 18px;margin-bottom:14px;background:var(--card)}
.comment .who{font-weight:700}
.comment .when{color:var(--muted);font-size:.85rem;margin-left:8px}
.comment p{margin-top:6px}

footer.site{background:#1c1917;color:#d6d3d1;padding:56px 0 28px;margin-top:0}
footer.site a{color:#fdba74}
.foot-grid{display:grid;grid-template-columns:2fr 1fr 1fr;gap:36px;margin-bottom:36px}
@media(max-width:760px){.foot-grid{grid-template-columns:1fr}}
footer.site h4{color:#fff;margin-bottom:14px}
footer.site ul{list-style:none;display:grid;gap:9px}
.foot-bottom{border-top:1px solid #44403c;padding-top:20px;display:flex;justify-content:space-between;gap:16px;flex-wrap:wrap;font-size:.92rem}
.newsletter{display:flex;gap:8px;margin-top:12px}
.newsletter input{flex:1;padding:11px 14px;border-radius:999px;border:1px solid #44403c;background:#292524;color:#fff;font:inherit;min-width:0}
.wa-float{position:fixed;right:20px;bottom:20px;width:56px;height:56px;border-radius:50%;background:#25d366;color:#fff!important;display:flex;align-items:center;justify-content:center;font-size:1.6rem;box-shadow:0 8px 24px rgba(0,0,0,.25);z-index:60}
.wa-float:hover{text-decoration:none;transform:scale(1.06)}
.center{text-align:center}
.mt{margin-top:40px}
.page-head{padding:64px 0 10px;text-align:center}
.page-head h1{font-size:clamp(2rem,5vw,2.8rem);letter-spacing:-.02em}
.page-head p{color:var(--muted);max-width:600px;margin:10px auto 0}

/* admin */
.admin-wrap{display:grid;grid-template-columns:230px 1fr;min-height:100vh}
.admin-side{background:#1c1917;color:#d6d3d1;padding:24px 18px;display:flex;flex-direction:column;gap:4px}
.admin-side .logo{color:#fff!important;margin-bottom:22px}
.admin-side a{color:#d6d3d1;padding:9px 12px;border-radius:10px;font-weight:500}
.admin-side a:hover,.admin-side a.active{background:#292524;color:#fdba74;text-decoration:none}
.admin-side .spacer{flex:1}
.admin-main{padding:34px;max-width:1080px;width:100%}
.admin-main h1{font-size:1.7rem;margin-bottom:6px}
.admin-main .sub{color:var(--muted);margin-bottom:26px}
@media(max-width:820px){.admin-wrap{grid-template-columns:1fr}.admin-side{flex-direction:row;flex-wrap:wrap;align-items:center}.admin-side .logo{margin:0 12px 0 0}.admin-main{padding:22px 16px}}
.stat-grid{display:grid;grid-template-columns:repeat(4,1fr);gap:18px;margin-bottom:30px}
@media(max-width:900px){.stat-grid{grid-template-columns:repeat(2,1fr)}}
table.list{width:100%;border-collapse:collapse;background:var(--card);border:1px solid var(--border);border-radius:var(--radius);overflow:hidden}
table.list th,table.list td{padding:12px 16px;text-align:left;border-bottom:1px solid var(--border);vertical-align:top}
table.list th{background:var(--bg-soft);font-size:.85rem;text-transform:uppercase;letter-spacing:.05em;color:var(--muted)}
table.list tr:last-child td{border-bottom:none}
.row-actions{display:flex;gap:8px;flex-wrap:wrap}
.row-actions form{display:inline}
.link-btn{background:none;border:none;color:#dc2626;cursor:pointer;font:inherit;font-weight:600;padding:0}
.link-btn:hover{text-decoration:underline}
.panel{background:var(--card);border:1px solid var(--border);border-radius:var(--radius);padding:26px;box-shadow:var(--shadow)}
.form-grid{display:grid;grid-template-columns:1fr 1fr;gap:0 22px}
@media(max-width:700px){.form-grid{grid-template-columns:1fr}}
.form-grid .full{grid-column:1/-1}
.login-box{max-width:420px;margin:9vh auto;padding:0 20px}
.pill{font-size:.78rem;font-weight:700;padding:2px 10px;border-radius:999px;background:var(--orange-soft);color:var(--orange-dark)}
.pill.green{background:#dcfce7;color:#166534}
.pill.gray{background:var(--bg-soft);color:var(--muted)}
"#;

pub const FAVICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect width="100" height="100" rx="22" fill="#f97316"/><text x="50" y="70" font-size="58" font-family="Arial,sans-serif" font-weight="bold" fill="#ffffff" text-anchor="middle">A</text></svg>"##;

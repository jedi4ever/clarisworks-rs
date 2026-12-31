//! The style sheet of every page (inline: the policies allow `style-src 'unsafe-inline'` only).

/// Page frame, index tree, tabs and tab contents, then the web viewer's page grid, info pane
/// and pager rules (`web/src/pages.css`, shared, ADR 0065).
pub const STYLE: &str = concat!("body{font:14px/1.4 system-ui,sans-serif;margin:0;color:#222}\
a{color:#0645ad;text-decoration:none}a:hover{text-decoration:underline}\
body.plain,body.index{max-width:1200px;margin:0 auto;padding:0 1em 1em}\
header{display:flex;gap:1em;align-items:center;flex-wrap:wrap;border-bottom:1px solid #ccc}\
header h1{font-size:1.2em;margin:.4em 0;word-break:break-all}\
body.index header{position:sticky;top:0;background:#fff;z-index:2}\
nav.tabs{display:flex;flex-wrap:wrap;gap:.3em}\
nav.tabs a,nav.tabs span.tab,nav.steps a{padding:.2em .6em;border:1px solid #ccc;border-radius:4px}\
nav.tabs a.current{background:#222;color:#fff}\
nav.tabs span.disabled{color:#aaa;border-style:dashed;cursor:default}\
nav.steps{display:flex;flex-wrap:wrap;gap:.4em;align-items:center}\
pre{background:#f6f6f6;padding:.8em;overflow:auto;white-space:pre-wrap;word-break:break-word}\
pre.error{background:#fdecea;border-left:4px solid #c62828}\
ul.tree{list-style:none;padding-left:1.2em}details>summary{cursor:pointer;font-weight:600}\
li.file{padding:0 .3em;border-radius:3px}li.file,details{scroll-margin:4.5em 0 2em}li.file.selected{background:#ffe9a8}\
#current>summary{background:#ffe9a8}\
.meta{color:#777;font-size:.9em;margin-left:.5em}table.csv{border-collapse:collapse;margin-bottom:1.5em}\
table.csv td{border:1px solid #ddd;padding:2px 6px}.grid{display:flex;flex-wrap:wrap;gap:1em}\
.grid figure{margin:0;padding:.5em;border:1px solid #ddd;max-width:360px}\
.grid img{max-width:340px;max-height:340px;image-rendering:pixelated;background:#fff}\
figcaption{font-size:.85em;color:#555;word-break:break-all}\
iframe.document,object.pdf{width:100%;height:calc(100vh - 8em);border:1px solid #ccc;background:#fff}\
form.search input[type=search]{width:24em;max-width:60vw;padding:.3em}\
.layout{display:grid;grid-template-columns:minmax(12em,18em) minmax(0,1fr)}\
nav.sidebar{position:sticky;top:0;height:100vh;overflow:auto;box-sizing:border-box;\
border-right:1px solid #ccc;background:#fafafa;font-size:.92em}\
nav.sidebar p{margin:0;padding:.5em .8em;font-weight:600;overflow-wrap:anywhere}\
nav.sidebar ol{list-style:none;margin:0;padding:0 0 1em}\
nav.sidebar li a{display:block;padding:.1em .8em;overflow-wrap:anywhere}\
nav.sidebar li a[aria-current]{background:#222;color:#fff}\
main{min-width:0;padding:0 1em 1em}\
.topbar{position:sticky;top:0;background:#fff;z-index:2;border-bottom:1px solid #ccc;\
padding:.4em 0;display:flex;flex-direction:column;gap:.4em}\
nav.crumbs{font-size:1.1em;font-weight:600;overflow-wrap:anywhere}nav.crumbs .sep{color:#999;margin:0 .3em}\
.bar{display:flex;flex-wrap:wrap;gap:.8em;align-items:center}.pos{color:#555}\
kbd{border:1px solid #bbb;border-bottom-width:2px;border-radius:3px;padding:0 .35em;\
font:12px ui-monospace,monospace;background:#f6f6f6}\
#help{display:none;position:fixed;inset:0;background:rgba(0,0,0,.4);z-index:10}\
#help:target,#help.open{display:block}\
#help .box{background:#fff;max-width:32em;margin:8vh auto;padding:.5em 1.5em 1em;border-radius:6px}\
#help td{padding:.15em .6em .15em 0;vertical-align:top}\
.hint{display:none;margin:0;padding:.3em .6em;background:#fff4c4;border:1px solid #e0c060;border-radius:4px}\
.hint.open{display:block}\
article.md-preview{max-width:50em}article.md-preview img{max-width:100%;height:auto;background:#fff}\
article.md-preview table{border-collapse:collapse}\
article.md-preview td,article.md-preview th{border:1px solid #ddd;padding:2px 6px}\
@media (max-width:760px){.layout{display:block}nav.sidebar{position:static;height:auto;\
max-height:30vh;border-right:0;border-bottom:1px solid #ccc}}\
.page-tools{display:inline-flex;flex-wrap:wrap;gap:.4em;align-items:center}\
.page-tools button{font:inherit;padding:.15em .6em;border:1px solid #ccc;border-radius:4px;background:#fff;\
color:inherit;cursor:pointer}.page-tools button:disabled{color:#aaa;cursor:default}\
.page-tools .pager button{padding:.1em .5em}\
", include_str!("../../../../web/src/pages.css"));

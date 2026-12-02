/* PowerSlideSuper inline search; shares the existing Scripture worker and Rust parser. */
(()=>{
"use strict";
const BOOK_EN=["Genesis","Exodus","Leviticus","Numbers","Deuteronomy","Joshua","Judges","Ruth","1 Samuel","2 Samuel","1 Kings","2 Kings","1 Chronicles","2 Chronicles","Ezra","Nehemiah","Esther","Job","Psalms","Proverbs","Ecclesiastes","Song of Solomon","Isaiah","Jeremiah","Lamentations","Ezekiel","Daniel","Hosea","Joel","Amos","Obadiah","Jonah","Micah","Nahum","Habakkuk","Zephaniah","Haggai","Zechariah","Malachi","Matthew","Mark","Luke","John","Acts","Romans","1 Corinthians","2 Corinthians","Galatians","Ephesians","Philippians","Colossians","1 Thessalonians","2 Thessalonians","1 Timothy","2 Timothy","Titus","Philemon","Hebrews","James","1 Peter","2 Peter","1 John","2 John","3 John","Jude","Revelation"];
const origin=location.origin, base=new URL("../../scripture/",location.href);
const names=new Map(), added=new Set();
let deckUid="";
let root,address,content,langButton,status,results,more,worker,ready=false,lang="kh",mode="address",timer,seq=0,request="",pending=null,page=1,total=0,rows=[];
const id=()=> "inline-"+Date.now().toString(36)+"-"+(++seq);
const post=(type,fields)=>window.postMessage({type,...fields},origin);
const make=(tag,cls,text)=>{const el=document.createElement(tag);if(cls)el.className=cls;if(text!==undefined)el.textContent=text;return el};
const key=h=>h.id+" "+h.chapter+":"+h.verse+(h.end&&h.end!==h.verse?"-"+h.end:"");
const number=n=>lang==="kh"?String(n).replace(/[0-9]/g,x=>"០១២៣៤៥៦៧៨៩"[Number(x)]):String(n);
const reference=h=>(lang==="en"?(names.get(h.id)||h.name):h.name)+" "+number(h.chapter)+":"+number(h.verse)+(h.end&&h.end!==h.verse?"-"+number(h.end):"");
const t=(en,kh)=>lang==="kh"?kh:en;
function note(s){status.textContent=s;}
function language(){address.placeholder=t("Search address","ព្រះបន្ទូល");content.placeholder=t("Search content","ស្វែងរកអត្ថបទ");address.setAttribute("aria-label",address.placeholder);content.setAttribute("aria-label",content.placeholder);langButton.textContent=lang.toUpperCase();render(rows);}
function icon(kind){
 const paths={add:'<circle cx="12" cy="12" r="11" fill="#ff204e"/><path d="M12 6v12M6 12h12" stroke="white" stroke-width="3" stroke-linecap="round"/>',added:'<circle cx="12" cy="12" r="11" fill="#25b96b"/><path d="m6.5 12 3.5 4 7.5-8" fill="none" stroke="white" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>',copy:'<g fill="none" stroke="#818895" stroke-width="1.8"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/></g>',show:'<g fill="none" stroke="#1677dd" stroke-width="1.8" stroke-linejoin="round"><rect x="3" y="3" width="18" height="13" rx="2"/><path d="M12 16v5m-5 0h10m-7-14 5 3-5 3z"/></g>',search:'<g fill="none" stroke="#169bd5" stroke-width="2.5" stroke-linecap="round"><circle cx="10" cy="10" r="6"/><path d="m14.5 14.5 6 6"/></g>'};
 return '<svg viewBox="0 0 24 24" aria-hidden="true">'+paths[kind]+'</svg>';
}
function action(kind,label,fn,disabled=false){const b=make("button","qs-action");b.type="button";b.title=label;b.setAttribute("aria-label",label);b.innerHTML=icon(kind);b.disabled=disabled;b.onclick=fn;return b;}
function send(hit,show){if(pending)return;pending={id:id(),hit,show,uid:deckUid};note(t("Preparing Scripture…","កំពុងរៀបចំ…"));render(rows);post("tahoe-scripture-add",{id:pending.id,refs:key(hit),show:show?"1":"0"});}
async function copy(hit){const text=reference(hit)+"\n"+hit.text;try{await navigator.clipboard.writeText(text);note(t("Copied","បានចម្លង"));}catch{const a=make("textarea");a.value=text;root.append(a);a.select();const ok=document.execCommand("copy");a.remove();note(ok?t("Copied","បានចម្លង"):"Copy unavailable");}}
function choose(q){address.value=q;content.value="";mode="address";search();}
function render(items){
 rows=items;results.replaceChildren();
 for(const h of items){
  const row=make("div","qs-row");
  if(h.kind==="warning"||h.kind==="heading"){row.append(make("span","qs-text",h.text));results.append(row);continue;}
  if(h.kind==="choices"||h.kind==="book"){
   row.append(make("span","qs-text",h.text||h.name||""));
   const opts=h.kind==="choices"?(h.options||[]).map(x=>[x.name+" · "+x.en,x.name+(x.suffix?" "+x.suffix:"")]):(h.chapters||[]).map(ch=>[number(ch),h.id+" "+ch]);
   for(const [label,q] of opts){const b=make("button","qs-choice",label);b.onclick=()=>choose(q);row.append(b);}results.append(row);continue;
  }
  if(!h.id||!h.verse)continue;
  const text=make("div","qs-text"),ref=make("strong","",reference(h)),body=make("span","",h.text);
  text.append(ref,body);body.title=h.text;row.append(text);
  const done=added.has(key(h));
  row.append(action(done?"added":"add",done?t("Added","បានបន្ថែម"):t("Add to Slide","បន្ថែមទៅស្លាយ"),()=>send(h,false),done||!!pending),action("copy",t("Copy","ចម្លង"),()=>copy(h)),action("show",t("Show Now","បង្ហាញឥឡូវ"),()=>send(h,true),!!pending));
  results.append(row);
 }
 more.hidden=mode!=="content"||page*80>=total;
}
function search(){
 clearTimeout(timer);request=id();page=1;total=0;render([]);
 const q=(mode==="address"?address:content).value.trim();
 if(!q){note("");return;}
 if(!ready){note(t("Preparing Bible index…","កំពុងរៀបចំព្រះគម្ពីរ…"));return;}
 note(t("Searching…","កំពុងស្វែងរក…"));
 const req=request;timer=setTimeout(()=>{if(req!==request)return;if(mode==="address")post("tahoe-scripture-parse",{id:req,text:q});else worker.postMessage({type:"search",query:q,id:req,page:1});},220);
}
async function init(){
 try{
 const res=await fetch(new URL("data/manifest.json",base));if(!res.ok)throw Error("Bible manifest unavailable");
 const manifest=await res.json();if(manifest.books.length!==66)throw Error("Expected 66 books");
 manifest.books.forEach((b,i)=>names.set(b.id,BOOK_EN[(b.order||i+1)-1]||b.id));
 worker=new Worker(new URL("scripture-worker.js?web=1",base));
 worker.onmessage=e=>{const d=e.data;if(d.type==="ready"){ready=true;search();}else if(d.type==="error")note(d.message);else if(d.type==="addressResults"&&d.id===request&&mode==="address"){render(d.rows);note(d.rows.length?"":t("No results","រកមិនឃើញលទ្ធផល"));}else if(d.type==="results"&&d.id===request&&mode==="content"){page=d.page;total=d.total;render(page===1?d.items:[...rows,...d.items]);note(total?String(total)+" "+t("results","លទ្ធផល"):t("No results","រកមិនឃើញលទ្ធផល"));}};
 worker.onerror=()=>note("Bible search worker unavailable");
 worker.postMessage({type:"init",books:manifest.books});
 }catch(e){note(String(e.message||e));}
}
function mount(){
 root=make("section","");root.id="pssuper-inline-scripture";root.setAttribute("aria-label","Quick Bible Search");
 const style=make("style");style.textContent=`
@font-face{font-family:"PSS UI Inter";font-style:normal;font-weight:400;font-display:swap;src:url('../../scripture/assets/fonts/inter/inter-latin-400-normal.woff2') format('woff2');unicode-range:U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+2000-206F,U+20AC,U+2122,U+2191,U+2193,U+2212,U+2215,U+FEFF,U+FFFD}
@font-face{font-family:"PSS UI Inter";font-style:normal;font-weight:600;font-display:swap;src:url('../../scripture/assets/fonts/inter/inter-latin-600-normal.woff2') format('woff2');unicode-range:U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+2000-206F,U+20AC,U+2122,U+2191,U+2193,U+2212,U+2215,U+FEFF,U+FFFD}
@font-face{font-family:"PSS UI Inter";font-style:normal;font-weight:700;font-display:swap;src:url('../../scripture/assets/fonts/inter/inter-latin-700-normal.woff2') format('woff2');unicode-range:U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+2000-206F,U+20AC,U+2122,U+2191,U+2193,U+2212,U+2215,U+FEFF,U+FFFD}
@font-face{font-family:"PSS UI Battambang";font-style:normal;font-weight:400;font-display:swap;src:url('../../assets/fonts/khmer-os/KhmerOSbattambang.ttf') format('truetype')}
@font-face{font-family:"PSS UI Battambang";font-style:normal;font-weight:700;font-display:swap;src:url('../../assets/fonts/khmer-os/KhmerOSBattambang-Bold.ttf') format('truetype')}
 #pssuper-inline-scripture{position:fixed;z-index:2147481000;display:flex;flex-direction:column;box-sizing:border-box;overflow:hidden;gap:3px;background:#f5f5f7;color:#25252a;font:12px/1.35 "PSS UI Inter","PSS UI Battambang",system-ui,sans-serif;padding:4px 3px 2px;--qs-border:#c5c7ce}
 #pssuper-inline-scripture[hidden],#pssuper-inline-scripture [hidden]{display:none!important}
 #pssuper-inline-scripture.dark{background:#26282d;color:#eee;--qs-border:#666}
 #pssuper-inline-scripture .qs-top{display:flex;align-items:center;gap:5px;flex:none;min-width:0;padding:1px 0 2px}
 #pssuper-inline-scripture svg{width:20px;height:20px;display:block}
 #pssuper-inline-scripture input{box-sizing:border-box;height:25px;min-width:0;border:1px solid var(--qs-border);border-radius:15px;padding:2px 9px;background:transparent;color:inherit;font:inherit}
 #pssuper-inline-scripture input:first-of-type{flex:0 1 min(32%,220px);width:min(32%,220px);max-width:220px}
 #pssuper-inline-scripture input:nth-of-type(2){flex:1 1 0;width:0}
 #pssuper-inline-scripture input:focus{border-color:#169bd5;outline:1px solid #169bd5;outline-offset:0}
 #pssuper-inline-scripture button{font:inherit;color:inherit;cursor:pointer;border:0;background:transparent}
 #pssuper-inline-scripture button:focus-visible{outline:2px solid #1677dd}
 #pssuper-inline-scripture .qs-action{padding:1px;flex:0 0 23px;height:23px;border-radius:5px}
 #pssuper-inline-scripture button:disabled{cursor:default}
 #pssuper-inline-scripture .qs-row{display:flex;align-items:center;gap:5px;min-height:25px;border-bottom:1px solid var(--qs-border);padding:2px 0}
 #pssuper-inline-scripture .qs-text{flex:1;min-width:0;overflow:hidden;display:flex;gap:6px;align-items:baseline}
 #pssuper-inline-scripture .qs-text strong{color:#1677dd;white-space:nowrap;flex:none}
 #pssuper-inline-scripture .qs-text span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
 #pssuper-inline-scripture .qs-results{overflow:auto;flex:1;min-height:0}
 #pssuper-inline-scripture .qs-status{font-size:10px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;flex:none}
 #pssuper-inline-scripture .qs-status:empty{display:none}
 #pssuper-inline-scripture .qs-choice{border:1px solid var(--qs-border);border-radius:4px;flex:none}
 #pssuper-inline-scripture .qs-more{align-self:flex-start;color:#1677dd;padding:2px}
 `;document.head.append(style);
 const top=make("div","qs-top"),magnifier=make("span");magnifier.innerHTML=icon("search");
 address=make("input");address.type="search";address.autocomplete="off";
 content=make("input");content.type="search";content.autocomplete="off";
 langButton=make("button");langButton.title="Khmer / English";langButton.onclick=()=>{lang=lang==="en"?"kh":"en";language();};
 address.oninput=()=>{mode="address";content.value="";search();};content.oninput=()=>{mode="content";address.value="";search();};
 top.append(magnifier,address,content,langButton);
 status=make("div","qs-status");status.setAttribute("role","status");
 results=make("div","qs-results");more=make("button","qs-more","More results");more.hidden=true;more.onclick=()=>{if(ready&&mode==="content")worker.postMessage({type:"search",query:content.value.trim(),id:request,page:page+1});};
 root.append(top,status,results,more);document.body.append(root);language();init();
}
window.tahoeInlineScripture=rect=>{
 if(!rect){if(root)root.hidden=true;return;}
 if(!root)mount();root.hidden=false;
 const [x,y,w,h,dark,uid]=rect;root.classList.toggle("dark",dark);
 if(uid!==deckUid){deckUid=uid;added.clear();render(rows);}
 const css={left:x+"px",top:y+"px",width:w+"px",height:h+"px"};for(const [k,v] of Object.entries(css))if(root.style[k]!==v)root.style[k]=v;
};
window.addEventListener("message",e=>{
 if(e.origin!==origin||e.source!==window||!root)return;const d=e.data||{};
 if(d.type==="tahoe-scripture-plan"&&d.id===request&&mode==="address"){try{worker.postMessage({type:"address",id:d.id,plan:JSON.parse(d.plan)});}catch{note("Invalid Bible reference");}}
 if(d.type==="tahoe-scripture-result"&&pending?.id===d.id){if(!pending.show&&pending.uid===deckUid&&String(d.status).startsWith("Added "))added.add(key(pending.hit));pending=null;note(d.status);render(rows);}
});
})();

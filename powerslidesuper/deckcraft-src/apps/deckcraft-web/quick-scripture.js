/* PowerSlideSuper inline search; shares the existing Scripture worker and Rust parser. */
(()=>{
"use strict";
const BOOK_EN=["Genesis","Exodus","Leviticus","Numbers","Deuteronomy","Joshua","Judges","Ruth","1 Samuel","2 Samuel","1 Kings","2 Kings","1 Chronicles","2 Chronicles","Ezra","Nehemiah","Esther","Job","Psalms","Proverbs","Ecclesiastes","Song of Solomon","Isaiah","Jeremiah","Lamentations","Ezekiel","Daniel","Hosea","Joel","Amos","Obadiah","Jonah","Micah","Nahum","Habakkuk","Zephaniah","Haggai","Zechariah","Malachi","Matthew","Mark","Luke","John","Acts","Romans","1 Corinthians","2 Corinthians","Galatians","Ephesians","Philippians","Colossians","1 Thessalonians","2 Thessalonians","1 Timothy","2 Timothy","Titus","Philemon","Hebrews","James","1 Peter","2 Peter","1 John","2 John","3 John","Jude","Revelation"];
const origin=location.origin, base=new URL("../../scripture/",location.href);
const names=new Map(), added=new Set();
let deckUid="", overlayBlocked=false;
function setOverlayBlocked(blocked){
 blocked=!!blocked;
 if(!root){overlayBlocked=blocked;return;}
 if(blocked){
  // Keep the DOM, inputs, results and scroll positions mounted. Removing the
  // overlay from hit-testing is as important as removing it from sight.
  if(!overlayBlocked){
   const active=document.activeElement;
   if(active&&(root.contains(active)||popup?.contains(active)))active.blur();
  }
  hidePopup();
 }
 overlayBlocked=blocked;
 root.classList.toggle("qs-blocked",blocked);
 root.inert=blocked;
}
let popup,popupAnchor=null,popupTimer,popupHide,scrollObserver,scrollControls=[];
let hoveringPopup=false;
const khmerNumber=n=>String(n).replace(/[0-9]/g,c=>"០១២៣៤៥៦៧៨៩"[Number(c)]);
// Match the worker's normalization, but keep offsets into the original text
// so accents, Khmer combining marks and zero-width characters remain intact.
const normalizeSearch=s=>String(s||"").toLowerCase().replace(/[០-៩]/g,c=>String("០១២៣៤៥៦៧៨៩".indexOf(c))).replace(/[\u200b\u200c\u200d]/g,"").normalize("NFC").trim();
function matchRanges(text,query){
 const q=normalizeSearch(query);if(!q)return [];
 const input=String(text),segments=typeof Intl.Segmenter==="function"?Array.from(new Intl.Segmenter(undefined,{granularity:"grapheme"}).segment(input),x=>({text:x.segment,start:x.index})):Array.from(input.matchAll(/\P{M}\p{M}*|\p{M}+/gu),x=>({text:x[0],start:x.index}));
 let normalized="",offsets=[];
 for(const part of segments){
  const value=part.text.toLowerCase().replace(/[០-៩]/g,c=>String("០១២៣៤៥៦៧៨៩".indexOf(c))).replace(/[\u200b\u200c\u200d]/g,"").normalize("NFC");
  normalized+=value;
  for(let i=0;i<value.length;i++)offsets.push([part.start,part.start+part.text.length]);
 }
 const ranges=[];let start=0,pos;
 while((pos=normalized.indexOf(q,start))!==-1){
  const a=offsets[pos][0],b=offsets[pos+q.length-1][1],last=ranges.at(-1);
  if(last&&a<=last[1])last[1]=Math.max(last[1],b);else ranges.push([a,b]);
  start=pos+q.length;
 }
 return ranges;
}
function appendHighlighted(parent,text,query){
 const value=String(text??"");let pos=0;
 for(const [a,b] of matchRanges(value,query)){
  parent.append(document.createTextNode(value.slice(pos,a)),make("mark","qs-match",value.slice(a,b)));pos=b;
 }
 parent.append(document.createTextNode(value.slice(pos)));
}
function verseParts(hit){
 return Array.isArray(hit.verses)&&hit.verses.length?hit.verses.map(v=>({verse:v.verse,text:String(v.text??"")})):[{verse:hit.verse,text:String(hit.text??"")}];
}
function appendVerse(parent,verse,query){
 parent.append(make("sup","qs-verse-number",khmerNumber(verse.verse)),document.createTextNode(" "));
 appendHighlighted(parent,verse.text,query);
}
function hidePopup(){
 clearTimeout(popupTimer);clearTimeout(popupHide);
 if(popup)popup.hidden=true;
 popupAnchor=null;hoveringPopup=false;
}
function scheduleHide(){
 clearTimeout(popupTimer);clearTimeout(popupHide);
 popupHide=setTimeout(()=>{if(!hoveringPopup)hidePopup();},230);
}
function placePopup(){
 if(!popup||popup.hidden||!popupAnchor?.isConnected)return;
 const anchor=popupAnchor.getBoundingClientRect(),margin=8;
 if(root.hidden||overlayBlocked||anchor.bottom<0||anchor.top>innerHeight){hidePopup();return;}
 const width=Math.max(0,Math.min(760,innerWidth-2*margin));
 const below=innerHeight-anchor.bottom-6-margin,above=anchor.top-6-margin;
 const useAbove=below<Math.min(240,above);
 popup.style.width=width+"px";
 popup.style.maxHeight=Math.max(36,Math.min(340,useAbove?above:below))+"px";
 popup.style.left=Math.max(margin,Math.min(anchor.left,innerWidth-width-margin))+"px";
 const h=popup.getBoundingClientRect().height;
 popup.style.top=Math.max(margin,useAbove?anchor.top-h-6:anchor.bottom+6)+"px";
}
function showPopup(anchor,hit,query){
 if(!anchor.isConnected||root.hidden||overlayBlocked)return;
 popupAnchor=anchor;popup.replaceChildren(make("strong","qs-popup-ref",reference(hit)));
 for(const v of verseParts(hit)){const line=make("div","qs-popup-line");appendVerse(line,v,query);popup.append(line);}
 popup.hidden=false;popup.scrollTop=0;placePopup();
}
function queuePopup(anchor,hit,query){
 if(overlayBlocked||root.hidden)return;
 clearTimeout(popupTimer);clearTimeout(popupHide);
 popupTimer=setTimeout(()=>showPopup(anchor,hit,query),600);
}
function createVerseScroll(hit,query){
 const area=make("div","qs-scroll-area"),body=make("div","qs-scroll-text"),line=make("div","qs-verse-line");
 const track=make("div","qs-scroll-track"),thumb=make("div","qs-scroll-thumb");
 body.tabIndex=0;body.setAttribute("aria-label",reference(hit)+" "+t("Verse content, scroll horizontally","អត្ថបទព្រះគម្ពីរ"));
 verseParts(hit).forEach((v,i)=>{if(i)line.append(document.createTextNode("  "));appendVerse(line,v,query);});
 body.append(line);track.append(thumb);area.append(body,track);
 track.hidden=true;let activity,drag=null;
 const update=()=>{
  const range=body.scrollWidth-body.clientWidth,w=track.clientWidth||area.clientWidth;
  track.hidden=range<=1||w<=0;
  if(track.hidden)return;
  const tw=Math.min(w,Math.max(22,w*body.clientWidth/body.scrollWidth));
  thumb.style.width=tw+"px";thumb.style.left=(w-tw)*body.scrollLeft/range+"px";
 };
 const activate=()=>{area.classList.add("scrolling");clearTimeout(activity);activity=setTimeout(()=>area.classList.remove("scrolling"),850);};
 body.addEventListener("scroll",()=>{update();activate();},{passive:true});
 body.addEventListener("wheel",e=>{
  if(e.shiftKey&&Math.abs(e.deltaY)>Math.abs(e.deltaX)&&body.scrollWidth>body.clientWidth){e.preventDefault();body.scrollLeft+=e.deltaY*(e.deltaMode===1?16:e.deltaMode===2?body.clientWidth:1);activate();}
 },{passive:false});
 body.addEventListener("keydown",e=>{
  if(e.key==="Escape"){hidePopup();return;}
  if(e.key==="ArrowLeft"||e.key==="ArrowRight"||e.key==="Home"||e.key==="End"){
   e.preventDefault();hidePopup();
   body.scrollLeft=e.key==="Home"?0:e.key==="End"?body.scrollWidth:body.scrollLeft+(e.key==="ArrowLeft"?-48:48);
   activate();
  }
 });
 track.addEventListener("pointerdown",e=>{
  if(e.button!==0||track.hidden)return;e.preventDefault();hidePopup();activate();
  const rect=track.getBoundingClientRect(),range=body.scrollWidth-body.clientWidth,travel=rect.width-thumb.offsetWidth;
  if(range<=0||travel<=0)return;
  if(e.target!==thumb)body.scrollLeft=Math.max(0,Math.min(range,(e.clientX-rect.left-thumb.offsetWidth/2)*range/travel));
  drag={id:e.pointerId,x:e.clientX,left:body.scrollLeft,range,travel};track.setPointerCapture(e.pointerId);area.classList.add("dragging");
 });
 track.addEventListener("pointermove",e=>{if(drag&&e.pointerId===drag.id)body.scrollLeft=drag.left+(e.clientX-drag.x)*drag.range/drag.travel;});
 function stopDrag(){drag=null;area.classList.remove("dragging");activate();}
 track.addEventListener("pointerup",stopDrag);track.addEventListener("pointercancel",stopDrag);track.addEventListener("lostpointercapture",stopDrag);
 area.addEventListener("pointerenter",()=>queuePopup(area,hit,query));
 area.addEventListener("pointerleave",scheduleHide);
 body.addEventListener("focus",()=>queuePopup(area,hit,query));
 body.addEventListener("blur",scheduleHide);
 scrollControls.push(update);scrollObserver?.observe(body);scrollObserver?.observe(line);
 return area;
}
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
 hidePopup();scrollObserver?.disconnect();scrollControls=[];rows=items;results.replaceChildren();
 const query=mode==="content"?content.value.trim():"";
 for(const h of items){
  const row=make("div","qs-row");
  if(h.kind==="warning"||h.kind==="heading"){row.append(make("span","qs-text",h.text));results.append(row);continue;}
  if(h.kind==="choices"||h.kind==="book"){
   row.append(make("span","qs-text",h.text||h.name||""));
   const opts=h.kind==="choices"?(h.options||[]).map(x=>[x.name+" · "+x.en,x.name+(x.suffix?" "+x.suffix:"")]):(h.chapters||[]).map(ch=>[number(ch),h.id+" "+ch]);
   for(const [label,q] of opts){const b=make("button","qs-choice",label);b.onclick=()=>choose(q);row.append(b);}results.append(row);continue;
  }
  if(!h.id||!h.verse)continue;
  const text=make("div","qs-text"),ref=make("strong","qs-ref",reference(h));
  text.append(ref,createVerseScroll(h,query));row.append(text);
  const done=added.has(key(h));
  row.append(action(done?"added":"add",done?t("Added","បានបន្ថែម"):t("Add to Slide","បន្ថែមទៅស្លាយ"),()=>send(h,false),done||!!pending),action("copy",t("Copy","ចម្លង"),()=>copy(h)),action("show",t("Show Now","បង្ហាញឥឡូវ"),()=>send(h,true),!!pending));
  results.append(row);
 }
 more.hidden=mode!=="content"||page*80>=total;
 requestAnimationFrame(()=>scrollControls.forEach(update=>update()));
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
 #pssuper-inline-scripture.qs-blocked{visibility:hidden!important;pointer-events:none!important}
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
 #pssuper-inline-scripture .qs-text{flex:1;min-width:0;display:flex;gap:6px;align-items:baseline;line-height:1.8}
 #pssuper-inline-scripture .qs-ref{color:#1677dd;white-space:nowrap;flex:none;font-weight:700;line-height:1.8}
 #pssuper-inline-scripture .qs-scroll-area{position:relative;flex:1;min-width:0;padding-bottom:6px;line-height:1.8}
 #pssuper-inline-scripture .qs-scroll-text{display:block;overflow-x:auto;overflow-y:hidden;scrollbar-width:none;-ms-overflow-style:none;white-space:nowrap;line-height:inherit}
 #pssuper-inline-scripture .qs-scroll-text::-webkit-scrollbar{display:none;width:0;height:0}
 #pssuper-inline-scripture .qs-scroll-text:focus-visible{outline:1px solid #169bd5;outline-offset:-1px;border-radius:2px}
 #pssuper-inline-scripture .qs-verse-line{display:block;width:max-content;min-width:100%;white-space:pre;line-height:inherit}
 #pssuper-inline-scripture .qs-scroll-track{position:absolute;left:0;right:0;bottom:0;height:5px;opacity:0;background:transparent;transition:opacity .16s;pointer-events:none;touch-action:none}
 #pssuper-inline-scripture .qs-scroll-thumb{position:absolute;top:0;height:5px;background:#a5a9b0;border-radius:20px;cursor:grab;touch-action:none}
 #pssuper-inline-scripture .qs-scroll-area:hover .qs-scroll-track,#pssuper-inline-scripture .qs-scroll-area.scrolling .qs-scroll-track,#pssuper-inline-scripture .qs-scroll-area.dragging .qs-scroll-track{opacity:1;pointer-events:auto}
 #pssuper-inline-scripture .qs-scroll-area.dragging .qs-scroll-thumb{cursor:grabbing}
 #pssuper-inline-scripture .qs-verse-number,#pssuper-scripture-popup .qs-verse-number{font-family:"PSS UI Battambang",sans-serif;font-weight:700;color:#1677dd;font-size:75%;line-height:0;vertical-align:super}
 #pssuper-inline-scripture .qs-match,#pssuper-scripture-popup .qs-match{background:#ffeb00;color:#000;border-radius:1px;padding:0}
 #pssuper-inline-scripture .qs-results{overflow-y:auto;overflow-x:hidden;flex:1;min-height:0}
 #pssuper-scripture-popup{position:fixed;z-index:2147482000;box-sizing:border-box;overflow:auto;overscroll-behavior:contain;scrollbar-width:thin;scrollbar-color:#a5a9b0 transparent;border:1px solid #c5c7ce;border-radius:8px;background:#fff;color:#25252a;box-shadow:0 5px 20px #0002;padding:9px 12px;font:12px/1.9 "PSS UI Inter","PSS UI Battambang",system-ui,sans-serif;white-space:normal;overflow-wrap:anywhere}
 #pssuper-scripture-popup[hidden]{display:none!important}
 #pssuper-scripture-popup.dark{background:#26282d;color:#eee;border-color:#666}
 #pssuper-scripture-popup .qs-popup-ref{display:block;color:#1677dd;font-weight:700;margin-bottom:4px}
 #pssuper-scripture-popup .qs-popup-line{margin:2px 0}
 #pssuper-scripture-popup::-webkit-scrollbar-button{display:none;width:0;height:0}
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
 popup=make("div");popup.id="pssuper-scripture-popup";popup.hidden=true;popup.setAttribute("role","region");popup.setAttribute("aria-label","Full Bible passage");popup.tabIndex=0;
 popup.addEventListener("pointerenter",()=>{hoveringPopup=true;clearTimeout(popupHide);});
 popup.addEventListener("pointerleave",()=>{hoveringPopup=false;scheduleHide();});
 popup.addEventListener("keydown",e=>{if(e.key==="Escape")hidePopup();});
 popup.addEventListener("focusin",()=>{hoveringPopup=true;clearTimeout(popupHide);});
 popup.addEventListener("focusout",()=>{hoveringPopup=false;scheduleHide();});
 scrollObserver=typeof ResizeObserver==="function"?new ResizeObserver(()=>{scrollControls.forEach(update=>update());placePopup();}):null;
 results.addEventListener("scroll",()=>{if(popup&&!popup.hidden)hidePopup();},{passive:true});
 window.addEventListener("resize",()=>{scrollControls.forEach(update=>update());placePopup();});
 document.fonts?.ready.then(()=>scrollControls.forEach(update=>update()));
 root.append(top,status,results,more);document.body.append(root,popup);language();init();
}
window.tahoeInlineScripture=rect=>{
 if(!rect){if(root){root.hidden=true;setOverlayBlocked(false);}hidePopup();return;}
 if(!root)mount();root.hidden=false;
 const [x,y,w,h,dark,uid,blocked=false]=rect;root.classList.toggle("dark",dark);popup.classList.toggle("dark",dark);
 setOverlayBlocked(blocked);
 if(uid!==deckUid){deckUid=uid;added.clear();render(rows);}
 const css={left:x+"px",top:y+"px",width:w+"px",height:h+"px"};let moved=false;for(const [k,v] of Object.entries(css))if(root.style[k]!==v){root.style[k]=v;moved=true;}if(moved)placePopup();
};
window.addEventListener("message",e=>{
 if(e.origin!==origin||e.source!==window||!root)return;const d=e.data||{};
 if(d.type==="tahoe-scripture-plan"&&d.id===request&&mode==="address"){try{worker.postMessage({type:"address",id:d.id,plan:JSON.parse(d.plan)});}catch{note("Invalid Bible reference");}}
 if(d.type==="tahoe-scripture-result"&&pending?.id===d.id){if(!pending.show&&pending.uid===deckUid&&String(d.status).startsWith("Added "))added.add(key(pending.hit));pending=null;note(d.status);render(rows);}
});
})();

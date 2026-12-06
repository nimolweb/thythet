import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync,statSync} from 'node:fs';
import {TextDecoder} from 'node:util';
import path from 'node:path';

const files=execFileSync('git',['ls-files','-z'],{maxBuffer:32*1024*1024}).toString('utf8').split('\0').filter(Boolean);
const roots=[...new Set(files.filter(p=>p.includes('/')).map(p=>p.split('/')[0]))];
const oldTahoe=roots.filter(p=>/^tahoe(?:[1-8]|7[6-9]|8[0-3])?$/.test(p));
const otherVersions=roots.filter(p=>/^(?:chat\d+|kid(?:\d+)?(?:pro)?(?:-draft)?|posts\d*|prayinfo\d*|draft|debug|test)$/.test(p));
const drafts=files.filter(p=>!p.includes('/')&&/^(?:draft-|final|index[ _(-])/.test(p)&&p!=='index.html');
const retired=["tahoe1","tahoe2","tahoe3","tahoe4","tahoe5","tahoe6","tahoe7","tahoe8","tahoe76","draft--effect-flash fix","draft-audio+live","draft-index-update-equalizer","final work fix share count index","final-index-with-updateeffects-and share meta","index (1).html","index (2).html","index-fixed share count","index-postsermon-","index-update share preview","index-upgrade-cloud storage","index__beforeadd-upload-audio-feature","index_draft_update_effects","index_listentotheword","tahoe78","kid-draft","kid2pro-draft","tahoe77","tahoe79","tahoe80","tahoe81","tahoe82","tahoe","powerslidesuper/effect","powerslidesuper/grid","powerslidesuper/pdf","powerslidesuper/photo","powerslidesuper/vector","powerslidesuper/word","powerslidesuper/apps/allsong-next","powerslidesuper/apps/bible-next","powerslidesuper/apps/bible","powerslidesuper/apps/powerslide-next","powerslidesuper/apps/powerslide","powerslidesuper/index.html","powerslidesuper/sw.js","powerslidesuper/manifest.webmanifest","chat1","chat2","chat3","chat4","chat5","chat6","chat7","chat8","chat9","chat10","chat11","chat13","chat14","chat15","chat17","chat18","chat19","chat20","chat21","posts2","posts3","prayinfo3"];
const candidates=[...new Set([...oldTahoe,...otherVersions,...drafts,...retired])];
const refs=Object.fromEntries(candidates.map(p=>[p,[]]));
const services={'original-domain':/thythet\.com/i,'original-pages':/thythet\.github\.io/i,'original-repository':/\bthythet\/thythet\b/i,'original-super-releases':/\bthythet\/powerslidesuper\b/i,'firebase':/firebaseapp\.com|firebasedatabase\.app|firebasestorage\.app|firebaseio\.com|projectId\s*[:=]|firebaseConfig/i,'cloud-endpoints':/cloudfunctions\.net|supabase\.co|workers\.dev|amazonaws\.com|storage\.googleapis\.com/i,'credentials-config':/\b(?:apiKey|accessToken|clientSecret|privateKey|serviceAccount|secrets\.)\b/i};
const serviceRefs=Object.fromEntries(Object.keys(services).map(k=>[k,[]]));
const binary=/\.(?:wasm|part-[a-z]+|ttf|otf|woff2?|eot|png|jpe?g|gif|webp|avif|ico|icns|mp3|mp4|ogg|wav|flac|zip|pdf|dmg|exe|msi|gz|7z|bin)$/i;
const escaped=s=>s.replace(/[.*+?^$(){}|[\]\\]/g,'\\$&');
const patterns=candidates.map(c=>[c,new RegExp('(^|[^A-Za-z0-9_-])(?:'+[c,encodeURI(c),encodeURIComponent(c)].filter((x,i,a)=>a.indexOf(x)===i).map(escaped).join('|')+')(?=$|[^A-Za-z0-9_-])','i')]);
let scanned=0, knownBinary=0; const skipped=[],decoder=new TextDecoder('utf-8',{fatal:true});
for(const p of files){
  if(p.startsWith('.github/cleanup/')||p==='.github/workflows/cleanup-audit.yml')continue;
  if(binary.test(p)){knownBinary++;continue;}
  let s;
  try{const st=statSync(p);if(st.size>16*1024*1024){skipped.push({path:p,reason:'over 16 MiB'});continue;}const b=readFileSync(p);if(b.includes(0)){skipped.push({path:p,reason:'binary NUL'});continue;}s=decoder.decode(b);}catch{skipped.push({path:p,reason:'unreadable or non-UTF8'});continue;}
  scanned++;
  for(const [c,re] of patterns)if(p!==c&&!p.startsWith(c+'/')&&re.test(s))refs[c].push(p);
  for(const [k,re] of Object.entries(services))if(re.test(s))serviceRefs[k].push(p);
}
const report={tracked:files.length,scanned,knownBinary,skipped,candidates:refs,services:serviceRefs,limitations:'Text matches are review leads, not proof of runtime use or non-use. Dynamic paths, binary resources and external clients require separate testing.'};
writeFileSync('cleanup-audit.json',JSON.stringify(report,null,2));
console.log(JSON.stringify({tracked:report.tracked,scanned,knownBinary,skipped:skipped.length,candidates:Object.fromEntries(Object.entries(refs).map(([k,v])=>[k,{count:v.length,sample:v.slice(0,8)}])),services:Object.fromEntries(Object.entries(serviceRefs).map(([k,v])=>[k,{count:v.length,sample:v.slice(0,8)}]))},null,2));

// Distinguish literal path-shaped references from identifiers, metadata and prose.
// Report locations, not source text or secret values. Virtual desktop payload
// routes may also match and must be interpreted using the packaging source.
const pathReviewTargets=['tahoe','tahoe77','tahoe78','tahoe79','tahoe80','tahoe81','tahoe82','tahoe83'];
const pathReview=Object.fromEntries(pathReviewTargets.map(d=>[d,[]]));
const literalPatterns=pathReviewTargets.map(d=>[d,new RegExp('(?:^|[^A-Za-z0-9_-])'+escaped(d)+'(?:/|\\\\|%2[fF])','g')]);
for(const p of files){
  if(p.startsWith('.github/cleanup/')||p==='.github/workflows/cleanup-audit.yml'||binary.test(p))continue;
  let s;try{if(statSync(p).size>16*1024*1024)continue;const b=readFileSync(p);if(b.includes(0))continue;s=decoder.decode(b);}catch{continue;}
  const lines=s.split(/\r?\n/);
  for(const [d,re] of literalPatterns){
    if(p.startsWith(d+'/'))continue;
    const hits=[];
    for(let i=0;i<lines.length;i++){re.lastIndex=0;if(re.test(lines[i]))hits.push(i+1);}
    if(hits.length)pathReview[d].push({path:p,lines:hits});
  }
}
report.legacyLiteralPaths=pathReview;
report.legacyPathsOutsideOldTahoe=pathReview;
writeFileSync('cleanup-audit.json',JSON.stringify(report,null,2));
console.log('LEGACY_PATH_REVIEW '+JSON.stringify(report.legacyPathsOutsideOldTahoe));

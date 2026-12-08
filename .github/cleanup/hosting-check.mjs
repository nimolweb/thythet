import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync,existsSync,statSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
import assert from 'node:assert/strict';
import {TextDecoder} from 'node:util';
const tracked=execFileSync('git',['ls-files','-z'],{maxBuffer:32*1024*1024}).toString().split('\0').filter(Boolean);
const origin='http://127.0.0.1:4173', base='/thythet/';
const localURL=p=>new URL(base+p,origin);
const target=u=>{if(u.origin!==origin||!u.pathname.startsWith(base))return null;let p=decodeURIComponent(u.pathname.slice(base.length));if(!p||p.endsWith('/'))p+='index.html';return p;};
const present=u=>{const p=target(u);return p!==null&&(tracked.includes(p)||p==='powerslidesuper/index.html');};
const inventory=[],skipped=[],manifests=[],workers=[];
const decoder=new TextDecoder('utf8',{fatal:true});
let scanned=0;
for(const p of tracked){
 if(p.startsWith('.github/'))continue;
 let s;try{if(statSync(p).size>16*1024*1024){skipped.push({path:p,reason:'large'});continue;}let b=readFileSync(p);if(b.includes(0)){skipped.push({path:p,reason:'binary'});continue;}s=decoder.decode(b);}catch{skipped.push({path:p,reason:'not UTF-8'});continue;}
 scanned++;
 const old=[],root=[],references=[];
 const lines=s.split(/\r?\n/);
 for(let i=0;i<lines.length;i++){
  if(/(?:thythet\.com|thythet\.github\.io|thythet\.ct\.ws)/i.test(lines[i])){
   old.push(i+1);
   const line=lines[i];
   const category=/\b(?:fetch|importScripts|new URL|axios|XMLHttpRequest)\s*\(|\b(?:src|href|action|poster)\s*=|url\s*\(|\b(?:endpoint|baseURL|authDomain|databaseURL|redirect_uri|cors)\b/i.test(line)?'potential-runtime-dependency':/\b(?:copyright|attribution|license|author|credits?)\b/i.test(line)?'possible-attribution':/\.(?:md|txt)$/i.test(p)?'documentation-review':/\.(?:json|csv|xml|tsv)$/i.test(p)?'data-reference-review':'source-reference-review';
   references.push({line:i+1,category});
  }
  if(/(?:\b(?:src|href|action|poster)\s*=\s*["']\/(?!\/)|\b(?:fetch|new URL|importScripts)\s*\(\s*["']\/(?!\/)|url\(\s*["']?\/(?!\/)|["'](?:start_url|scope|id|src|url)["']\s*:\s*["']\/(?!\/))/i.test(lines[i]))root.push(i+1);
 }
 if(old.length||root.length)inventory.push({path:p,kind:/\.(?:md|txt)$/i.test(p)?'documentation':'source-or-data',oldDomainLines:old,rootRelativeCandidateLines:root,references});
 if(p.endsWith('.webmanifest')){
  const m=JSON.parse(s), url=localURL(p), start=new URL(m.start_url||'./',url), scope=new URL(m.scope||'./',url);
  const missing=[...(m.icons||[]),...(m.shortcuts||[]).flatMap(x=>x.icons||[])].map(x=>x.src).filter(x=>x&&!present(new URL(x,url)));
  const outOfScope=(m.shortcuts||[]).filter(x=>!new URL(x.url,url).pathname.startsWith(scope.pathname)).map(x=>x.name);
  manifests.push({path:p,start:start.pathname,scope:scope.pathname,missingIcons:missing,outOfScopeShortcuts:outOfScope});
  assert(start.pathname.startsWith(scope.pathname)&&scope.pathname.startsWith(base),p+' scope/start invalid');
  assert(present(start),p+' missing start URL');
  assert(!m.id,p+' should use resolved start URL as its identity');
 }
 if(/(?:^|\/)sw\.js$/.test(p)){
  const scope=localURL(p).href.replace(/sw\.js$/,'');
  const prefix='nimolweb-hosting-v1:'+scope+':', other='nimolweb-hosting-v1:'+origin+base+'other/:unit';
  const names=new Set([other,'legacy-unscoped']);
  const native={open:async n=>{names.add(n);return {};},delete:async n=>names.delete(n),keys:async()=>[...names],match:async(_r,o)=>names.has(o.cacheName)?o.cacheName:undefined};
  const handlers={};
  const self={registration:{scope},location:new URL(scope+'sw.js'),caches:native,addEventListener:(type,fn)=>{handlers[type]=fn;}};
  const context={self,location:self.location,URL,console:{warn(){},log(){}},importScripts(){throw Error('External scripts blocked in VM');},fetch(){throw Error('Network disabled in VM');}};
  const result=runInNewContext(s+'\n;(async()=>{await caches.open("unit");const k=await caches.keys();const hit=await caches.match("mock");await caches.delete("unit");return {k,hit,precache:[typeof CORE!=="undefined"&&Array.isArray(CORE)?CORE:[],typeof SHELL!=="undefined"&&Array.isArray(SHELL)?SHELL:[],typeof FILES!=="undefined"&&Array.isArray(FILES)?FILES:[]].flat()};})()',context,{filename:p});
  const out=await result;
  assert.deepEqual(Array.from(out.k),['unit'],p+' cross-app cache keys');
  assert.equal(out.hit,prefix+'unit',p+' cross-app cache match');
  assert(names.has(other)&&names.has('legacy-unscoped')&&!names.has(prefix+'unit'),p+' unsafe cache deletion');
  let intercepted=false;
  handlers.fetch({request:{url:origin+'/unrelated-probe/index.html',method:'GET',mode:'navigate'},respondWith(){intercepted=true;}});
  assert(!intercepted,p+' intercepted unrelated same-origin route');
  workers.push({path:p,namespace:prefix,missingPrecache:out.precache.filter(x=>typeof x==='string'&&!present(new URL(x,scope)))});
 }
}
assert(!tracked.some(p=>/(^|\/)CNAME$/.test(p)),'Inherited CNAME must not exist');
assert.equal(workers.length,24,'Expected 24 service workers');
assert.equal(manifests.length,24,'Expected 24 manifests');
const report={scanned,skipped,manifests,workers,inventory,limitations:'Heuristic classifications are review candidates, not proof of runtime use or human approval. Binary/large files skipped. Worker cache behavior exercised with mock CacheStorage and no network.'};
writeFileSync('hosting-inventory.json',JSON.stringify(report,null,2));
console.log('HOSTING_REFERENCE_CLASSIFICATION '+JSON.stringify(inventory.filter(x=>x.oldDomainLines.length).map(x=>({path:x.path,categories:[...new Set(x.references.map(r=>r.category))],count:x.references.length}))));
console.log('HOSTING_INVENTORY '+JSON.stringify({scanned,skipped:skipped.length,workerScopes:workers.length,manifests:manifests.length,oldDomainFiles:inventory.filter(x=>x.oldDomainLines.length).length,rootRelativeFiles:inventory.filter(x=>x.rootRelativeCandidateLines.length).length,missingIcons:manifests.filter(x=>x.missingIcons.length),missingPrecache:workers.filter(x=>x.missingPrecache.length),outOfScopeShortcuts:manifests.filter(x=>x.outOfScopeShortcuts.length)}));

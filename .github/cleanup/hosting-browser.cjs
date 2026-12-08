// Run only inside a network namespace with loopback enabled and no external interface.
const fs=require('node:fs'), http=require('node:http'), path=require('node:path'), assert=require('node:assert/strict'), {execFileSync}=require('node:child_process');
const {chromium}=require('playwright');
const root=process.cwd(), base='/thythet/', origin='http://127.0.0.1:4173';
const interfaces=require('node:os').networkInterfaces();
assert(Object.entries(interfaces).every(([name,values])=>name==='lo'||values.every(v=>v.internal)),'External interfaces present; refusing browser test');
const tracked=new Set(execFileSync('git',['ls-files','-z'],{maxBuffer:32*1024*1024}).toString().split('\0').filter(Boolean));
const mime={'.html':'text/html; charset=utf-8','.js':'text/javascript','.mjs':'text/javascript','.css':'text/css','.json':'application/json','.webmanifest':'application/manifest+json','.wasm':'application/wasm','.svg':'image/svg+xml','.png':'image/png','.woff':'font/woff','.woff2':'font/woff2','.ttf':'font/ttf','.jpg':'image/jpeg','.mp3':'audio/mpeg'};
const server=http.createServer((req,res)=>{
 try{
  const u=new URL(req.url,origin);
  if(!u.pathname.startsWith(base)){res.writeHead(404);return res.end();}
  let name=decodeURIComponent(u.pathname.slice(base.length));
  if(name.endsWith('/__hosting_probe.html')){res.writeHead(200,{'Content-Type':'text/html'});return res.end('<!doctype html><title>Local offline probe</title>');}
  if(!name||name.endsWith('/'))name+='index.html';
  if(name==='powerslidesuper/index.html'){let html=fs.readFileSync('powerslidesuper-web.html','utf8').replace(/^---[\s\S]*?---\r?\n/,'');res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'});return res.end(html);}
  if(!tracked.has(name)||name.startsWith('.github/')||name.startsWith('powerslidesuper/')||name.startsWith('tahoe83/')){res.writeHead(404);return res.end();}
  const file=path.resolve(root,name);if(!file.startsWith(root+path.sep)||!fs.statSync(file).isFile()){res.writeHead(404);return res.end();}
  res.writeHead(200,{'Content-Type':mime[path.extname(file)]||'application/octet-stream','Cache-Control':'no-cache'});fs.createReadStream(file).pipe(res);
 }catch{res.writeHead(404);res.end();}
});
const report={routes:[],browserPages:[],blockedOrigins:[],missingLocal:[],offline:[],limitations:'Static project-base server, not a full Jekyll production build. All external network blocked; cloud features and CDN-dependent code cannot be validated here.'};
const blocked=new Set(),missing=new Set();
(async()=>{
 let browser;
 try{
  await new Promise((resolve,reject)=>server.listen(4173,'127.0.0.1',resolve).on('error',reject));
  const roots=[...tracked].filter(p=>/^[^/]+\/index\.html$/.test(p)&&!p.startsWith('tahoe83/')).map(p=>p.replace(/index\.html$/,''));
  const routes=[...new Set(['',...roots,'powerslidesuper/','bibleapp/web/','tahoe84/apps/bible/','tahoe84/apps/powerslide/','tahoe84/apps/deckcraft-web/','tahoe84/effect/','tahoe84/word/','tahoe84/grid/','tahoe84/pdf/','tahoe84/photo/','tahoe84/vector/','assets/Krasar.woff','assets/fonts/Krasar.woff','assets/audio/playlist.json'])];
  for(const route of routes){const r=await fetch(origin+base+route);report.routes.push({route,status:r.status});await r.body?.cancel();}
  browser=await chromium.launch({headless:true,args:['--no-sandbox','--disable-background-networking']});
  const ctx=await browser.newContext({serviceWorkers:'block'});
  await ctx.route('**/*',route=>{const u=new URL(route.request().url());if(u.origin===origin)return route.continue();if(u.protocol==='http:'||u.protocol==='https:')blocked.add(u.origin);return route.abort();});
  ctx.on('response',r=>{const u=new URL(r.url());if(u.origin===origin&&r.status()>=400)missing.add(u.pathname);});
  for(const route of ['','tahoe84/','powerslidesuper/','bibleapp/','bible/','chat22/','kid3pro/','posts/','prayinfo2/','qt/','listen/','word/','Allsong/']){
   const page=await ctx.newPage();
   try{const r=await page.goto(origin+base+route,{waitUntil:'domcontentloaded',timeout:20000});await page.waitForTimeout(500);report.browserPages.push({route,status:r?.status(),finalPath:new URL(page.url()).pathname,title:await page.title()});}catch(e){report.browserPages.push({route,error:String(e.message).split('\n')[0]});}finally{await page.close();}
  }
  await ctx.close();
  const apps=[...tracked].filter(p=>/(^|\/)sw\.js$/.test(p)&&!p.startsWith('powerslidesuper/')&&!p.startsWith('tahoe83/')).map(p=>p.replace(/sw\.js$/,''));
  for(const app of apps){
   const c=await browser.newContext({serviceWorkers:'allow'}),p=await c.newPage();
   try{
    await p.goto(origin+base+app+'__hosting_probe.html');
    await p.evaluate(async()=>{await navigator.serviceWorker.register('./sw.js',{scope:'./'});});
    await p.waitForFunction(()=>!!navigator.serviceWorker.controller,{},{timeout:90000});
    const online=await p.evaluate(async()=>{const r=await fetch('./index.html');return r.ok;});
    assert(online,'Online shell unavailable');
    await c.setOffline(true);
    const r=await p.goto(origin+base+app+'index.html',{waitUntil:'domcontentloaded',timeout:30000});
    assert(r&&r.ok(),'Offline navigation failed');
    report.offline.push({app,passed:true});
   }catch(e){report.offline.push({app,passed:false,error:String(e.message).split('\n')[0]});}finally{await c.close();}
  }
 }finally{
  report.blockedOrigins=[...blocked].sort();report.missingLocal=[...missing].sort();
  fs.writeFileSync('hosting-browser-report.json',JSON.stringify(report,null,2));
  console.log('HOSTING_BROWSER '+JSON.stringify(report));
  await browser?.close();server.close();
 }
 assert(report.routes.every(x=>x.status===200),'Missing local entry route(s)');
 assert(report.browserPages.every(x=>!x.error&&x.status===200&&x.finalPath.startsWith(base)),'Browser route failure');
 assert(report.missingLocal.length===0,'Missing local browser assets: '+report.missingLocal.join(', '));
 assert(report.offline.length>0&&report.offline.every(x=>x.passed),'Offline shell test failed');
})().catch(e=>{console.error(e);process.exitCode=1;});

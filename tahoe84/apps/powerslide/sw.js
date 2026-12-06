// Independent hosting: scope every CacheStorage operation to this registration.
// Do not read or delete caches belonging to other applications on this origin.
const hostingCachePrefix = 'nimolweb-hosting-v1:' + self.registration.scope + ':';
const nativeCacheStorage = self.caches;
const caches = {
  open: name => nativeCacheStorage.open(hostingCachePrefix + name),
  delete: name => nativeCacheStorage.delete(hostingCachePrefix + name),
  keys: async () => (await nativeCacheStorage.keys()).filter(k => k.startsWith(hostingCachePrefix)).map(k => k.slice(hostingCachePrefix.length)),
  match: async (request, options = {}) => {
    const {cacheName, ...query} = options;
    const names = cacheName === undefined ? await caches.keys() : [cacheName];
    for (const name of names) {
      const hit = await nativeCacheStorage.match(request, {...query, cacheName: hostingCachePrefix + name});
      if (hit) return hit;
    }
  }
};
const hostingScopePath = new URL(self.registration.scope).pathname;
const APP='tahoe83-powerslide-app-v1',BIBLE='tahoe83-shared-bible-v1',RUNTIME='tahoe83-powerslide-runtime-v1';
const DATA=new URL('../../data/',self.location.href).href;
const ASSETS=new URL('../../assets/',self.location.href).href;
const SHELL=[
  './','index.html','powerslide.js?v=46','powerslide.css?v=46','manifest.webmanifest',
  ASSETS+'icon-192.png',ASSETS+'icon-512.png',ASSETS+'powerslide-icon.svg',
  ASSETS+'fonts/fonts.json',
  DATA+'manifest.json'
];
self.addEventListener('install',e=>e.waitUntil(
  caches.open(APP).then(c=>c.addAll(SHELL)).then(()=>self.skipWaiting())
));
self.addEventListener('activate',e=>e.waitUntil(
  caches.keys().then(keys=>Promise.all(keys.filter(k=>
    (/^tahoe83-powerslide-/.test(k)&&![APP,BIBLE,RUNTIME].includes(k))
  ).map(k=>caches.delete(k)))).then(()=>self.clients.claim())
));
async function cacheFirst(req,name){
  const c=await caches.open(name),hit=await c.match(req);
  if(hit)return hit;
  const r=await fetch(req);
  if(r.ok||r.type==='opaque')c.put(req,r.clone());
  return r
}
async function stale(req,name){
  const c=await caches.open(name),hit=await c.match(req);
  const net=fetch(req).then(r=>{if(r.ok||r.type==='opaque')c.put(req,r.clone());return r}).catch(()=>null);
  return hit||await net||Response.error()
}
self.addEventListener('fetch',e=>{
  const hostingRequest = e.request, hostingURL = new URL(hostingRequest.url);
  if (hostingURL.origin === self.location.origin && !(hostingURL.pathname.startsWith(hostingScopePath) || (hostingRequest.mode !== 'navigate' && ['../../assets/', '../../data/'].some(p => hostingURL.pathname.startsWith(new URL(p,self.registration.scope).pathname))))) return;

  if(e.request.method!=='GET')return;
  const u=new URL(e.request.url);
  if(u.origin===location.origin){
    if(u.pathname.includes('/data/books/'))return e.respondWith(cacheFirst(e.request,BIBLE));
    return e.respondWith(stale(e.request,APP))
  }
  if(['fonts.googleapis.com','fonts.gstatic.com','www.gstatic.com','cdn.jsdelivr.net'].includes(u.hostname))
    e.respondWith(cacheFirst(e.request,RUNTIME))
});

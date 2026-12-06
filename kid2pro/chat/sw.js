// Independent hosting: scope every CacheStorage operation to this registration.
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
const CACHE='kid2pro-thechat-v2.1.68';
const CORE=['./','./index.html','./manifest.webmanifest','./icons/icon-192.png','./icons/icon-512.png','./icons/icon-maskable-512.png','./icons/apple-touch-icon.png'];
self.addEventListener('install',event=>{event.waitUntil(caches.open(CACHE).then(c=>c.addAll(CORE)).catch(()=>{}).then(()=>self.skipWaiting()))});
self.addEventListener('activate',event=>{event.waitUntil(caches.keys().then(keys=>Promise.all(keys.filter(k=>k.startsWith('kid2pro-thechat-v')&&k!==CACHE).map(k=>caches.delete(k)))).then(()=>self.clients.claim()))});
self.addEventListener('fetch',event=>{
  const hostingRequest = event.request, hostingURL = new URL(hostingRequest.url);
  if (hostingURL.origin === self.location.origin && !hostingURL.pathname.startsWith(hostingScopePath)) return;

  const req=event.request;if(req.method!=='GET')return;const url=new URL(req.url);if(url.origin!==self.location.origin)return;
  if(req.mode==='navigate'){
    event.respondWith(fetch(req).then(res=>{const copy=res.clone();caches.open(CACHE).then(c=>c.put('./index.html',copy)).catch(()=>{});return res}).catch(()=>caches.open(CACHE).then(cache=>cache.match('./index.html'))));return;
  }
  event.respondWith(caches.open(CACHE).then(cache=>cache.match(req)).then(cached=>cached||fetch(req).then(res=>{if(res.ok){const copy=res.clone();caches.open(CACHE).then(c=>c.put(req,copy)).catch(()=>{})}return res})));
});
self.addEventListener('push',event=>{
  let data={};try{data=event.data?.json?.()||{}}catch{data={body:event.data?.text?.()||''}}
  const title=data.title||data.notification?.title||'thechat';const body=data.body||data.notification?.body||'You have a new notification.';
  event.waitUntil(self.registration.showNotification(title,{body,icon:'./icons/icon-192.png',badge:'./icons/icon-192.png',tag:data.tag||'thechat-push',data:{url:data.url||data.data?.url||'./index.html'},renotify:true}));
});
self.addEventListener('notificationclick',event=>{
  event.notification.close();const target=new URL(event.notification.data?.url||'./index.html',self.location.href).href;
  event.waitUntil(clients.matchAll({type:'window',includeUncontrolled:true}).then(list=>{for(const client of list){if('focus'in client){client.navigate?.(target);return client.focus()}}return clients.openWindow?clients.openWindow(target):undefined}));
});

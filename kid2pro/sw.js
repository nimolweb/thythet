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
/* Love Kid Pro PWA app shell. Never cache Firebase responses or student data. */
const CACHE="lovekid-2pro-shell-v28";
const SHELL=[
  "./","./index.html","./dashboard.html",
  "./themes.css","./effects.css","./theme-switcher.js","./effect-switcher.js",
  "./pwa-install.js","./app-info-launcher.js","./app-info.html",
  "./manifest.webmanifest","./icons/icon-192.png","./icons/icon-512.png",
  "./assets/img/siteicon.png","./vendor/remixicon/remixicon.css",
  "./vendor/remixicon/remixicon.woff2","./fonts/Krasar-Regular.woff"
];
const STATIC=new Set(SHELL.map(path=>new URL(path,self.registration.scope).pathname));
self.addEventListener("install",event=>{
  event.waitUntil(caches.open(CACHE).then(cache=>cache.addAll(SHELL))
    .then(()=>self.skipWaiting()));
});
self.addEventListener("activate",event=>{
  event.waitUntil(caches.keys().then(keys=>Promise.all(
    keys.filter(key=>key.startsWith("lovekid-2pro-shell-")&&key!==CACHE).map(key=>caches.delete(key))
  )).then(()=>self.clients.claim()));
});
self.addEventListener("fetch",event=>{
  const hostingRequest = event.request, hostingURL = new URL(hostingRequest.url);
  if (hostingURL.origin === self.location.origin && !(hostingURL.pathname.startsWith(hostingScopePath))) return;

  const request=event.request;
  if(request.method!=="GET")return;
  const url=new URL(request.url);
  if(url.origin!==self.location.origin || !url.pathname.startsWith(new URL(self.registration.scope).pathname))return;
  if(request.mode==="navigate"){
    event.respondWith(fetch(request).catch(async()=>
      (await caches.open(CACHE).then(cache=>cache.match(request,{ignoreSearch:true})))||
      (await caches.open(CACHE).then(cache=>cache.match("./index.html")))));
    return;
  }
  // Only public, explicitly listed app-shell files are cached. The Firebase
  // database, Cloudinary images, photo uploads and other live data remain online.
  if(!STATIC.has(url.pathname))return;
  event.respondWith(caches.open(CACHE).then(cache=>cache.match(request,{ignoreSearch:true})).then(hit=>
    hit||fetch(request)));
});

'use strict';
const fs = require('node:fs');
const path = require('node:path');
const tahoe = path.resolve(__dirname, '..', '..');
const output = path.resolve(__dirname, '..', 'payload', 'tahoe80');
const src = (relative) => path.join(tahoe, relative);
const dst = (relative) => path.join(output, relative);
function copy(relative) {
  if (!fs.existsSync(src(relative))) throw new Error('Missing Tahoe80 asset: ' + relative);
  fs.mkdirSync(path.dirname(dst(relative)), { recursive: true });
  fs.cpSync(src(relative), dst(relative), { recursive: true, force: true });
}
fs.rmSync(output, { recursive: true, force: true });
[
  'apps/deckcraft-web',
  'assets/fonts',
  'assets/js/powerslidepro-present-v1.js',
  'assets/js/powerslidepro-live-v1.js',
  'assets/powerslidepro-audience.html',
  'assets/powerslidepro-presenter.html',
  'assets/powerslidepro-logo.png',
  'data/books'
].forEach(copy);
fs.copyFileSync(path.join(tahoe, 'powerslidepro-desktop', 'shell.html'), dst('index.html'));
fs.mkdirSync(dst('brand'),{recursive:true});
fs.copyFileSync(path.join(__dirname,'..','build','icon.png'),dst('brand/icon.png'));
const books = fs.readdirSync(dst('data/books')).filter((f) => f.endsWith('.json'));
const web = fs.readdirSync(dst('apps/deckcraft-web'));
const khmer = fs.readdirSync(dst('assets/fonts/khmer-os')).filter((f) => f.endsWith('.ttf'));
if (books.length !== 66) throw new Error('Expected 66 Bible books, got ' + books.length);
if (khmer.length < 40) throw new Error('Expected 40 Khmer OS fonts, got ' + khmer.length);
if (!web.some((f) => f.endsWith('_bg.wasm')) || !web.some((f) => f.endsWith('.js')))
  throw new Error('PowerSlidePro WebAssembly runtime is missing');
const html = fs.readFileSync(dst('apps/deckcraft-web/index.html'), 'utf8');
for (const script of html.matchAll(/['"]\.\/([^'" ]+\.js)['"]/g)) {
  if (!fs.existsSync(dst('apps/deckcraft-web/' + script[1])))
    throw new Error('Referenced module missing: ' + script[1]);
}
console.log('Offline bundle ready: WASM, ' + books.length + ' Bible books, ' +
  khmer.length + ' Khmer OS fonts.');

// Stage the Bible reader without duplicating the 66 shared Scripture files.
const bibleSrc=path.join(tahoe,'bibleapp-web');
const bibleDst=path.resolve(__dirname,'..','payload','bibleapp');
fs.rmSync(bibleDst,{recursive:true,force:true});
fs.cpSync(bibleSrc,bibleDst,{recursive:true});
for(const name of ['inter-latin-400-normal.woff2','inter-latin-600-normal.woff2','inter-latin-700-normal.woff2','OFL.txt']){const f=path.join(bibleDst,'assets/fonts/inter',name);if(!fs.existsSync(f)||fs.statSync(f).size<100)throw Error('Missing bundled Inter asset: '+name);}
if(fs.existsSync(path.join(bibleDst,'data','books')))throw Error('Duplicate Bible books');
const manifest=JSON.parse(fs.readFileSync(path.join(bibleDst,'data','manifest.json'),'utf8'));
if(manifest.books.length!==66||manifest.books.some(b=>!fs.existsSync(dst('data/books/'+b.id+'.json'))))throw Error('Bible manifest mismatch');
// Inline search uses the same local index and manifest on the editor origin.
fs.mkdirSync(dst('scripture/data'), {recursive:true});
fs.copyFileSync(path.join(bibleSrc,'scripture-worker.js'),dst('scripture/scripture-worker.js'));
fs.copyFileSync(path.join(bibleSrc,'data','manifest.json'),dst('scripture/data/manifest.json'));
fs.mkdirSync(dst('scripture/assets/fonts/inter'),{recursive:true});
for(const name of ['inter-latin-400-normal.woff2','inter-latin-600-normal.woff2','inter-latin-700-normal.woff2','OFL.txt'])fs.copyFileSync(path.join(bibleSrc,'assets/fonts/inter',name),dst('scripture/assets/fonts/inter/'+name));
console.log('BibleApp staged with shared Scripture data.');

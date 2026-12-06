import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
const read=p=>readFileSync(p,'utf8');
for(const root of ['bibleapp/web','powerslidesuper/bibleapp-web']){
 const sandbox={window:{}};runInNewContext(read(root+'/firebase-config.js'),sandbox);
 assert(Object.values(sandbox.window.BIBLEAPP_FIREBASE_CONFIG).every(v=>v===''),'Bible cloud must stay disconnected until fork config is provisioned');
 const software=read(root+'/software.js');assert(software.includes('REPO="thythetopen-nimol/thythet"')&&!software.includes('44714193559'));
}
for(const root of ['tahoe83','tahoe84','powerslidesuper']){
 const p=root+'/powerslidepro-desktop/',channel=root==='powerslidesuper'?'powerslidesuper-updates':'powerslidepro-updates';
 const feed='https://github.com/thythetopen-nimol/thythet/releases/download/'+channel+'/';
 assert.deepEqual(JSON.parse(read(p+'package.json')).build.publish,[{provider:'generic',url:feed}]);
 const updater=read(p+'updater.cjs');assert(updater.includes(feed)&&updater.includes('const RELEASE_CHANNEL_READY = false'));
}
const downloads=read('tahoe84/assets/js/powerslidepro-downloads.js');
assert(downloads.includes('thythetopen-nimol/thythet')&&!/github\.com\/thythet\/|api\.github\.com\/repos\/thythet\//.test(downloads));
assert(downloads.includes('bibleVerify.hidden=true')&&downloads.includes('superVerify.hidden=true'));
console.log('Independent release destinations and offline Bible configuration verified.');

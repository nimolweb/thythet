// Static service inventory: no network, no config values except public Firebase project IDs.
import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync,statSync} from 'node:fs';
import {TextDecoder} from 'node:util';
const files=execFileSync('git',['ls-files','-z'],{maxBuffer:32*1024*1024}).toString('utf8').split('\0').filter(Boolean);
const decoder=new TextDecoder('utf-8',{fatal:true});
const patterns={
 firebase:/firebase(?:app|io|storage|database|auth|functions|firestore)|firebasedatabase\.app|initializeApp\s*\(|\b(?:firebaseConfig|databaseURL|projectId)\s*[:=]/i,
 auth:/firebase-auth|GoogleAuthProvider|signInWithPopup|onAuthStateChanged|getAuth\s*\(/i,
 realtimeDatabase:/firebase-database|firebasedatabase\.app|firebaseio\.com|getDatabase\s*\(|databaseURL\s*:/i,
 firestore:/firebase-firestore|getFirestore\s*\(/i,
 storage:/firebase-storage|firebasestorage\.app|getStorage\s*\(|storageBucket\s*:/i,
 cloudinary:/cloudinary|upload[_-]?preset|api\.cloudinary\.com/i,
 otherCloud:/cloudfunctions\.net|workers\.dev|supabase\.co|storage\.googleapis\.com|amazonaws\.com/i,
 originalDomain:/thythet\.com|thythet\.github\.io/i,
 credentialLike:/\b(?:api[_-]?secret|private[_-]?key|serviceAccount|clientSecret|accessToken|apiKey)\b/i
};
const rows=[],skipped=[],binary=/\.(?:wasm|part-[a-z]+|ttf|otf|woff2?|eot|png|jpe?g|gif|webp|avif|ico|icns|mp3|mp4|ogg|wav|flac|zip|pdf|dmg|exe|msi|gz|7z|bin)$/i;
const byRoot={},projects={};let scanned=0;
for(const p of files){
 if(p.startsWith('.github/')||binary.test(p))continue;
 let s;try{if(statSync(p).size>16*1024*1024){skipped.push({path:p,reason:'large'});continue;}const b=readFileSync(p);if(b.includes(0)){skipped.push({path:p,reason:'binary'});continue;}s=decoder.decode(b);}catch{skipped.push({path:p,reason:'unreadable'});continue;}
 scanned++;
 const tags=Object.keys(patterns).filter(k=>patterns[k].test(s));
 if(!tags.length)continue;
 const lines=s.split(/\r?\n/),positions=Object.fromEntries(tags.map(k=>[k,lines.map((l,i)=>patterns[k].test(l)?i+1:0).filter(Boolean)]));
 const ids=[...new Set([...s.matchAll(/(?:\bprojectId|["']projectId["'])\s*:\s*["']([a-z0-9-]{3,100})["']/gi)].map(m=>m[1]))];
 const root=p.includes('/')?p.split('/')[0]:'(root)';
 const kind=/\.(?:md|txt)$/i.test(p)?'documentation':'source-or-data';
 rows.push({path:p,kind,tags,positions,publicFirebaseProjectIds:ids});
 const bucket=byRoot[root]??={};for(const k of tags)bucket[k]=(bucket[k]??0)+1;
 for(const id of ids){const x=projects[id]??={roots:[],files:0};if(!x.roots.includes(root))x.roots.push(root);x.files++;}
}
const totals=Object.fromEntries(Object.keys(patterns).map(k=>[k,rows.filter(r=>r.tags.includes(k)).length]));
const report={scanned,skipped,totals,byRoot,publicFirebaseProjects:projects,files:rows,limitations:'Static matches include documentation, inactive code and false positives. Dynamic config, binary resources, actual permissions and server-side rules are not verified. No credentials or source snippets included.'};
writeFileSync('service-audit.json',JSON.stringify(report,null,2));
console.log('SERVICE_AUDIT '+JSON.stringify({scanned,skipped:skipped.length,totals,byRoot,publicFirebaseProjects:projects}));

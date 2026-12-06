/* Tahoe82: Get Software library, verified GitHub release links only. */
(()=>{
'use strict';
const VERSIONS=['0.1.21','0.1.20','0.1.19','0.1.18','0.1.17'];
const ENDPOINT='https://api.github.com/repos/thythetopen-nimol/thythet/releases/tags/powerslidepro-desktop-v';
const btn=document.createElement('button');
btn.id='pspro-desktop-get';btn.type='button';btn.setAttribute('aria-haspopup','dialog');
btn.setAttribute('aria-label','Get Software');
btn.innerHTML='<span class="software-platform-icons" aria-hidden="true"><i class="ri-apple-fill"></i><i class="ri-windows-fill"></i></span><span>Get Software</span>';
const style=document.createElement('style');
style.textContent="#pspro-desktop-get,#pspro-download-backdrop{font-family:Inter,-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif}\n#pspro-desktop-get{position:fixed;z-index:9;bottom:max(22px,env(safe-area-inset-bottom));right:18px;display:flex;align-items:center;gap:9px;padding:9px 14px;min-height:37px;border:1.5px solid #abcfff;border-radius:11px;background:#e5f0ff;color:#076be2;font-size:12px;font-weight:680;box-shadow:0 3px 12px #1f6ac916;cursor:pointer;transition:background .16s,border-color .16s,box-shadow .16s,transform .16s}\n#pspro-desktop-get:hover{background:#d7e9ff;border-color:#87b8fc;box-shadow:0 4px 16px #126ee32a;transform:translateY(-1px)}\n#pspro-desktop-get:active{background:#c5dfff;transform:translateY(0)}\n#pspro-desktop-get:focus-visible,#pspro-download-box button:focus-visible,#pspro-download-box a:focus-visible{outline:3px solid #80b6ff;outline-offset:2px}\n#pspro-desktop-get .software-platform-icons{display:inline-flex;align-items:center;gap:5px;font-size:16px;line-height:1}\n#pspro-download-backdrop{position:fixed;inset:0;z-index:2147483600;display:grid;place-items:center;padding:14px;background:rgba(26,32,44,.34);backdrop-filter:blur(9px);-webkit-backdrop-filter:blur(9px)}\n#pspro-download-box{position:relative;box-sizing:border-box;width:min(472px,100%);max-height:min(590px,calc(100dvh - 28px));overflow-y:auto;padding:22px;border:1px solid rgba(255,255,255,.94);border-radius:20px;background:rgba(249,251,254,.98);color:#242a35;box-shadow:0 26px 80px rgba(16,29,51,.25),0 3px 14px rgba(14,39,77,.09);font-size:12px;line-height:1.5}\n#pspro-download-box *{box-sizing:border-box}\n#pspro-download-box .sw-head{display:flex;align-items:center;gap:10px;padding-right:27px;margin-bottom:15px}\n#pspro-download-box .sw-head-icon{width:32px;height:32px;display:grid;place-items:center;border-radius:10px;border:1px solid #d4e2fb;background:#e8f2ff;color:#0873eb;font-size:17px}\n#pspro-download-box h2{font-size:16px;line-height:1.2;font-weight:750;letter-spacing:-.3px;margin:0}\n#pspro-download-box .sw-overline{color:#7a869a;font-size:10px;letter-spacing:.3px}\n#pspro-download-box #pspro-dl-close{position:absolute;right:15px;top:15px;display:grid;place-items:center;border:0;width:27px;height:27px;border-radius:9px;background:#ebeff5;color:#697688;font-size:18px;cursor:pointer}\n#pspro-download-box #pspro-dl-close:hover{background:#dde7f2;color:#1e293b}\n#pspro-download-box .sw-app{display:flex;align-items:center;gap:11px;margin:0 0 7px;padding:10px;border:1px solid #e3e9f1;border-radius:13px;background:#fff}\n#pspro-download-box .sw-logo{width:45px;height:45px;object-fit:contain;flex:none}\n#pspro-download-box .sw-app-title{font-size:13px;font-weight:750;letter-spacing:-.1px}\n#pspro-download-box .sw-app-sub{font-size:10.5px;color:#778297}\n#pspro-download-box .sw-beta{margin-left:auto;align-self:flex-start;white-space:nowrap;border:1px solid #e0e9f6;background:#f0f6ff;color:#5486c6;border-radius:7px;padding:2px 6px;font-size:9px;font-weight:680}\n#pspro-download-box .sw-platform-heading{padding:9px 1px 4px;color:#7b889b;text-transform:uppercase;letter-spacing:.7px;font-size:10px;font-weight:700}\n#pspro-download-box .sw-platform{display:flex;align-items:center;gap:10px;padding:9px 1px;min-height:53px;border-bottom:1px solid #e8ebef}\n#pspro-download-box .sw-platform-icon{display:grid;place-items:center;flex:none;width:31px;height:31px;border-radius:9px;background:#f1f4f8;color:#343d4c;font-size:17px}\n#pspro-download-box .sw-platform-label{min-width:0;flex:1}\n#pspro-download-box .sw-platform-label strong{display:block;font-size:11.8px;font-weight:690;color:#202b39}\n#pspro-download-box .sw-platform-label small{display:block;margin-top:1px;color:#8a95a4;font-size:10px}\n#pspro-download-box .sw-download{display:inline-flex;align-items:center;gap:6px;white-space:nowrap;padding:7px 11px;border:1.5px solid #add0ff;border-radius:9px;background:#e5f0ff;color:#0a71eb;text-decoration:none;font-size:11px;font-weight:700;transition:background .16s,border-color .16s,transform .16s}\n#pspro-download-box .sw-download:hover{background:#d5e7ff;border-color:#8fbdff;transform:translateY(-1px)}\n#pspro-download-box .sw-status{color:#98a1ad;font-size:10.5px;white-space:nowrap}\n#pspro-download-box .sw-footer{margin-top:12px;padding-top:10px;border-top:1px solid #e6ebf1}\n#pspro-download-box .sw-footer p{margin:0 0 7px;color:#7b8798;font-size:10.5px}\n#pspro-download-box .sw-footer a{color:#3679d6;text-decoration:none;font-size:10.5px;font-weight:600}\n#pspro-download-box .sw-footer a:hover{text-decoration:underline}\n#pspro-download-box .sw-links{display:flex;align-items:center;gap:15px;flex-wrap:wrap}\n@media(max-width:760px){#pspro-desktop-get{right:12px;bottom:max(100px,env(safe-area-inset-bottom))}#pspro-download-box{padding:17px;border-radius:16px}}\n@media(prefers-reduced-motion:reduce){#pspro-desktop-get,#pspro-download-box *{transition:none!important}}";
style.textContent += "\n#pspro-download-box .sw-keyboard-app{gap:10px;margin-bottom:0}\n#pspro-download-box .sw-keyboard-icon{display:grid;place-items:center;flex:none;width:45px;height:45px;border-radius:10px;background:#edf3ff;color:#176cd5;font-size:23px}\n#pspro-download-box .sw-keyboard-info{flex:1;min-width:0}\n#pspro-download-box .sw-keyboard-help{margin:6px 1px 13px;padding:8px 10px;border:1px solid #e3e9f1;border-radius:10px;background:#f6f9fd;font-size:10.5px;color:#64748b}\n#pspro-download-box .sw-keyboard-help summary{cursor:pointer;color:#3679d6;font-weight:680}\n#pspro-download-box .sw-keyboard-help p{margin:8px 0 0;line-height:1.6;overflow-wrap:anywhere}\n@media(max-width:380px){#pspro-download-box .sw-keyboard-app{flex-wrap:wrap}#pspro-download-box .sw-keyboard-app .sw-download{margin-left:55px}}\n";
document.head.appendChild(style);document.body.appendChild(btn);
let overlay=null,lastFocus=null;
function el(tag,cls,text){const n=document.createElement(tag);if(cls)n.className=cls;if(text!==undefined)n.textContent=text;return n;}
function close(){if(!overlay)return;overlay.remove();overlay=null;lastFocus?.focus();lastFocus=null;}
function macHelp(appName){
 const help=el('details','sw-keyboard-help');
 const command='xattr -dr com.apple.quarantine "/Applications/'+appName+'.app"';
 const code=el('code',null,command);
 const copy=el('button','sw-download','Copy command');copy.type='button';
 copy.onclick=async()=>{try{await navigator.clipboard.writeText(command);copy.textContent='Copied';}catch{copy.textContent='Select command to copy';}};
 help.append(el('summary',null,'macOS installation help — '+appName),
 el('p',null,'Move the app from its DMG into Applications. Verify the official installer SHA-256 first. If macOS blocks the trusted app, try System Settings → Privacy & Security → Open Anyway. If quarantine is still the issue, use this app-specific Terminal command. This removes the quarantine attribute, not the system-wide Gatekeeper setting.'),
 code,el('p'));
 help.lastChild.append(copy);
 return help;
}
const rows=[];
const MAC_SUFFIXES={'mac-arm64.dmg':['mac-M-Series.dmg','mac-arm64.dmg'],'mac-x64.dmg':['mac-Intel.dmg','mac-x64.dmg']};
function installerAsset(files,product,version,suffix,valid){return (MAC_SUFFIXES[suffix]||[suffix]).map(name=>files.find(a=>a.name===product+'-'+version+'-'+name&&valid(a))).find(Boolean);}
function compareVersions(a,b){const x=a.split('.').map(Number),y=b.split('.').map(Number);return y[0]-x[0]||y[1]-x[1]||y[2]-x[2];}
async function discoverReleases(){try{const r=await fetch('https://api.github.com/repos/thythetopen-nimol/thythet/releases?per_page=100',{headers:{Accept:'application/vnd.github+json'},cache:'no-store'});if(r.ok){const list=await r.json();if(Array.isArray(list))return list.filter(x=>!x.draft&&x.published_at);}}catch{}return [];}
// Verified, published BibleApp release; independent of the PowerSlidePro API request.
const BIBLE_VERSION="0.1.1";
const BIBLE_ASSETS=[
  {
    "icon": "ri-windows-fill",
    "title": "Windows 10 / 11",
    "detail": "64-bit · EXE · v0.1.1",
    "url": "https://github.com/thythetopen-nimol/thythet/releases/download/bibleapp-v0.1.1/BibleApp-0.1.1-win-x64.exe",
    "name": "BibleApp-0.1.1-win-x64.exe"
  },
  {
    "icon": "ri-windows-fill",
    "title": "Windows 10 / 11",
    "detail": "64-bit · MSI · v0.1.1",
    "url": "https://github.com/thythetopen-nimol/thythet/releases/download/bibleapp-v0.1.1/BibleApp-0.1.1-win-x64.msi",
    "name": "BibleApp-0.1.1-win-x64.msi"
  },
  {
    "icon": "ri-apple-fill",
    "title": "macOS · M-Series (Apple Silicon)",
    "detail": "M1, M2, M3, M4, M5 and newer · DMG · v0.1.1",
    "url": "https://github.com/thythetopen-nimol/thythet/releases/download/bibleapp-v0.1.1/BibleApp-0.1.1-mac-arm64.dmg",
    "name": "BibleApp-0.1.1-mac-arm64.dmg"
  },
  {
    "icon": "ri-apple-fill",
    "title": "macOS · Intel Mac",
    "detail": "Intel processor · DMG · v0.1.1",
    "url": "https://github.com/thythetopen-nimol/thythet/releases/download/bibleapp-v0.1.1/BibleApp-0.1.1-mac-x64.dmg",
    "name": "BibleApp-0.1.1-mac-x64.dmg"
  }
];
const BIBLE_CHECKSUM="https://github.com/thythetopen-nimol/thythet/releases/download/bibleapp-v0.1.1/SHA256SUMS.txt";
function bibleDownloadRow(asset){
 const r=el('div','sw-platform'),i=el('span','sw-platform-icon');
 i.innerHTML='<i class="'+asset.icon+'" aria-hidden="true"></i>';
 const l=el('span','sw-platform-label');l.append(el('strong',null,asset.title),el('small',null,asset.detail));
 const a=el('a','sw-download');a.href=asset.url;a.target='_blank';a.rel='noopener noreferrer';
 a.innerHTML='<i class="ri-download-2-line" aria-hidden="true"></i><span>Download</span>';
 a.setAttribute('aria-label','Download '+asset.name);r.append(i,l,a);return r;
}

// PowerSlideSuper has its own release repository; verified published test release.
const SUPER_VERSION='1.0.18';
const SUPER_ASSETS=[
  {
    "icon": "ri-windows-fill",
    "title": "Windows 10 / 11",
    "detail": "64-bit · EXE · v1.0.18",
    "url": "https://github.com/thythetopen-nimol/thythet/releases/download/powerslidesuper-v1.0.18/PowerSlideSuper-1.0.18-win-x64.exe",
    "name": "PowerSlideSuper-1.0.18-win-x64.exe"
  },
  {
    "icon": "ri-apple-fill",
    "title": "macOS · M-Series (Apple Silicon)",
    "detail": "Apple Silicon · DMG · v1.0.18",
    "url": "https://github.com/thythetopen-nimol/thythet/releases/download/powerslidesuper-v1.0.18/PowerSlideSuper-1.0.18-mac-arm64.dmg",
    "name": "PowerSlideSuper-1.0.18-mac-arm64.dmg"
  },
  {
    "icon": "ri-apple-fill",
    "title": "macOS · Intel Mac",
    "detail": "Intel processor · DMG · v1.0.18",
    "url": "https://github.com/thythetopen-nimol/thythet/releases/download/powerslidesuper-v1.0.18/PowerSlideSuper-1.0.18-mac-x64.dmg",
    "name": "PowerSlideSuper-1.0.18-mac-x64.dmg"
  }
];
const SUPER_CHECKSUM="https://github.com/thythetopen-nimol/thythet/releases/download/powerslidesuper-v1.0.18/SHA256SUMS.txt";
const SUPER_RELEASE="https://github.com/thythetopen-nimol/thythet/releases/tag/powerslidesuper-v1.0.18";
async function refreshSuperRelease(current,section,badge,verify,releaseLink){
 try{
  const response=await fetch('https://api.github.com/repos/thythetopen-nimol/thythet/releases?per_page=100',{headers:{Accept:'application/vnd.github+json'},cache:'no-store'});
  if(!response.ok)return;
  const list=await response.json();if(!Array.isArray(list))return;
  const candidates=list.map(r=>({r,version:/^powerslidesuper-v(\d+\.\d+\.\d+)$/.exec(r.tag_name)?.[1]})).filter(x=>x.version&&!x.r.draft&&x.r.published_at&&x.version===SUPER_VERSION).sort((a,b)=>compareVersions(b.version,a.version));
  for(const {r,version} of candidates){
   const files=Array.isArray(r.assets)?r.assets:[];
   const prefix='https://github.com/thythetopen-nimol/thythet/releases/download/'+r.tag_name+'/';
   const valid=a=>a?.state==='uploaded'&&a.size>0&&a.browser_download_url===prefix+a.name;
   const matched=['win-x64.exe','mac-arm64.dmg','mac-x64.dmg'].map(suffix=>installerAsset(files,'PowerSlideSuper',version,suffix,valid));
   const checksum=files.find(a=>a.name==='SHA256SUMS.txt'&&valid(a));
   if(!matched.every(Boolean)||!checksum)continue;
   if(overlay!==current)return;
   section.replaceChildren(...SUPER_ASSETS.map((a,i)=>bibleDownloadRow({...a,detail:a.detail.replace('v'+SUPER_VERSION,'v'+version),url:matched[i].browser_download_url,name:matched[i].name})));
   badge.textContent='v'+version+(r.prerelease?' · TEST':'');
   verify.href=checksum.browser_download_url;verify.hidden=false;
   releaseLink.href='https://github.com/thythetopen-nimol/thythet/releases/tag/'+r.tag_name;
   return;
  }
 }catch{}
}

function row(icon,title,detail,suffix){
 const r=el('div','sw-platform'),i=el('span','sw-platform-icon');
 i.innerHTML='<i class="'+icon+'" aria-hidden="true"></i>';
 const l=el('span','sw-platform-label');
 const small=el('small',null,detail);l.append(el('strong',null,title),small);
 const status=el('span','sw-status','Checking…');
 r.append(i,l,status);rows.push({status,small,detail,suffix});return r;
}
async function loadReleases(discovered){
 const current=overlay,targets=rows.slice();
 const valid=a=>a?.state==='uploaded'&&a.size>0&&typeof a.browser_download_url==='string'&&a.browser_download_url.startsWith('https://github.com/thythetopen-nimol/thythet/releases/download/');
 let chosen=null;
 const available=await discovered;
 const versions=[...new Set([...VERSIONS,...available.map(x=>/^powerslidepro-desktop-v(\d+\.\d+\.\d+)$/.exec(x.tag_name)?.[1]).filter(Boolean)])].sort(compareVersions);
 for(const version of versions){
  try{
   const r=await fetch(ENDPOINT+version,{headers:{Accept:'application/vnd.github+json'},cache:'no-store'});
   if(!r.ok)continue;
   const j=await r.json(),files=Array.isArray(j.assets)?j.assets:[];
   if(j.draft||!j.published_at||j.tag_name!=='powerslidepro-desktop-v'+version)continue;
   const assets=targets.map(x=>installerAsset(files,'PowerSlidePro',version,x.suffix,valid));
   const sha=files.find(a=>a.name==='SHA256SUMS.txt'&&valid(a));
   if(assets.every(Boolean)&&sha){chosen={version,assets,sha};break;}
  }catch{}
 }
 if(overlay!==current)return;
 if(!chosen){targets.forEach(x=>x.status.textContent='Not available');return;}
 targets.forEach((x,i)=>{
  const asset=chosen.assets[i];x.small.textContent=x.detail+' · '+chosen.version;
  x.status.replaceChildren();const a=el('a','sw-download');a.href=asset.browser_download_url;a.rel='noopener noreferrer';a.target='_blank';
  a.innerHTML='<i class="ri-download-2-line" aria-hidden="true"></i><span>Download</span>';
  a.setAttribute('aria-label','Download '+asset.name);x.status.append(a);
 });
 const link=document.getElementById('pspro-download-checksums');
 if(link){link.href=chosen.sha.browser_download_url;link.hidden=false;}
}
async function refreshBibleRelease(discovered,current,section,versionBadge,verify){
 const list=await discovered;
 const candidates=list.map(r=>({r,version:/^bibleapp-v(\d+\.\d+\.\d+)$/.exec(r.tag_name)?.[1]})).filter(x=>x.version).sort((a,b)=>compareVersions(a.version,b.version));
 for(const {r,version} of candidates){
  if(compareVersions(version,BIBLE_VERSION)>0)continue;
  const files=Array.isArray(r.assets)?r.assets:[];
  const valid=a=>a?.state==='uploaded'&&a.size>0&&a.browser_download_url==='https://github.com/thythetopen-nimol/thythet/releases/download/'+r.tag_name+'/'+a.name;
  const suffixes=['win-x64.exe','win-x64.msi','mac-arm64.dmg','mac-x64.dmg'];
  const matched=suffixes.map(suffix=>installerAsset(files,'BibleApp',version,suffix,valid));
  const checksum=files.find(a=>a.name==='SHA256SUMS.txt'&&valid(a));
  if(!matched.every(Boolean)||!checksum)continue;
  if(overlay!==current)return;
  const updated=BIBLE_ASSETS.map((a,i)=>({...a,detail:a.detail.replace('v'+BIBLE_VERSION,'v'+version),url:matched[i].browser_download_url,name:matched[i].name}));
  section.replaceChildren(...updated.map(bibleDownloadRow));versionBadge.textContent='v'+version;verify.href=checksum.browser_download_url;verify.hidden=false;return;
 }
}
btn.addEventListener('click',()=>{
 if(overlay)return;
 rows.length=0;lastFocus=document.activeElement;overlay=el('div');overlay.id='pspro-download-backdrop';
 const d=el('section');d.id='pspro-download-box';d.setAttribute('role','dialog');
 d.setAttribute('aria-modal','true');d.setAttribute('aria-label','Get Software');
 const x=el('button',null,'×');x.id='pspro-dl-close';x.type='button';
 x.setAttribute('aria-label','Close Get Software');x.onclick=close;
 const app=el('section','sw-app'),logo=el('img','sw-logo');
 logo.src='assets/powerslidepro-logo.png';logo.alt='PowerSlidePro';
 const info=el('div');info.append(el('div','sw-app-title','PowerSlidePro Desktop'),
   el('div','sw-app-sub','Offline presentations · Khmer Bible · 66 books'));
 app.append(logo,info,el('span','sw-beta','BETA'));
 const heading=el('div','sw-platform-heading','Available for');
 const win=row('ri-windows-fill','Windows 10 / 11','64-bit · EXE','win-x64.exe');
 const arm=row('ri-apple-fill','macOS · M-Series (Apple Silicon)','M1, M2, M3, M4, M5 and newer · DMG','mac-arm64.dmg');
 const intel=row('ri-apple-fill','macOS · Intel Mac','Intel processor · DMG','mac-x64.dmg');
 const bibleHeading=el('div','sw-platform-heading','Bible software');
 const bibleApp=el('section','sw-app'),bibleLogo=el('img','sw-logo');
 bibleLogo.src='../bibleapp/web/assets/icon-192.png';bibleLogo.alt='HolyBible';
 const bibleInfo=el('div');bibleInfo.append(el('div','sw-app-title','HolyBible'),el('div','sw-app-sub','ព្រះគម្ពីរបរិសុទ្ធ · Khmer Bible · Offline reading'));
 const bibleVersionBadge=el('span','sw-beta','v'+BIBLE_VERSION);
 bibleApp.append(bibleLogo,bibleInfo,bibleVersionBadge);
 const bibleRows=el('div');bibleRows.append(el('p',null,'Independent installers not published yet.'));
 const bibleHelp=macHelp('Bible App');
 const proHelp=macHelp('PowerSlidePro');
 const superHelp=macHelp('PowerSlideSuper');
 const bibleVerify=el('a','sw-download','Verify HolyBible SHA-256');bibleVerify.hidden=true;bibleVerify.target='_blank';bibleVerify.rel='noopener noreferrer';
 const superHeading=el('div','sw-platform-heading','Combined desktop software');
 const superApp=el('section','sw-app'),superLogo=el('img','sw-logo');
 superLogo.src='assets/powerslidesuper-logo.webp';superLogo.alt='PowerSlideSuper';
 const superInfo=el('div');superInfo.append(el('div','sw-app-title','PowerSlideSuper'),el('div','sw-app-sub','PowerSlidePro + BibleApp · One installer · 66 books'));
 const superBadge=el('span','sw-beta','v'+SUPER_VERSION+' · TEST');
 superApp.append(superLogo,superInfo,superBadge);
 const superRows=el('div');superRows.append(el('p',null,'Independent installers not published yet.'));
 const superFooter=el('div','sw-footer');
 superFooter.append(el('p',null,'Published test release v1.0.18. macOS installer is not notarized.'));
 const superLinks=el('div','sw-links');
 const superVerify=el('a',null,'Verify PowerSlideSuper SHA-256');superVerify.hidden=true;superVerify.target='_blank';superVerify.rel='noopener noreferrer';
 const superRelease=el('a',null,'PowerSlideSuper Releases');superRelease.href='https://github.com/thythetopen-nimol/thythet/releases';superRelease.target='_blank';superRelease.rel='noopener noreferrer';
 superLinks.append(superVerify,superRelease);superFooter.append(superLinks);
 const keyboardHeading=el('div','sw-platform-heading','Keyboard layout');
 const keyboardApp=el('section','sw-app sw-keyboard-app');
 const keyboardIcon=el('span','sw-keyboard-icon');keyboardIcon.innerHTML='<i class="ri-keyboard-line" aria-hidden="true"></i>';
 const keyboardInfo=el('div','sw-keyboard-info');
 keyboardInfo.append(el('div','sw-app-title','Khmer Mac Keyboard'),
   el('div','sw-app-sub','macOS · Khmer Unicode · Keylayout + icon'));
 const keyboardLink=el('a','sw-download');
 keyboardLink.href='downloads/Khmer-Mac-Keyboard-macOS.zip';
 keyboardLink.download='Khmer-Mac-Keyboard-macOS.zip';
 keyboardLink.innerHTML='<i class="ri-download-2-line" aria-hidden="true"></i><span>Download</span>';
 keyboardLink.setAttribute('aria-label','Download Khmer Mac Keyboard ZIP for macOS');
 keyboardApp.append(keyboardIcon,keyboardInfo,keyboardLink);
 const keyboardHelp=el('details','sw-keyboard-help');
 keyboardHelp.append(el('summary',null,'How to install on macOS'),
   el('p',null,'Unzip the download. Copy both Khmer Mac.keylayout and Khmer Mac.icns into ~/Library/Keyboard Layouts/ (create the folder if needed). Log out and sign in again, then add Khmer Mac in System Settings → Keyboard → Text Input → Edit → Add Input Source.'));
 const fontHeading=el('div','sw-platform-heading','Khmer fonts');
 const fontApp=el('section','sw-app sw-keyboard-app');
 const fontIcon=el('span','sw-keyboard-icon');fontIcon.textContent='ក';
 const fontInfo=el('div','sw-keyboard-info');
 fontInfo.append(el('div','sw-app-title','Khmer Font Bundle'),el('div','sw-app-sub','Windows & macOS · 39 selected fonts · ZIP'));
 const fontStatus=el('span','sw-status','License review pending');
 fontApp.append(fontIcon,fontInfo,fontStatus);
 const fontHelp=el('details','sw-keyboard-help');
 fontHelp.append(el('summary',null,'Included fonts & installation guide'),el('p',null,'The selected font bundle will be available only after redistribution permissions are verified. Windows: extract the ZIP and install the TTF files. macOS: extract and install in Font Book.'));
 const selectionLink=el('a',null,'View selected font list');selectionLink.href='downloads/khmer-font-bundle-selection.json';selectionLink.target='_blank';selectionLink.rel='noopener noreferrer';fontHelp.append(selectionLink);
 const fontSource=el('a',null,'Original Khmer OS fonts and license');fontSource.href='https://github.com/KhmerSoftwareInitiative/khmer-unicode-fonts';fontSource.target='_blank';fontSource.rel='noopener noreferrer';fontHelp.append(el('p'));
 fontHelp.lastChild.append(fontSource);
 const footer=el('footer','sw-footer');
 footer.append(el('p',null,'Built and Prepared by Thet'));
 const links=el('div','sw-links');
 const releases=el('a',null,'GitHub Releases');releases.href='https://github.com/thythetopen-nimol/thythet/releases';
 releases.target='_blank';releases.rel='noopener noreferrer';
 const checksum=el('a',null,'Verify SHA-256');checksum.id='pspro-download-checksums';checksum.hidden=true;
 checksum.target='_blank';checksum.rel='noopener noreferrer';
 links.append(releases,checksum);footer.append(links);
 d.append(x,app,heading,win,arm,intel,proHelp,bibleHeading,bibleApp,bibleRows,bibleVerify,bibleHelp,superHeading,superApp,superRows,superFooter,superHelp,keyboardHeading,keyboardApp,keyboardHelp,fontHeading,fontApp,fontHelp,footer);
 overlay.append(d);document.body.append(overlay);
 overlay.onclick=e=>{if(e.target===overlay)close();};
 x.focus();const discovered=discoverReleases();loadReleases(discovered);refreshBibleRelease(discovered,overlay,bibleRows,bibleVersionBadge,bibleVerify);refreshSuperRelease(overlay,superRows,superBadge,superVerify,superRelease);
});
document.addEventListener('keydown',e=>{if(overlay&&e.key==='Escape'){e.preventDefault();e.stopPropagation();close();}});
})();

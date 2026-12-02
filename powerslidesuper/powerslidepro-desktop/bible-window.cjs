'use strict';
const { BrowserWindow, session, protocol, shell, ipcMain } = require('electron');
const fs = require('node:fs/promises');
const path = require('node:path');
const SCHEME = 'powerslidesuper-bible';
const URL_ROOT = SCHEME + '://app/';
protocol.registerSchemesAsPrivileged([{ scheme: SCHEME, privileges: { standard:true, secure:true, supportFetchAPI:true, corsEnabled:true, stream:true } }]);
const types={'.html':'text/html; charset=utf-8','.js':'text/javascript; charset=utf-8','.css':'text/css; charset=utf-8','.json':'application/json; charset=utf-8','.webmanifest':'application/manifest+json','.png':'image/png','.svg':'image/svg+xml','.ttf':'font/ttf','.woff2':'font/woff2','.jpg':'image/jpeg'};
const policy="default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self' https://api.github.com; worker-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'";
function resolveBiblePath(payload, value) {
  const url=new URL(value);
  if(url.protocol!==SCHEME+':'||url.hostname!=='app') return null;
  const rel=decodeURIComponent(url.pathname).replace(/^\/+/, '')||'index.html';
  if(rel.includes('\\')||rel.split('/').some(part=>part==='..'||part==='.'||part.includes('\0')))return null;
  const shared=rel.startsWith('data/books/');
  const root=path.resolve(payload,shared?'tahoe80':'bibleapp');
  const file=path.resolve(root,rel);
  const delta=path.relative(root,file);
  return delta&&!delta.startsWith('..')&&!path.isAbsolute(delta)?file:null;
}
function createBibleIntegration(payload, focusEditor, getEditor) {
  let win=null, searchWin=null;
  const ses=session.fromPartition('persist:powerslidesuper-bible');
  ses.protocol.handle(SCHEME,async request=>{
    try {
      if(!['GET','HEAD'].includes(request.method))return new Response(null,{status:405});
      const file=resolveBiblePath(payload,request.url);
      if(!file)return new Response(null,{status:403});
      const body=await fs.readFile(file);
      return new Response(request.method==='HEAD'?null:body,{headers:{'Content-Type':types[path.extname(file)]||'application/octet-stream','Content-Security-Policy':policy,'X-Content-Type-Options':'nosniff'}});
    }catch{return new Response(null,{status:404});}
  });
  ses.setPermissionRequestHandler((_contents,permission,callback)=>callback(permission==='clipboard-sanitized-write'));
  ipcMain.on('pssuper:focus-editor',event=>{if(win&&!win.isDestroyed()&&event.sender===win.webContents)focusEditor();});
  function external(url){try{const u=new URL(url);if(u.protocol==='https:'&&['github.com','www.github.com'].includes(u.hostname))void shell.openExternal(u.href);}catch{}}
  ipcMain.on('pssuper:scripture-add',(event,id,refs,show)=>{
    const fromSearch=searchWin&&!searchWin.isDestroyed()&&event.sender===searchWin.webContents;
    const fromReader=win&&!win.isDestroyed()&&event.sender===win.webContents;
    if(!fromSearch&&!fromReader)return;
    if(typeof id!=='string'||id.length>100||typeof refs!=='string'||!refs||refs.length>5000||!refs.split('\n').every(x=>/^[A-Z0-9]{3} [1-9]\d*:[1-9]\d*(?:-[1-9]\d*)?$/.test(x)))return;
    if(fromReader&&(!id.startsWith('bible-present-')||show!==true))return;
    if(fromSearch&&id.startsWith('bible-present-'))return;
    const editor=getEditor();
    if(!editor||editor.isDestroyed()){event.sender.send('pssuper:scripture-result',id,'Open a presentation first.');return;}
    editor.webContents.send('pssuper:scripture-add',id,refs,show===true);
  });
  ipcMain.on('pssuper:scripture-parse',(event,id,text)=>{
    if(!searchWin||searchWin.isDestroyed()||event.sender!==searchWin.webContents||typeof id!=='string'||id.length>100||typeof text!=='string'||text.length>24000)return;
    const editor=getEditor();if(editor&&!editor.isDestroyed())editor.webContents.send('pssuper:scripture-parse',id,text);
  });
  ipcMain.on('pssuper:scripture-plan',(event,id,plan)=>{
    const editor=getEditor();if(editor&&!editor.isDestroyed()&&event.sender===editor.webContents&&searchWin&&!searchWin.isDestroyed()&&typeof id==='string'&&typeof plan==='string'&&plan.length<=200000)searchWin.webContents.send('pssuper:scripture-plan',id,plan);
  });
  ipcMain.on('pssuper:scripture-result',(event,id,status)=>{
    const editor=getEditor();
    if(!editor||editor.isDestroyed()||event.sender!==editor.webContents||typeof id!=='string'||typeof status!=='string')return;
    const target=id.startsWith('bible-present-')?win:searchWin;
    if(target&&!target.isDestroyed())target.webContents.send('pssuper:scripture-result',id,status.slice(0,4000));
  });
  function openSearch(){
    if(searchWin&&!searchWin.isDestroyed()){if(searchWin.isMinimized())searchWin.restore();searchWin.show();searchWin.focus();return;}
    searchWin=new BrowserWindow({icon:path.join(__dirname,'build','icon.png'),title:'Search Scripture — PowerSlideSuper',width:920,height:760,minWidth:480,minHeight:420,show:false,webPreferences:{session:ses,preload:path.join(__dirname,'bible-preload.cjs'),sandbox:true,contextIsolation:true,nodeIntegration:false,webSecurity:true}});
    searchWin.webContents.setWindowOpenHandler(()=>({action:'deny'}));
    searchWin.webContents.on('will-navigate',(event,url)=>{if(url!==URL_ROOT+'scripture-search.html')event.preventDefault();});
    searchWin.once('ready-to-show',()=>searchWin?.show());
    searchWin.on('closed',()=>{searchWin=null;});
    void searchWin.loadURL(URL_ROOT+'scripture-search.html').catch(console.error);
  }
  function openBible(){
    if(win&&!win.isDestroyed()){if(win.isMinimized())win.restore();win.show();win.focus();return;}
    win=new BrowserWindow({icon:path.join(__dirname,'build','icon.png'),title:'Bible App — PowerSlideSuper',width:1280,height:820,minWidth:800,minHeight:560,show:false,webPreferences:{session:ses,preload:path.join(__dirname,'bible-preload.cjs'),sandbox:true,contextIsolation:true,nodeIntegration:false,webSecurity:true}});
    win.webContents.setWindowOpenHandler(({url})=>{external(url);return {action:'deny'};});
    win.webContents.on('will-navigate',(event,url)=>{if(!url.startsWith(URL_ROOT)){event.preventDefault();external(url);}});
    win.once('ready-to-show',()=>{if(win&&!win.isDestroyed())win.show();});
    win.on('closed',()=>{win=null;});
    void win.loadURL(URL_ROOT+'index.html').catch(error=>{console.error('BibleApp failed to load',error);if(win&&!win.isDestroyed())win.show();});
  }
  openBible.openSearch=openSearch;
  return openBible;
}
module.exports={createBibleIntegration,resolveBiblePath};

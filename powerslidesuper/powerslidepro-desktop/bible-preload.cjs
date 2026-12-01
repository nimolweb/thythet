'use strict';
const {contextBridge,ipcRenderer}=require('electron');
contextBridge.exposeInMainWorld('powerSlideSuper',{openEditor:()=>ipcRenderer.send('pssuper:focus-editor'),addScripture:(id,refs)=>ipcRenderer.send('pssuper:scripture-add',id,refs),onScriptureResult:callback=>{if(typeof callback==='function')ipcRenderer.on('pssuper:scripture-result',(_event,id,status)=>callback(id,status));}});

'use strict';
const {contextBridge,ipcRenderer}=require('electron');
contextBridge.exposeInMainWorld('powerSlideSuper',{openEditor:()=>ipcRenderer.send('pssuper:focus-editor')});

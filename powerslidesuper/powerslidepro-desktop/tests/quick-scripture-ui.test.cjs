'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const src=fs.readFileSync(path.join(__dirname,'../../deckcraft-src/apps/deckcraft-web/quick-scripture.js'),'utf8');
const ctx={location:{origin:'https://example.test',href:'https://example.test/apps/deckcraft-web/index.html'},URL,clearTimeout,setTimeout,document:{activeElement:null},window:{addEventListener(){}}};
vm.createContext(ctx);
vm.runInContext(src.replace(/\}\)\(\);\s*$/,'globalThis.helpers={matchRanges,verseParts,khmerNumber,setOverlayBlocked,setupOverlay:(r,p)=>{root=r;popup=p;},isBlocked:()=>overlayBlocked};})();'),ctx);
const {matchRanges,verseParts,khmerNumber}=ctx.helpers;
const plain=x=>JSON.parse(JSON.stringify(x));
test('Khmer superscript numbers do not rewrite verse text or reference data',()=>{
 assert.equal(khmerNumber(120),'១២០');
 assert.deepEqual(plain(verseParts({verse:1,text:'1 actual number',verses:[{verse:1,text:'1 actual number'},{verse:2,text:'second'}]})),[{verse:1,text:'1 actual number'},{verse:2,text:'second'}]);
 assert.deepEqual(plain(verseParts({verse:20,text:'single result'})),[{verse:20,text:'single result'}]);
});
test('Content highlight uses worker normalization and preserves original offsets',()=>{
 assert.deepEqual(plain(matchRanges('Love love LOVE','love')),[[0,4],[5,9],[10,14]]);
 assert.deepEqual(plain(matchRanges('ស្រឡាញ់ ស្រឡាញ់','ស្រឡាញ់')),[[0,7],[8,15]]);
 assert.deepEqual(plain(matchRanges('a\u200bb','ab')),[[0,3]]);
 assert.deepEqual(plain(matchRanges('១២ and 12','12')),[[0,2],[7,9]]);
 assert.deepEqual(plain(matchRanges('cafe\u0301','café')),[[0,5]]);
 assert.deepEqual(plain(matchRanges('no match','')),[]);
});
test('Custom scroll and popup retain complete structured verses',()=>{
 assert.match(src,/scrollbar-width:none/);
 assert.match(src,/qs-scroll-thumb\{[^}]*height:5px/);
 assert.match(src,/setPointerCapture/);
 assert.match(src,/qs-scroll-area:hover/);
 assert.match(src,/popup.id="pssuper-scripture-popup"/);
 assert.match(src,/popup.append\(line\)/);
 assert.match(src,/text=reference\(hit\)\+"\\n"\+hit.text/);
 assert.doesNotMatch(src,/body.title=h.text/);
});

test('Dialog suspension hides both HTML layers, prevents clicks and retains search state',()=>{
 const classes=new Set(),input={value:'luk1.1-20',blur(){this.blurred=true;}};
 const root={contains(el){return el===input;},classList:{toggle(name,on){if(on)classes.add(name);else classes.delete(name);}},inert:false,scrollLeft:123};
 const popup={hidden:false,contains(){return false;}};
 ctx.document.activeElement=input;
 ctx.helpers.setupOverlay(root,popup);
 ctx.helpers.setOverlayBlocked(true);
 assert.equal(ctx.helpers.isBlocked(),true);
 assert.equal(root.inert,true);
 assert.equal(classes.has('qs-blocked'),true);
 assert.equal(popup.hidden,true);
 assert.equal(input.blurred,true);
 ctx.helpers.setOverlayBlocked(false);
 assert.equal(ctx.helpers.isBlocked(),false);
 assert.equal(root.inert,false);
 assert.equal(classes.has('qs-blocked'),false);
 assert.equal(input.value,'luk1.1-20');
 assert.equal(root.scrollLeft,123);
 assert.equal(popup.hidden,true);
 assert.match(src,/qs-blocked\{visibility:hidden!important;pointer-events:none!important\}/);
 const rust=fs.readFileSync(path.join(__dirname,'../../deckcraft-src/apps/deckcraft-web/src/web.rs'),'utf8');
 assert.ok(rust.indexOf('sync_inline_scripture(ui.ctx(), rect, dark')>rust.indexOf('self.typography.ui(ui.ctx(), &mut self.app)'));
 assert.match(rust,/self\.typography\.open/);
 assert.match(rust,/any_popup_open\(\)/);
 assert.match(rust,/top_modal_layer\(\)/);
});

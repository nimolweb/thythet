'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),vm=require('node:vm');
const src=fs.readFileSync(path.join(__dirname,'../../deckcraft-src/apps/deckcraft-web/quick-scripture.js'),'utf8');
const ctx={location:{origin:'https://example.test',href:'https://example.test/apps/deckcraft-web/index.html'},URL,window:{addEventListener(){}}};
vm.createContext(ctx);
vm.runInContext(src.replace(/\}\)\(\);\s*$/,'globalThis.helpers={matchRanges,verseParts,khmerNumber};})();'),ctx);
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

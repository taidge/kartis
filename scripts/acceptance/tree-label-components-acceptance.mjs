// Real retained Glory label subtrees on SVG/Canvas; finite independent oracle.



import assert from 'node:assert/strict';



import {readFile,writeFile,mkdir,readdir} from 'node:fs/promises';



import {createServer} from 'node:http';



import {createHash} from 'node:crypto';



import {execFileSync} from 'node:child_process';



import {resolve,relative,isAbsolute,join,extname} from 'node:path';



import {chromium,firefox,webkit} from 'playwright';



import {captureViewport,rgbaAtLogical} from './acceptance-viewport.mjs';



import {expected,localPoint,bits} from '../reference/tree-label-reference.mjs';







const flag=n=>process.argv.find(v=>v.startsWith(n+'='))?.slice(n.length+1),root=resolve('.'),meta=JSON.parse(execFileSync('cargo',['metadata','--no-deps','--format-version','1'],{encoding:'utf8'}));



const out=resolve(flag('--out')??process.argv.slice(2).find(v=>!v.startsWith('--'))??join(meta.target_directory,'tree-label-components-browser'));



await mkdir(out,{recursive:true});try{await readFile(join(out,'report.json'));throw Error('Refusing to overwrite an existing receipt');}catch(e){if(e.code!=='ENOENT')throw e;}



await mkdir(join(out,'frames'),{recursive:true});



const sha=b=>createHash('sha256').update(b).digest('hex');



const step=async(label,promise,ms=30000)=>{let timer;try{return await Promise.race([promise,new Promise((_,reject)=>timer=setTimeout(()=>reject(Error('bounded operation timeout: '+label)),ms))]);}finally{clearTimeout(timer);}};



async function sources(dir){return(await Promise.all((await readdir(dir,{withFileTypes:true})).map(e=>e.isDirectory()?sources(join(dir,e.name)):e.name.endsWith('.rs')?[join(dir,e.name)]:[]))).flat();}



const protectedFiles=[...(await Promise.all(['src','examples/shared','examples/browser-host/src'].map(sources))).flat().map(p=>relative(root,resolve(p)).replaceAll('\\','/')),'examples/browser-host/pkg/host.js','examples/browser-host/pkg/host_bg.wasm','scripts/acceptance/tree-label-components-acceptance.mjs','scripts/reference/tree-label-reference.mjs','scripts/acceptance/acceptance-viewport.mjs','scripts/acceptance/acceptance-png.mjs'];



const hashes=async()=>Object.fromEntries(await Promise.all(protectedFiles.map(async p=>[p,sha(await readFile(p))]))),start=await hashes();



const engines=(process.argv.includes('--chromium-only')?[['Chromium',chromium,{}]]:[['Chrome',chromium,{channel:'chrome'}],['Firefox',firefox,{}],['WebKit',webkit,{}],['Edge',chromium,{channel:'msedge'}]]).filter(([name])=>!flag('--browser')||name===flag('--browser'));



const dprs=flag('--dpr')?[Number(flag('--dpr'))]:[1,2],profiles=[{id:0,picking:0,ordered:true},{id:1,picking:1,ordered:true},{id:2,picking:0,ordered:false},{id:3,picking:1,ordered:false}].filter(p=>!flag('--profile')||p.id===Number(flag('--profile')));



assert(engines.length&&profiles.length&&dprs.every(v=>[1,2].includes(v)));



const report={passed:false,scope:'Actual retained Glory node/link/label components sharing one owner. Independent source/label/affine oracle, actual DOM/matrices and bounded solid pixels, native SVG text/Canvas source backing, live retained Bonds. HTML subtree is not Canvas/export renderLabel. Programmatic focus setup is labeled; Enter and pointer movement are trusted browser input.',wholeFrameEqualityAccepted:false,nativeReadbackApiBitEquivalenceAccepted:false,nativeReadbackDiagnostic:'Native 1x1 and full-buffer APIs/export can differ by one low-alpha byte; original API comparison RED remains preserved. All original actual/reference ROI pixels retain RGBA <= 1, and independent PNG decoding retains the same bound. Frozen-buffer index math is verified exact separately.',canvasWidgetExportAccepted:false,nativeOsTouchAccepted:false,contexts:[],provenance:{start}};



const server=createServer(async(req,res)=>{try{const p=resolve(root,'.'+new URL(req.url,'http://localhost').pathname),r=relative(root,p);assert(!r.startsWith('..')&&!isAbsolute(r));res.setHeader('Content-Type',{'.html':'text/html','.js':'application/javascript','.wasm':'application/wasm'}[extname(p)]||'application/octet-stream');res.end(await readFile(p));}catch{res.writeHead(404);res.end();}});await new Promise(done=>server.listen(0,'127.0.0.1',done));



const near=(a,b,t=1e-9)=>typeof a==='number'&&Number.isFinite(a)&&Math.abs(a-b)<=t;



function equal(actual,want,path='value'){if(typeof want==='number'){if(/position|rect|visib|matrix|plot|affine/i.test(path))assert(near(actual,want),path+': '+actual+' vs '+want);else assert(actual===want,path+': exact numeric '+actual+' vs '+want);return;}if(Array.isArray(want)){assert(Array.isArray(actual)&&actual.length===want.length,path+' length');for(let i=0;i<want.length;i++)equal(actual[i],want[i],path+'['+i+']');return;}if(want&&typeof want==='object'){assert(actual&&typeof actual==='object',path);for(const[k,v]of Object.entries(want))equal(actual[k],v,path+'.'+k);return;}assert.equal(actual,want,path);}



function validateData(row,e,want){assert.equal(row.data.role,want.role);assert.equal(row.data.index,want.index);equal(row.data.raw,e.raw,'raw source/bits');for(const raw of row.data.raw)assert.equal(bits(raw.value),raw.bits,'actual raw value retains its own IEEE-754 bits');equal(row.data.nodes,e.nodes,'computed nodes');equal(row.data.links,e.links,'computed links');equal(row.data.labels,e.labels.map(l=>l.label),'complete label pool');equal(row.data.activity,e.activity,'same accepted activity');equal(row.data.active,want.active);equal(row.frame.rect,want.rect,'projected frame rect');equal(row.frame.visible,want.visible,'clip visibility');assert.equal(row.frame.interactive,want.interactive);equal(row.frame.transform,want.transform,'real affine pose');if(want.role==='label'){equal(row.data.selected.index,want.labelIndex);equal(row.data.selected.label,want.label);for(const selected of[row.data.selected,row.frame.source]){assert.equal(selected.font,'ResolvedFont { family: [Sans], weight: 400.0 }');assert.equal(selected.whitespace,'Legacy');if(want.clip){assert(typeof selected.clip==='string');const numbers=[...selected.clip.matchAll(/\b(?:x|y|width|height): ([^,}]+)/g)].map(m=>Number(m[1]));equal(numbers,want.sourceClip,'source label clip rect');assert(selected.clip.includes('NonZero'));}else assert.equal(selected.clip,null);}equal(row.frame.source.label,want.label);assert.equal(row.frame.source.kind,'label');assert.equal(row.frame.source.owner,e.raw[want.index].id);assert.equal(row.frame.source.index,want.labelIndex);}else{assert.equal(row.frame.source.kind,'mark');assert.equal(row.frame.source.id,want.key);}}



function validate(s,e,revision){equal(s.accepted.raw,e.raw);for(const raw of s.accepted.raw)assert.equal(bits(raw.value),raw.bits,'owner original raw value/bits');equal(s.accepted.nodes,e.nodes);equal(s.accepted.links,e.links);equal(s.accepted.activity,e.activity);equal(s.accepted.plot,e.plot);equal(s.accepted.labels.map(l=>({index:l.index,owner:l.owner,label:l.label})),e.labels);const marks=[...e.links.map(l=>l.markId),...e.bfs.map(i=>e.nodes[i].markId),...(e.phase===11?['label-sentinel']:[])];assert.deepEqual(s.accepted.marks.map(m=>m.id),marks);for(const n of e.nodes){const m=s.accepted.marks.find(m=>m.id===n.markId),raw=e.raw[n.index];assert.equal(m.label,raw.label);assert.equal(m.series,raw.id);assert(m.value===n.value);equal(m.fill,n.color);assert.equal(m.opacity,e.phase===8&&raw.id==='c'?0:1);assert(m.geometry.startsWith('Circle'));const geometry=[...m.geometry.matchAll(/\b(?:x|y|radius): ([^,}]+)/g)].map(m=>Number(m[1]));equal(geometry,[...n.position,n.radius],'actual source circle geometry');}const order=[...marks.filter(id=>id!=='label-sentinel').map((_,i)=>'Mark('+i+')'),...e.labels.map((_,i)=>'Label('+i+')')];if(e.phase===11)order.splice(order.indexOf('Label('+e.labels.find(l=>l.owner==='a').index+')')+1,0,'Mark(9)');assert.deepEqual(s.accepted.drawOrder,order);assert.equal(s.state.revision,revision);assert.deepEqual(Object.keys(s.rows).sort(),e.rows.map(r=>r.key).sort());for(const want of e.rows)validateData(s.rows[want.key],e,want);}



function contains(rect,p,pad=0){return rect&&p[0]>=rect[0]+pad&&p[1]>=rect[1]+pad&&p[0]<=rect[0]+rect[2]-pad&&p[1]<=rect[1]+rect[3]-pad;}



try{



 for(const[name,engine,options]of engines){const browser=await engine.launch({headless:true,...options});try{for(const dpr of dprs){



  const entry={name,dpr,passed:false,profiles:[],frames:[]};report.contexts.push(entry);const context=await browser.newContext({viewport:{width:1600,height:1200},deviceScaleFactor:dpr}),page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));



  try{



   await page.addInitScript(()=>{
    window.labelCanvasCalls=new WeakMap();
    const proto=CanvasRenderingContext2D.prototype,fill=proto.fillText,clear=proto.clearRect;
    function bounds(matrix,left,top,right,bottom){
     const points=[[left,top],[right,top],[left,bottom],[right,bottom]].map(([x,y])=>matrix.transformPoint({x,y}));
     return {left:Math.min(...points.map(p=>p.x)),top:Math.min(...points.map(p=>p.y)),
             right:Math.max(...points.map(p=>p.x)),bottom:Math.max(...points.map(p=>p.y))};
    }
    proto.clearRect=function(x,y,w,h){
     const box=bounds(this.getTransform(),x,y,x+w,y+h);
     const calls=window.labelCanvasCalls.get(this.canvas)||[];
     // Partial damage leaves glyphs outside the cleared device rectangle intact.
     window.labelCanvasCalls.set(this.canvas,calls.filter(({ink})=>
      ink.right<=box.left||ink.left>=box.right||ink.bottom<=box.top||ink.top>=box.bottom));
     return Reflect.apply(clear,this,arguments);
    };
    proto.fillText=function(text,x,y){
     const m=this.getTransform(),metrics=this.measureText(text);
     const ink=bounds(m,x-metrics.actualBoundingBoxLeft,y-metrics.actualBoundingBoxAscent,
                      x+metrics.actualBoundingBoxRight,y+metrics.actualBoundingBoxDescent);
     const calls=window.labelCanvasCalls.get(this.canvas)||[];
     calls.push({text:String(text),point:[x,y],matrix:[m.a,m.b,m.c,m.d,m.e,m.f],ink});
     window.labelCanvasCalls.set(this.canvas,calls);
     return Reflect.apply(fill,this,arguments);
    };
   });


   await page.goto(`http://127.0.0.1:${server.address().port}/examples/browser-host/index.html`);await page.waitForFunction(()=>window.hostReady===true);await page.evaluate(()=>{if(document.documentElement.lang!=='en')throw Error('acceptance document must declare authored English lang');document.querySelector('.panels').style.display='none';window.labelIds=new WeakMap();window.labelNextId=1;});



   const api=(fn,r,...args)=>step('public '+fn,page.evaluate(([fn,...args])=>{if(fn==='revision')args[1]=BigInt(args[1]);return window.hostFixture['tree_labels_'+fn](...args);},[fn,r,...args]));



   const snap=async r=>JSON.parse(await api('snapshot',r)),raf=()=>step('two real RAF',page.evaluate(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(done))))),settle=async r=>{await raf();await api('flush',r);await raf();await api('flush',r);};



   const surface=r=>page.locator('#tree-labels-'+r+' .kartis-surface');



   const witness=r=>page.locator('#tree-labels-'+r).evaluate(root=>({dom:root.outerHTML,active:document.activeElement?.outerHTML??null,canvas:[...root.querySelectorAll('canvas')].filter(c=>c.width>0&&c.height>0).map(c=>({size:[c.width,c.height],png:c.toDataURL('image/png')})),svg:[...root.querySelectorAll('svg,svg *')].map(n=>({tag:n.tagName,markup:n.outerHTML,fill:getComputedStyle(n).fill,stroke:getComputedStyle(n).stroke,opacity:getComputedStyle(n).opacity,transform:getComputedStyle(n).transform}))}));



   async function capture(renderer,e,revision,label){const s=await snap(renderer),frame={label,phase:e.phase,revision,parameters:{phase:e.phase,width:e.width,height:e.height,focus:e.focus,view:e.view,profile:{...entry.currentProfile},cssScale:e.cssScale},passed:false,snapshot:s};entry.frames.push(frame);try{



    validate(s,e,revision);frame.controls=await page.locator('#tree-labels-'+renderer+' .kartis-datum').evaluateAll(ns=>ns.map(n=>({text:n.textContent,html:n.outerHTML})));const controls=e.raw.filter(raw=>raw.label!=='');assert.equal(frame.controls.length,controls.length);for(const raw of controls){const n=e.nodes[e.raw.indexOf(raw)],allowed=[raw.label+': '+n.value];if(n.value===0)allowed.push(raw.label+': -0');assert.equal(frame.controls.filter(c=>allowed.includes(c.text)).length,1,'one original canonical business control; label components do not fabricate another');}



    const dom=await page.locator('#tree-labels-'+renderer).evaluate((root,expectedRows)=>[...root.querySelectorAll('.tree-label-component')].map(n=>{const m=n.textContent.match(/^(.*)\|count=(\d+)\|focus=(true|false)\|born=(\d+)$/s);if(!m)throw Error('actual component text format');const data=JSON.parse(m[1]),slot=n.closest('.kartis-plot-widget-slot'),clip=slot.parentElement,css=getComputedStyle(slot),b=n.getBoundingClientRect(),want=expectedRows.find(row=>row.key===data.key);let expectedMatrix=null;if(want?.transform){const t=want.transform.matrix,v=want.visible||want.rect,control=document.createElement('div');control.style.cssText='position:fixed;visibility:hidden;pointer-events:none;';control.style.transform='matrix('+[t[0],t[1],t[2],t[3],t[4]-v[0],t[5]-v[1]].join(',')+')';document.body.appendChild(control);expectedMatrix=getComputedStyle(control).transform;control.remove();}if(!window.labelIds.has(n))window.labelIds.set(n,window.labelNextId++);return{key:data.key,data,identity:window.labelIds.get(n),count:Number(m[2]),focus:m[3]==='true',born:Number(m[4]),rect:[b.x,b.y,b.width,b.height],carrier:{matrix:css.transform,expectedMatrix,width:Number.parseFloat(css.width),height:Number.parseFloat(css.height),origin:css.transformOrigin,pointerEvents:css.pointerEvents,classes:clip.className,inert:clip.inert},connected:n.isConnected,actualFocused:document.activeElement===n};}),e.rows);frame.dom=dom;assert.deepEqual(dom.map(d=>d.key).sort(),e.rows.map(r=>r.key).sort());



    const box=await surface(renderer).boundingBox();frame.surfaceBox=box;frame.rendererAttribute=await surface(renderer).getAttribute('data-renderer');assert.equal(frame.rendererAttribute,renderer);



    for(const row of e.rows){const actual=dom.find(d=>d.key===row.key);assert.equal(actual.born,revision);assert(actual.connected);validateData(actual.data,e,row);const invisible=!row.visible;if(invisible){assert(actual.rect[2]===0&&actual.rect[3]===0);continue;}const want=[box.x+row.rect[0]*box.width/e.width,box.y+row.rect[1]*box.height/e.height,row.rect[2]*box.width/e.width,row.rect[3]*box.height/e.height];assert(actual.rect.every((v,i)=>Math.abs(v-want[i])<=1/32),'actual transformed Glory child rect '+row.key);if(row.role==='label'){assert.equal(actual.carrier.pointerEvents,'none');assert.equal(actual.carrier.inert,!row.interactive);if(row.transform){assert(actual.carrier.matrix.startsWith('matrix('));equal([actual.carrier.width,actual.carrier.height],[48,18],'local measured box');assert.equal(actual.carrier.matrix,actual.carrier.expectedMatrix,'actual CSS affine matrix matches independent browser CSSOM serialization');}}}



    frame.native=await surface(renderer).evaluate((root,{renderer,phase,dpr,ordered,fallback,view,width,focus})=>{const text=[...root.querySelectorAll('svg text')].map(n=>({text:n.textContent,x:Number(n.getAttribute('x')),y:Number(n.getAttribute('y')),rotation:n.getAttribute('transform'),anchor:n.getAttribute('text-anchor'),fill:getComputedStyle(n).fill,fontSize:getComputedStyle(n).fontSize,fontFamily:getComputedStyle(n).fontFamily,fontWeight:getComputedStyle(n).fontWeight}));const canvases=[...root.querySelectorAll('canvas')].filter(c=>c.width>0&&c.height>0);const source=canvases.map(c=>({size:[c.width,c.height],png:c.toDataURL('image/png'),calls:window.labelCanvasCalls.get(c)||[]}));const buffers=canvases.map(c=>({width:c.width,rgba:c.getContext('2d').getImageData(0,0,c.width,c.height).data})),pixel=(image,x,y)=>Array.from(image.rgba.subarray(4*(y*image.width+x),4*(y*image.width+x)+4));const omission=[];if(renderer==='canvas'&&phase===0&&width===720&&focus===null&&view.every((v,i)=>v===[1,0,0][i]))for(let plane=0;plane<canvases.length;plane++){let max=0,pixels=0;for(let y=166*dpr;y<185*dpr;y++)for(let x=330*dpr;x<390*dpr;x++){const a=pixel(buffers[plane],x,y),expected=ordered?[0,0,0,0]:[255,255,255,255];max=Math.max(max,...a.map((v,i)=>Math.abs(v-expected[i])));pixels++;}omission.push({plane,pixels,maxDelta:max});}let fallbackProof=null;if(renderer==='canvas'&&phase===0&&width===720&&view.every((v,i)=>v===[1,0,0][i])&&fallback){const reference=document.createElement('canvas');reference.lang='en';reference.width=720*dpr;reference.height=340*dpr;if(!ordered){reference.style.cssText='position:fixed;left:-10000px;top:0;visibility:hidden;pointer-events:none;';document.body.appendChild(reference);}const ctx=reference.getContext('2d');if(!ordered){ctx.fillStyle='white';ctx.fillRect(0,0,reference.width,reference.height);}ctx.setTransform(dpr,0,0,dpr,0,0);ctx.translate(...fallback.position);ctx.font='16px sans-serif';ctx.fontKerning='normal';ctx.textBaseline='alphabetic';ctx.textAlign='center';ctx.fillStyle='rgb(100,20,180)';ctx.fillText(fallback.text,0,0);const refBuffer={width:reference.width,rgba:ctx.getImageData(0,0,reference.width,reference.height).data};const roi=[fallback.position[0]-48,fallback.position[1]-15,96,19],samples=[];let maxDelta=0,ink=0,pixels=0;for(let y=Math.floor(roi[1]*dpr);y<Math.floor((roi[1]+roi[3])*dpr);y++)for(let x=Math.floor(roi[0]*dpr);x<Math.floor((roi[0]+roi[2])*dpr);x++){pixels++;const ref=pixel(refBuffer,x,y),values=buffers.map(image=>pixel(image,x,y)),paint=ordered?values.filter(v=>v[3]>0):values;if(ordered&&paint.length>1)throw Error('independent fallback glyph ROI has multiple native ink planes');const actual=paint[0]||(ordered?[0,0,0,0]:[255,255,255,255]);maxDelta=Math.max(maxDelta,...actual.map((v,i)=>Math.abs(v-ref[i])));if(ordered?ref[3]>180:ref[0]<180)ink++;if(samples.length<12&&(ordered?ref[3]>180:ref[0]<180))samples.push({index:[x,y],actual,reference:ref});}const referencePng=reference.toDataURL('image/png'),referenceConnected=reference.isConnected,referenceMetrics=ctx.measureText(fallback.text);reference.remove();fallbackProof={roi,maxDelta,ink,pixels,samples,language:'en',reference:referencePng,referenceConnected,referenceRemoved:!reference.isConnected,referenceEnvironment:ordered?'detached':'connected-hidden-offscreen',referenceFont:ctx.font,referenceTextWidth:referenceMetrics.width};}let emptyMaxDelta=0;if(phase===12)for(const image of buffers){const bytes=image.rgba;for(let i=0;i<bytes.length;i++)emptyMaxDelta=Math.max(emptyMaxDelta,Math.abs(bytes[i]-(ordered?0:255)));}return{text,source,omission,fallbackProof,emptyMaxDelta};},{renderer,phase:e.phase,dpr,ordered:entry.currentProfile.ordered,fallback:e.labels.find(l=>l.owner==='d')?.label??null,view:e.view,width:e.width,focus:e.focus});



    if(frame.native.fallbackProof){const proof=frame.native.fallbackProof,bytes=Buffer.from(proof.reference.split(',')[1],'base64'),file=`${name}-${dpr}-${entry.frames.length}-${renderer}-${label}-fallback-reference.png`;await writeFile(join(out,file),bytes,{flag:'wx'});proof.artifact={file,sha256:sha(bytes)};assert.equal(proof.referenceConnected,!entry.currentProfile.ordered,'independent reference matches declared backend connection environment');assert.equal(proof.referenceRemoved,true);assert.equal(proof.language,'en');assert(proof.ink>=8,'independent fallback native glyph has actual ink');assert(proof.maxDelta<=1,'actual native fallback glyph matches independent Canvas primitive RGBA');}if(e.phase===12)assert.equal(frame.native.emptyMaxDelta,0,'empty native source backing contains no old ink');if(e.raw.length&&renderer==='canvas')assert(frame.native.source.length>0,'populated native Canvas backend is actually present');const fallback=e.labels.filter(l=>l.owner==='d');if(renderer==='svg'){assert.deepEqual(frame.native.text.map(t=>t.text),fallback.map(l=>l.label.text));for(let i=0;i<fallback.length;i++){equal([frame.native.text[i].x,frame.native.text[i].y],fallback[i].label.position);assert.equal(frame.native.text[i].anchor,fallback[i].label.anchor.toLowerCase());assert.equal(frame.native.text[i].rotation,fallback[i].label.rotation===0?null:`rotate(${fallback[i].label.rotation} ${fallback[i].label.position[0]} ${fallback[i].label.position[1]})`);assert.equal(frame.native.text[i].fill,'rgb(100, 20, 180)');assert.equal(frame.native.text[i].fontSize,'16px');}}



    else{const allowed=new Set(fallback.map(l=>l.label.text));const calls=frame.native.source.flatMap(plane=>plane.calls);for(const call of calls)assert(allowed.has(call.text),'actual current source Canvas may only paint fallback labels');assert.deepEqual([...new Set(calls.map(call=>call.text))].sort(),[...allowed].sort(),'every expected fallback label must actually be drawn on a current source Canvas');for(const roi of frame.native.omission)assert(roi.maxDelta<=1,'native source-free old label-a glyph ROI remains empty behind the Glory child');}



    const shot=await captureViewport(page,surface(renderer)),shotFile=`${name}-${dpr}-${entry.frames.length}-${renderer}-${label}-viewport.png`;await writeFile(join(out,shotFile),shot.bytes,{flag:'wx'});frame.viewport={file:shotFile,sha256:sha(shot.bytes),geometry:shot.geometry};for(const[i,plane]of frame.native.source.entries()){const bytes=Buffer.from(plane.png.split(',')[1],'base64'),file=`${name}-${dpr}-${entry.frames.length}-${renderer}-${label}-native-${i}.png`;await writeFile(join(out,file),bytes,{flag:'wx'});plane.artifact={file,sha256:sha(bytes)};}const pixels=[];for(const row of e.rows.filter(r=>r.role==='label'))for(const[kind,local]of[['body',[30,12]],['dot',[8,5]]]){const p=localPoint(row,local);if(!contains(row.visible,p,3))continue;const color=kind==='dot'?[255,220,0,255]:row.active===true?[0,100,255,255]:[100,20,180,255],want=e.phase===11&&entry.currentProfile.ordered&&row.key==='tree-label:a'&&kind==='dot'?[20,180,220,255]:color;const actual=rgbaAtLogical(shot,{point:p,size:[e.width,e.height]});pixels.push({key:row.key,kind,point:p,actual,expected:want});assert(actual.rgba.every((v,i)=>Math.abs(v-want[i])<=1),'real transformed Glory '+row.key+'/'+kind+' pixel '+actual.rgba+' vs '+want);}if(e.phase===12)for(const point of[[80,80],[360,170],[640,280]]){const actual=rgbaAtLogical(shot,{point,size:[e.width,e.height]});pixels.push({key:null,kind:'empty-source',point,actual,expected:[255,255,255,255]});assert(actual.rgba.every(v=>v===255),'empty viewport clears old component and source ink');}frame.pixels=pixels;



    const probes=JSON.parse(await api('probes',renderer));frame.probeCount=probes.length;frame.probeRange=[entry.probeCursor,probes.length];frame.probes=probes.slice(entry.probeCursor);for(const p of probes.slice(entry.probeCursor)){assert(!p.error,'Scope owner snapshot must remain readable');const owners=entry.models.filter(m=>{try{equal(p.owner.raw,m.raw);equal(p.owner.nodes,m.nodes);equal(p.owner.links,m.links);equal(p.owner.activity,m.activity);equal(p.owner.plot,m.plot);equal(p.owner.labels.map(l=>({index:l.index,owner:l.owner,label:l.label})),m.labels);return true;}catch{return false;}});assert(owners.length>0,'candidate/accepted observation owner is independently authored');const membership=owners.map(m=>m.rows.some(r=>r.key===p.key));assert(membership.every(v=>v===membership[0]),'authored owner models agree about selected-role membership');const independentlyTentative=p.born!==p.revision||!membership[0];assert.equal(p.tentative,independentlyTentative,'candidate qualification is revision plus independent owner-role membership');if(independentlyTentative){const candidates=entry.models.filter(m=>{const row=m.rows.find(r=>r.key===p.key);if(!row)return false;try{validateData(p.child,m,row);return true;}catch{return false;}});assert(candidates.length>0,'tentative child is a complete independently authored candidate, not accepted evidence');frame.candidateObservations??=[];frame.candidateObservations.push(p);continue;}const matching=entry.models.filter(m=>{try{equal(p.owner.raw,m.raw);equal(p.owner.nodes,m.nodes);equal(p.owner.links,m.links);equal(p.owner.activity,m.activity);equal(p.owner.labels.map(l=>({index:l.index,owner:l.owner,label:l.label})),m.labels);assert.deepEqual(Object.keys(p.rows).sort(),m.rows.map(r=>r.key).sort());for(const row of m.rows)validateData(p.rows[row.key],m,row);return true;}catch{return false;}});assert(matching.length>=1,'accepted Scope observation belongs to independently authored frame');const model=matching.at(-1);assert.deepEqual(Object.keys(p.rows).sort(),model.rows.map(r=>r.key).sort());for(const row of model.rows)validateData(p.rows[row.key],model,row);assert.deepEqual(p.child,p.rows[p.key],'the effect own child is the same accepted row as allRows');}entry.probeCursor=probes.length;



    frame.passed=true;return{snapshot:s,dom};



   }catch(error){frame.error=error.stack;throw error;}finally{const file=`frames/${name}-${dpr}-${entry.frames.length}-${renderer}-${label}.json`,bytes=Buffer.from(JSON.stringify(frame,null,2));await writeFile(join(out,file),bytes,{flag:'wx'});entry.frames[entry.frames.length-1]={label,renderer,passed:frame.passed,error:frame.error,artifact:file,sha256:sha(bytes)};}}



   for(const profile of profiles){entry.profiles.push(profile);entry.currentProfile=profile;for(const renderer of['svg','canvas']){



    await page.mouse.move(1550,20);await api('mount',renderer,profile.picking,profile.ordered);await settle(renderer);await surface(renderer).scrollIntoViewIfNeeded();entry.models=[];entry.probeCursor=0;let revision=0;



    const model=(phase,width=720,focus=null,view=[1,0,0],cssScale=[1,1],height=340)=>{const e={...expected(phase,width,focus,view,height),phase,width,height,focus,view,cssScale};entry.models.push(e);return e;};



    try{



     const baseline=await capture(renderer,model(0),revision,'initial');const hoverBox=await surface(renderer).boundingBox();await page.mouse.move(...[hoverBox.x+656*hoverBox.width/720,hoverBox.y+106.4*hoverBox.height/340].map(Math.round));await settle(renderer);const hovered=await capture(renderer,model(0,720,'c'),revision,'trusted-hover-c');assert.equal(hovered.snapshot.accepted.activity.focus,'c');await page.mouse.move(1550,20);await settle(renderer);await capture(renderer,model(0),revision,'trusted-leave');const a=page.locator('#tree-labels-'+renderer+' .tree-label-component').filter({hasText:'"key":"tree-label:a"'});await a.evaluate(n=>n.focus({preventScroll:true}));await page.keyboard.press('Enter');await settle(renderer);const focused=await capture(renderer,model(0),revision,'native-enter');assert.equal(focused.dom.find(d=>d.key==='tree-label:a').count,1,'trusted Enter changes actual retained local state');



     for(const phase of[1,2,3,4,5,6,7,8,9,10,11,12]){await page.mouse.move(1550,20);await api('set',renderer,phase);await settle(renderer);const actual=await capture(renderer,model(phase),revision,'phase-'+phase);if(phase<=4){const a=actual.dom.find(d=>d.key==='tree-label:a');assert.equal(a.identity,baseline.dom.find(d=>d.key==='tree-label:a').identity,'same source key/revision retains actual child across data/reorder/rotation');assert.equal(a.count,1);assert.equal(a.focus,true);assert.equal(a.actualFocused,true,'actual DOM focus remains on the same retained child');}}



     await api('set',renderer,0);await settle(renderer);const reset=await capture(renderer,model(0),revision,'restored');const beforeIdle=await snap(renderer);await settle(renderer);const idle=await snap(renderer);assert.equal(idle.diagnostics.builds,beforeIdle.diagnostics.builds);assert.deepEqual(idle.accepted,beforeIdle.accepted);assert.equal(idle.state.rafPending,false);



     const application=page.locator('#tree-labels-'+renderer+' .tree-label-component').filter({hasText:'"key":"tree-label:a"'});const passive=await application.evaluate(n=>{const r=n.getBoundingClientRect(),point=[r.x+r.width*.625,r.y+r.height*2/3];return{pointer:getComputedStyle(n).pointerEvents,hit:n.contains(document.elementFromPoint(...point)),point};});assert.equal(passive.pointer,'none');assert.equal(passive.hit,false,'default label subtree is not a native pointer target');const applicationPointerStyle=await page.addStyleTag({content:'#tree-labels-'+renderer+' .tree-label-component{pointer-events:auto}'});await page.evaluate(()=>{window.labelClicks=[];window.labelClickListener=e=>window.labelClicks.push({trusted:e.isTrusted,type:e.type,targetClass:e.target.className});window.addEventListener('click',window.labelClickListener,true);});let activeBox=await application.boundingBox();await page.mouse.move(Math.round(activeBox.x+activeBox.width*.625),Math.round(activeBox.y+activeBox.height*2/3));await settle(renderer);activeBox=await application.boundingBox();const clickEligibility=await application.evaluate(n=>{const r=n.getBoundingClientRect();return{pointer:getComputedStyle(n).pointerEvents,hit:n.contains(document.elementFromPoint(r.x+r.width*.625,r.y+r.height*2/3)),style:n.getAttribute('style')};});assert.equal(clickEligibility.pointer,'auto');assert.equal(clickEligibility.hit,true);await page.mouse.click(Math.round(activeBox.x+activeBox.width*.625),Math.round(activeBox.y+activeBox.height*2/3));await settle(renderer);const opted=await capture(renderer,model(0,720,profile.picking===1?'a':null),revision,'application-pointer-optin');const clicks=await page.evaluate(()=>{window.removeEventListener('click',window.labelClickListener,true);return window.labelClicks;});entry.applicationPointerOptIn??=[];entry.applicationPointerOptIn.push({renderer,provenance:'Application installs a persistent stylesheet pointer-events:auto rule; native mouse click is trusted.',defaultBefore:passive,clickEligibility,clicks,actualClickedChild:opted.dom.find(d=>d.key==='tree-label:a'),actualSelected:opted.snapshot.state.selected});assert(clicks.some(e=>e.trusted));assert.equal(opted.dom.find(d=>d.key==='tree-label:a').count,1);assert.equal(opted.snapshot.state.selected,null,'application component activation does not invent a source label datum');await applicationPointerStyle.evaluate(n=>n.remove());await page.mouse.move(1550,20);await settle(renderer);await capture(renderer,model(0),revision,'application-pointer-default-restored');const passiveAgain=await application.evaluate(n=>{const r=n.getBoundingClientRect();return{pointer:getComputedStyle(n).pointerEvents,hit:n.contains(document.elementFromPoint(r.x+r.width*.625,r.y+r.height*2/3))};});assert.equal(passiveAgain.pointer,'none');assert.equal(passiveAgain.hit,false);



     const resizeControl=await page.evaluate(()=>{const control=document.createElement('div');control.style.cssText='position:fixed;pointer-events:none;visibility:hidden;width:820px;aspect-ratio:720 / 340;padding:0;border:0;';document.body.appendChild(control);const css=getComputedStyle(control),result={requestedWidth:820,authoredAspect:[720,340],heightCss:css.height,height:Number.parseFloat(css.height)};control.remove();return result;});assert(Number.isFinite(resizeControl.height)&&Math.abs(resizeControl.height-820*340/720)<=1/32);entry.resizeControl=resizeControl;model(0,820);await api('width',renderer,820);await settle(renderer);await capture(renderer,model(0,820,null,[1,0,0],[1,1],resizeControl.height),revision,'owner-resize-820');model(0,720,null,[1,0,0],[1,1],resizeControl.height);await api('width',renderer,720);await settle(renderer);await capture(renderer,model(0),revision,'owner-resize-reset');const beforeCss=await snap(renderer);await page.locator('#tree-labels-'+renderer).evaluate(n=>n.style.transform='scale(1.25,0.8)');await settle(renderer);const cssScaled=await capture(renderer,model(0,720,null,[1,0,0],[1.25,.8]),revision,'nonuniform-css-scale');assert.deepEqual(cssScaled.snapshot.accepted,beforeCss.accepted);assert.equal(cssScaled.snapshot.diagnostics.builds,beforeCss.diagnostics.builds,'CSS ancestor scale does not rebuild Tree layout');await page.locator('#tree-labels-'+renderer).evaluate(n=>n.style.removeProperty('transform'));await settle(renderer);await api('zoom',renderer,true);await settle(renderer);await capture(renderer,model(0,720,null,[1.1,320-320*1.1,130-130*1.1]),revision,'public-camera-zoom');await api('zoom',renderer,false);await settle(renderer);await capture(renderer,model(0),revision,'public-camera-reset');



     await api('revision',renderer,7);revision=7;await settle(renderer);const revised=await capture(renderer,model(0),revision,'revision-7');assert.notEqual(revised.dom.find(d=>d.key==='tree-label:a').identity,reset.dom.find(d=>d.key==='tree-label:a').identity);assert.equal(revised.dom.find(d=>d.key==='tree-label:a').count,0);



     for(const kind of[1,2,3,4,5]){const before=await snap(renderer),beforePaint=await witness(renderer),result=await page.evaluate(([r,kind])=>{try{return{accepted:true,value:window.hostFixture.tree_labels_failure(r,kind)};}catch(error){if(error instanceof TypeError||error instanceof WebAssembly.RuntimeError)throw error;return{accepted:false,error:String(error),errorClass:error?.constructor?.name??typeof error};}},[renderer,kind]);assert.equal(result.accepted,false,'authored candidate must actually reject');assert.equal(result.errorClass,'String');const reasons={1:'Tree label builder rejected',2:'Tree label placement rejected',3:'invalid measured text size',4:'Tree label factory rejected',5:'Tree label child rejected'};assert(result.error.includes(reasons[kind]),'exact authored rejection kind '+kind+': '+result.error);const failed=await snap(renderer);assert.deepEqual(failed.accepted,before.accepted);assert.deepEqual(failed.rows,before.rows);assert.equal(failed.state.revision,before.state.revision);const afterPaint=await witness(renderer);const rejectFile=`${name}-${dpr}-p${profile.id}-${renderer}-reject-${kind}.json`;await writeFile(join(out,rejectFile),JSON.stringify({kind,result,before,failed,beforePaint,afterPaint},null,2),{flag:'wx'});assert.deepEqual(afterPaint,beforePaint,'rejection preserves complete actual DOM/local state/focus/sourceSVG/nativeCanvas frame');await api('recover',renderer);revision=0;await settle(renderer);await capture(renderer,model(0),revision,'recover-'+kind);}



    }finally{await api('stop',renderer);}



   }}



   assert.deepEqual(errors,[]);entry.passed=true;



  }catch(error){entry.error=error.stack;console.log(JSON.stringify({name,dpr,passed:false,error:error.stack}));}finally{await context.close();}



 }}finally{await browser.close();}}



}finally{await new Promise(done=>server.close(done));report.provenance.end=await hashes();assert.deepEqual(report.provenance.end,start,'source/package/driver fence unchanged');report.passed=report.contexts.length===engines.length*dprs.length&&report.contexts.every(c=>c.passed);await writeFile(join(out,'report.json'),JSON.stringify(report,null,2),{flag:'wx'});}



console.log(JSON.stringify({passed:report.passed,contexts:report.contexts.length,report:join(out,'report.json')}));if(!report.passed)process.exitCode=1;




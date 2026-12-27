import {choose} from './picker-test-helpers.mjs';
// Independent public-explorer checks: actual controls, renderers and Rust springs.
import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {createHash} from 'node:crypto';
import {readFile, mkdir, writeFile} from 'node:fs/promises';
import {dirname, resolve, extname, sep} from 'node:path';
import {fileURLToPath} from 'node:url';
import {chromium} from 'playwright';
import {checkBrowserPresentation} from './presentation-acceptance.mjs';
import {checkHoverPainting} from './hover-acceptance.mjs';
import {checkChangePainting} from './change-paint-acceptance.mjs';
import {checkVisualControls} from './visual-controls-acceptance.mjs';
import {checkRetargeting} from './retarget-acceptance.mjs';
import {checkRankMotion} from './rank-motion-acceptance.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const flags = Object.fromEntries(process.argv.slice(2).map(arg => {
  const split = arg.indexOf('=');
  assert(split > 2, 'Use --name=value arguments');
  return [arg.slice(2, split), arg.slice(split + 1)];
}));
const suite = flags.suite ?? 'all';
assert(['all','catalogue','controls','motion','retarget-layout','retarget-presentation'].includes(suite),
  `Unknown --suite=${suite}`);
const runs = name => suite === 'all' || suite === name;
const suiteDirectory = suite === 'all' ? 'explorer' : `explorer-${suite}`;
const out = resolve(flags.out ?? resolve(here, 'verification', suiteDirectory));
await mkdir(out, {recursive:true});
const report = {suite, passed:false, checks:[], charts:[], motions:[], errors:[], networkErrors:[], analytics:[], runtimeAssets:[]};
const sha = text => createHash('sha256').update(text).digest('hex');
let server, browser, page;
const checked = name => report.checks.push(name);
const snapshot = () => page.evaluate(() => {
  const value = window.kartisExplorer.snapshot();
  return typeof value === 'string' ? JSON.parse(value) : value;
});
const settle = async () => {
  await page.waitForFunction(() => {
    const raw = window.kartisExplorer?.snapshot();
    const value = typeof raw === 'string' ? JSON.parse(raw) : raw;
    return value?.active && !value.animating && value.pending === 0;
  }, null, {timeout:25000});
  await page.evaluate(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))));
  const state = await snapshot();
  assert.deepEqual(state.errors, [], 'Rust browser owner errors');
  return state;
};
const geometry = () => page.locator('#chart-stage .kartis-surface > svg').evaluate(svg =>
  [...svg.querySelectorAll('path,rect,circle,ellipse,line,polyline,polygon')].map(node =>
    [node.tagName, node.getAttribute('data-id'), ...['d','x','y','cx','cy','r','rx','ry','width','height','points','x1','x2','y1','y2','transform'].map(key => node.getAttribute(key))]));
const paint = () => page.locator('#chart-stage .kartis-surface > canvas').evaluate(async canvas => {
  const pixels = canvas.getContext('2d').getImageData(0,0,canvas.width,canvas.height).data;
  const baseline = [...pixels.slice(0,4)];
  let changed = 0;
  for (let i=0; i<pixels.length; i+=4) if ([0,1,2,3].some(k => pixels[i+k] !== baseline[k])) changed++;
  const digest = await crypto.subtle.digest('SHA-256', pixels);
  return {width:canvas.width,height:canvas.height,changed,sha256:[...new Uint8Array(digest)].map(v=>v.toString(16).padStart(2,'0')).join('')};
});
const select = async slug => {
  // Exercise the visible navigation rather than a diagnostic mount function.
  await page.locator(`#chart-nav [data-slug="${slug}"]`).click();
  await page.waitForFunction(slug => {
    const raw = window.kartisExplorer.snapshot();
    return (typeof raw === 'string' ? JSON.parse(raw) : raw).slug === slug;
  }, slug);
  return settle();
};
try {
  let url = flags.url;
  if (!url) {
    const dist = resolve(here, 'dist');
    const types = {'.html':'text/html','.js':'text/javascript','.css':'text/css','.json':'application/json','.svg':'image/svg+xml','.wasm':'application/wasm','.txt':'text/plain'};
    server = createServer(async (request,response) => {
      try {
        const pathname = decodeURIComponent(new URL(request.url,'http://local').pathname);
        const file = resolve(dist,'.'+(pathname==='/'?'/index.html':pathname));
        if (!file.startsWith(dist+sep)) { response.writeHead(403).end(); return; }
        response.writeHead(200,{'Content-Type':types[extname(file)]??'application/octet-stream','Cache-Control':'public, max-age=0, must-revalidate, no-transform'}).end(await readFile(file));
      } catch { response.writeHead(404).end(); }
    });
    await new Promise(r=>server.listen(0,'127.0.0.1',r));
    url = `http://127.0.0.1:${server.address().port}`;
  }
  report.url = url;
  browser = await chromium.launch({headless:true});
  report.browser = browser.version();
  page = await browser.newPage({viewport:{width:1440,height:1050},acceptDownloads:true,reducedMotion:'reduce'});
  const headers = {};
  page.on('pageerror',error=>report.errors.push(String(error)));
  page.on('console',message=>{if(message.type()==='error') report.errors.push(message.text());});
  page.on('request',request=>{
    if(/cloudflareinsights|\/cdn-cgi\/(rum|beacon)/i.test(request.url())) report.analytics.push(request.url());
    if(/\.(js|css|wasm)$/.test(new URL(request.url()).pathname)) report.runtimeAssets.push(request.url());
  });
  page.on('requestfailed',request=>report.networkErrors.push({url:request.url(),error:request.failure()?.errorText}));
  page.on('response',response=>{
    if(response.status()>=400) report.networkErrors.push({url:response.url(),status:response.status()});
    if(['document','script','stylesheet','fetch'].includes(response.request().resourceType())) headers[response.url()]=response.headers()['cache-control']??'';
  });
  await page.goto(url);
  await page.waitForFunction(()=>window.kartisExplorer?.catalog?.length>=35);
  const catalog = await page.evaluate(()=>window.kartisExplorer.catalog);
  const buildResponse=await page.request.get(new URL('build.json',url).href);
  assert(buildResponse.ok());
  const buildManifest=await buildResponse.json();
  assert.match(buildManifest.asset_revision,/^[a-f0-9]{64}$/,'content-derived runtime asset revision');
  report.assetRevision=buildManifest.asset_revision;
  for(const asset of report.runtimeAssets) assert(new URL(asset).pathname.startsWith(`/assets/${report.assetRevision}/`),`versioned runtime asset: ${asset}`);
  checked('content-versioned HTML entry points and complete JS/CSS/WASM module graph');
  assert.equal(catalog.length,35);
  assert.equal(new Set(catalog.map(chart=>chart.slug)).size,35);
  const required = ['line','area','bar','scatter','radar','stream','bump','area-bump','marimekko','parallel-coordinates','pie','radial-bar','polar-bar','waffle','funnel','tree','treemap','sunburst','circle-packing','icicle','chord','sankey','network','choropleth','geo-map','heatmap','boxplot','bullet','calendar','time-range','swarm','voronoi','delaunay','contour','density'];
  assert.deepEqual(catalog.map(chart=>chart.slug).sort(),required.sort());
  if (runs('catalogue')) {
    assert.equal(await page.locator('#catalog-grid .catalog-card').count(),35);
    const lastCard = page.locator('#catalog-grid .catalog-card').last();
    assert.equal(await lastCard.locator('svg').count(), 0);
    const firstCard = page.locator('#catalog-grid .catalog-card').first();
    await firstCard.scrollIntoViewIfNeeded();
    await firstCard.locator('.thumbnail > svg').waitFor();
    const original = await firstCard.locator('.thumbnail').innerHTML();
    await page.locator('#theme-toggle').click();
    await page.locator('#search').fill(await lastCard.getAttribute('data-slug'));
    await lastCard.scrollIntoViewIfNeeded();
    await lastCard.locator('.thumbnail > svg').waitFor();
    assert.equal(await lastCard.getAttribute('data-preview-theme'), await page.locator('html').getAttribute('data-theme'));
    await page.locator('#search').fill('');
    await firstCard.scrollIntoViewIfNeeded();
    await page.waitForFunction(old => document.querySelector('.catalog-card .thumbnail').innerHTML !== old, original);
    await page.locator('#theme-toggle').click();
    for (const slug of required) {
      const card = page.locator(`#catalog-grid .catalog-card[data-slug="${slug}"]`);
      await card.scrollIntoViewIfNeeded();
      await card.locator('.thumbnail > svg').waitFor();
    }
    assert.equal(await page.locator('script[src*="cloudflareinsights"],script[data-cf-beacon]').count(),0);
    assert.equal(await page.locator('#auto-demo').getAttribute('aria-pressed'),'false','OS reduced motion disables automatic demo');
    checked('35 distinct chart families, Rust SVG thumbnails and reduced-motion initial state');
    await page.locator('#category-list [data-category="Network"]').click();
    await page.locator('#category-list [data-category="Network"][aria-pressed="true"]').waitFor();
    const shown = page.locator('#catalog-grid .catalog-card:visible');
    assert.equal(await shown.count(), 3);
    const sankey = page.locator('.card-sankey .thumbnail svg');
    const thumbnail = await sankey.elementHandle();
    await page.locator('#list-view').click();
    assert.equal(await page.locator('#list-view').getAttribute('aria-pressed'), 'true');
    assert.equal(await page.locator('#grid-view').getAttribute('aria-pressed'), 'false');
    assert.equal(await shown.count(), 3);
    assert(await sankey.evaluate((svg, old) => svg === old, thumbnail));
    await page.keyboard.press('/');
    await page.keyboard.type('sankey');
    assert.equal(await shown.count(), 1);
    await page.keyboard.press('Enter');
    await settle();
    assert.equal((await snapshot()).slug, 'sankey');
    assert.equal(await page.evaluate(() => document.activeElement.id), 'chart-title');
    await page.locator('#all-charts').click();
    assert.equal(await page.locator('#search').inputValue(), '');
    assert.equal(await shown.count(), catalog.length);
    assert.equal(await page.locator('#list-view').getAttribute('aria-pressed'), 'true');
    await page.locator('#search').fill('not-a-chart');
    assert(await page.locator('#nav-empty').isVisible());
    assert(await page.locator('#no-results').isVisible());
    await page.locator('#search').press('Escape');
    await page.locator('#grid-view').click();
    assert.equal(await page.locator('#grid-view').getAttribute('aria-pressed'), 'true');
    assert.equal(await shown.count(), catalog.length);
    checked('gallery layouts preserve thumbnails and filters, keyboard search opens a chart and All charts resets filters');
    await page.locator('#search').fill('sankey');
    assert.equal(await page.locator('#catalog-grid .catalog-card:visible').count(),1);
    await page.locator('#search').fill('');
    await page.locator('#catalog-grid [data-slug="line"]').click();
    await settle();
    checked('search and catalogue-card navigation');
    await select('bar');
    await page.goBack();
    await page.waitForFunction(()=>window.kartisExplorer.snapshot().slug==='line');
    await settle();
    checked('browser Back restores the previously selected chart');

    await page.locator('[data-tab="data"]').click();
    await page.locator('#edit-data').click();
    const editor = page.locator('#data-editor');
    const originalData = await editor.inputValue();
    await editor.fill('{invalid draft');
    await page.locator('[data-tab="code"]').click();
    await page.locator('[data-code-mode="glory"]').click();
    const mountCode = await page.locator('#code-output').textContent();
    assert.match(mountCode, /mount_chart\(root: web_sys::Element, scene: Scene\)/);
    assert.match(mountCode, /BrowserChart::mount\(root, scene, options\)/);
    await page.locator('[data-code-mode="core"]').click();
    await page.locator('[data-tab="data"]').click();
    assert.equal(await editor.inputValue(), '{invalid draft');
    await page.locator('#apply-data').click();
    await page.locator('#data-error').waitFor({state:'visible'});
    assert.equal(await editor.inputValue(), '{invalid draft');
    const customData = [{id:'Custom', data:[{x:0,y:5},{x:1,y:15}]}];
    await editor.fill(JSON.stringify(customData));
    await page.locator('#apply-data').click();
    await page.locator('#data-error').waitFor({state:'hidden'});
    assert.deepEqual(await page.evaluate(()=>window.kartisExplorer.input()), customData);
    await page.locator('#reset-data').click();
    assert.equal(await editor.inputValue(), originalData);
    await page.locator('#edit-data').click();
    checked('JSON drafts survive tab changes and validation until explicitly reset');

    // Every named family must have real SVG geometry, authored data and painted Canvas.
    for(const chart of catalog) {
      await select(chart.slug);
      await page.locator('#renderer-svg').click();
      await settle();
      assert.equal(await page.locator('#chart-stage .kartis-surface > svg').count(),1);
      assert.equal(await page.locator('#chart-stage .kartis-surface').count(),1,'one live owner');
      const before = await geometry();
      const inkBefore = await page.locator('#chart-stage .kartis-surface > svg').evaluate(node=>node.outerHTML);
      assert(before.length>0,`${chart.slug} SVG geometry`);
      await page.locator('[data-tab="data"]').click();
      const dataBefore = await page.locator('#data-output').textContent();
      assert.doesNotThrow(()=>JSON.parse(dataBefore),`${chart.slug} input JSON`);
      await page.locator('[data-tab="code"]').click();
      assert((await page.locator('#code-output').textContent()).trim().length>10,`${chart.slug} core API call`);
      await page.locator('[data-tab="chart"]').click();
      await page.locator('#new-data').click();
      const state = await settle();
      const after = await geometry();
      const inkAfter = await page.locator('#chart-stage .kartis-surface > svg').evaluate(node=>node.outerHTML);
      assert.notEqual(inkBefore,inkAfter,`${chart.slug} actual SVG ink update`);
      const input = await page.evaluate(()=>window.kartisExplorer.input());
      const dataAfter = typeof input==='string'?JSON.parse(input):input;
      assert.notDeepEqual(JSON.parse(dataBefore),dataAfter,`${chart.slug} real input update`);
      assert.notEqual(await page.evaluate(()=>window.kartisExplorer.targetSvg()),'',`${chart.slug} exportable author scene`);
      await page.locator('#renderer-canvas').click();
      await settle();
      const canvas = await paint();
      assert(canvas.changed>20,`${chart.slug} actual Canvas paint`);
      assert.equal(await page.locator('#chart-stage .kartis-surface').count(),1);
      report.charts.push({slug:chart.slug,marks:state.marks,svgBefore:sha(JSON.stringify(before)),svgAfter:sha(JSON.stringify(after)),inputChanged:true,canvas});
      console.log(JSON.stringify({chart:chart.slug,renderers:['svg','canvas'],passed:true}));
    }
    checked('all 35 families: actual SVG, authored input updates, core API panel and painted Canvas');

    // Controls must change real layout geometry, rather than presentation text.
    for(const slug of ['line','bar','pie','tree']) {
      await select(slug); await page.locator('#renderer-svg').click(); await settle();
      const variants = await page.locator('#variant-select option:not([data-gly-placeholder])').evaluateAll(nodes=>nodes.map(node=>node.value));
      assert(variants.length>=2,`${slug} configurable layout`);
      const outcomes=[];
      for(const variant of variants) {
        await choose(page.locator('#variant-select'), variant); await settle();
        outcomes.push({variant,sha256:sha(JSON.stringify(await geometry()))});
      }
      assert.equal(new Set(outcomes.map(row=>row.sha256)).size,outcomes.length,`${slug} actual geometry for every variant`);
      (report.variants??=[]).push({slug,outcomes});
    }
    checked('Line, Bar, Pie and Tree options alter actual geometry');
  }

  if (!runs('catalogue')) {
    await page.locator('#catalog-grid [data-slug="line"]').click();
    await settle();
  }

  if (runs('controls')) {
    report.combinations = [];
    for(const {slug,variants,controls:allControls} of catalog) {
      const controls=allControls.filter(c=>c.group==='Layout');
      assert(variants.length >= 2, slug+' exposes layout options');
      if(slug!=='bump') assert.equal(controls.length,2,slug+' has two independent chart controls');
      await select(slug);
      const seed = (await snapshot()).seed;
      const exported = new Set();
      await page.locator('#renderer-canvas').click();
      await settle();
      const painted = new Set();
      for(const {value} of variants) {
        await choose(page.locator('#variant-select'), value);
        const state = await settle();
        assert.equal(state.variant,value);
        assert.equal(state.seed,seed);
        const defaultSvg = await page.evaluate(()=>window.kartisExplorer.targetSvg());
        const defaultPixels = (await paint()).sha256;
        exported.add(defaultSvg);
        painted.add(defaultPixels);
        if(!controls.length) continue;
        const [a,b] = controls;
        const svgStates = new Set([sha(defaultSvg)]);
        const canvasStates = new Set([defaultPixels]);
        // Walk both independent switches separately, together, then back to baseline.
        for(const [control,index] of [[a,1],[b,1],[a,0],[b,0]]) {
          await choose(page.locator('#chart-option-'+control.key), control.choices[index][0]);
          const updated = await settle();
          assert.equal(updated.seed,seed);
          assert.equal(updated.variant,value);
          const svg = await page.evaluate(()=>window.kartisExplorer.targetSvg());
          const pixels = (await paint()).sha256;
          svgStates.add(sha(svg));
          canvasStates.add(pixels);
          if(control===b && index===0) {
            assert.equal(sha(svg),sha(defaultSvg),slug+' restores the original SVG');
            assert.equal(pixels,defaultPixels,slug+' restores the original Canvas');
          }
        }
        assert.equal(svgStates.size,4,slug+'/'+value+' distinct SVG control combinations');
        assert.equal(canvasStates.size,4,slug+'/'+value+' distinct Canvas control combinations');
        report.combinations.push({slug,variant:value,count:4});
      }
      assert.equal(exported.size,variants.length,slug+' exports a distinct scene for each configuration');
      assert.equal(painted.size,variants.length,slug+' paints each configuration on Canvas');
    }
    checked('Every chart exposes distinct exported SVG and Canvas pixels for each configuration with the same dataset');
    checked('Independent controls combine and restore across every preset in SVG and Canvas');

    await select('bump');
    await choose(page.locator('#variant-select'), 'linear');
    await settle();
    const initialInk = (await paint()).sha256;
    await page.locator('#bump-width').press('ArrowRight');
    await settle();
    const wideInk = (await paint()).sha256;
    assert.notEqual(initialInk,wideInk);
    await page.locator('#bump-labels').uncheck(); await settle();
    assert.notEqual((await paint()).sha256,wideInk);
    assert.match(await page.locator('#code-output').textContent(),/options.style.width = 2\.5;[\s\S]*options.labels.end = false/);
    assert(await page.locator('#replay-entrance').isDisabled());
    await page.locator('#bump-width').press('ArrowLeft');
    await page.locator('#bump-labels').check();
    await settle();
    checked('Independent Bump line width and end labels alter actual paint and Rust code');

    report.visualControls=await checkVisualControls(page,catalog,select,settle,paint);
    checked('Axis, grid, palette and label controls change real SVG and Canvas output and restore it exactly');
    await select('line');
    await page.locator('#renderer-svg').click(); await settle();
    const download = page.waitForEvent('download'); await page.locator('#download-svg').click();
    const downloaded = await download;
    const downloadPath=resolve(out,'download.svg'); await downloaded.saveAs(downloadPath);
    assert((await readFile(downloadPath,'utf8')).includes('<svg'));
    checked('actual SVG download');
  }

  if (runs('motion')) {
    // Restore normal OS motion, then observe actual Rust spring frames in both backends.
    await page.emulateMedia({reducedMotion:'no-preference'});
    report.rankCurves = await checkRankMotion(page);
    checked('Bump lines and Area bump ribbons retain native cubics during data updates and interrupted curve changes');
    await page.locator('#animation-enabled').check();
    for(const renderer of ['svg','canvas']) {
      await select('bump');
      await page.locator('#renderer-'+renderer).click();
      await settle();
      const slider = page.locator('#spring-damping');
      await slider.focus();
      await slider.press('ArrowRight');
      const before = await settle();
      assert.match(before.preset,/^custom\//);
      const variants = await page.locator('#variant-select option:not([data-gly-placeholder])').evaluateAll(nodes=>nodes.map(node=>node.value));
      const next = variants.find(value=>value!==before.variant);
      const ink = () => renderer==='svg'
        ? page.locator('#chart-stage .kartis-surface > svg').evaluate(node=>node.innerHTML).then(sha)
        : paint().then(result=>result.sha256);
      for(const effect of ['layout','margins','entrance']) {
        const start = await ink();
        if(effect==='layout') await choose(page.locator('#variant-select'), next);
        if(effect==='margins') await page.locator('#plot-spacing').press('ArrowLeft');
        if(effect==='entrance') await page.locator('#replay-entrance').click();
        await page.waitForFunction(()=>window.kartisExplorer.snapshot().animating);
        const frames = new Set([start]);
        for(let i=0;i<5;i++) {
          await page.evaluate(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(done))));
          frames.add(await ink());
        }
        const end = await settle();
        frames.add(await ink());
        assert.equal(end.seed,before.seed);
        assert(frames.size>=3,renderer+' paints intermediate '+effect+' frames');
      }
    }
    checked('Bump layout, margin and entrance springs produce live SVG and Canvas frames with custom damping');
    for(const renderer of ['svg','canvas']) for(const slug of ['line','bar','pie','tree','funnel','circle-packing']) {
      await select(slug); await page.locator(`#renderer-${renderer}`).click(); await settle();
      await choose(page.locator('#spring-preset'), 'gentle'); await settle();
      const start = renderer==='svg'?sha(JSON.stringify(await geometry())):(await paint()).sha256;
      await page.locator('#new-data').click();
      await page.waitForFunction(()=>window.kartisExplorer.snapshot().animating,{},{timeout:3000});
      const frames=[];
      for(let i=0;i<6;i++) {
        await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
        frames.push(renderer==='svg'?sha(JSON.stringify(await geometry())):(await paint()).sha256);
      }
      const endState=await settle();
      const end=renderer==='svg'?sha(JSON.stringify(await geometry())):(await paint()).sha256;
      assert.notEqual(start,end,`${slug}/${renderer} changed final geometry or paint`);
      assert(new Set([start,...frames,end]).size>=3,`${slug}/${renderer} actual intermediate spring frames`);
      assert(!endState.animating);
      report.motions.push({slug,renderer,start,frames,end,settled:true});
    }
    checked('12 real Rust spring transitions: intermediate SVG geometry / Canvas pixels and final settlement');

    await select('bar'); await page.locator('#renderer-svg').click(); await settle();
    const retargetSeed=(await snapshot()).seed;
    await page.locator('#new-data').click();
    await page.waitForFunction(()=>window.kartisExplorer.snapshot().animating);
    await page.locator('#new-data').click();
    const retargeted=await settle();
    assert.equal(retargeted.seed,retargetSeed+2,'an active spring accepts a second real dataset');
    checked('retargeting a running spring preserves the newest authored dataset');
  }

  if (!runs('motion') && (runs('retarget-layout') || runs('retarget-presentation'))) {
    await page.emulateMedia({reducedMotion:'no-preference'});
  }

  if (runs('retarget-layout')) {
    report.interleaved = await checkRetargeting(page,select,settle,paint,catalog.map(chart=>chart.slug));
    checked('Config and data changes retarget in both orders and settle on the exact rendered target');
  }

  if (runs('retarget-presentation')) {
    report.paletteMotion=await checkRetargeting(page,select,settle,paint,catalog.map(chart=>chart.slug),'palette');
    checked('Palette and data changes interrupt active springs and settle on identical direct renders');
    report.decorationMotion=[];
    for(const [setting,slugs] of [
      ['axis-x',['line','bar','heatmap']], ['grid-x',['area']], ['grid-visible',['radar','geo-map']],
      ['label-mode',['pie','tree','sankey']], ['label-size',['bump']]
    ]) {
      report.decorationMotion.push(...await checkRetargeting(page,select,settle,paint,slugs,setting));
    }
    checked('Axis, grid and label updates retarget while data is moving');
  }

  if (runs('motion')) {
    report.browserPresentation=await checkBrowserPresentation(page,select,settle);
    checked('Native legend and tooltip settings respond to real pointer input in both renderers');
    report.hoverPainting=await checkHoverPainting(page,select,settle);
    checked('Moving between data marks updates outlines and tooltips with no base SVG mutations or Canvas draws');
    report.changePainting=await checkChangePainting(page);
    checked('Configuration, sparse and animated data updates retain unchanged plot ink and match complete independent renders');

    await select('bar'); await page.locator('#renderer-svg').click(); await settle();
    await page.locator('#auto-demo').click();
    assert.equal(await page.locator('#auto-demo').getAttribute('aria-pressed'),'true');
    const seed=(await snapshot()).seed;
    await page.waitForFunction(seed=>window.kartisExplorer.snapshot().seed!==seed,seed,{timeout:15000});
    await page.locator('#auto-demo').click(); await settle();
    const paused=(await snapshot()).seed;
    await page.waitForTimeout(5000);
    assert.equal((await snapshot()).seed,paused,'paused demo leaves authored dataset unchanged');
    await page.locator('#animation-enabled').uncheck();
    await page.locator('#new-data').click(); await settle();
    assert(!(await snapshot()).animating);
    checked('automatic data demo, pause and animation-off controls');

    await page.locator('#theme-toggle').click(); await settle();
    assert.equal((await snapshot()).theme,'dark');
    await page.screenshot({path:resolve(out,'desktop-dark.png'),fullPage:true});
    await page.locator('#theme-toggle').click(); await settle();
    await page.setViewportSize({width:390,height:844});
    await page.waitForFunction(()=>document.documentElement.scrollWidth<=innerWidth);
    await page.waitForFunction(()=>window.kartisExplorer.snapshot().width<=390);
    await settle();
    const mobile=await snapshot(); assert(mobile.width<=390&&mobile.width>=220);
    await page.locator('#menu-toggle').click();
    await page.waitForFunction(()=>document.querySelector('#sidebar').classList.contains('open'));
    await select('pie');
    await page.waitForFunction(()=>document.querySelector('#sidebar').getBoundingClientRect().right<=0);
    assert.equal(await page.locator('#menu-toggle').getAttribute('aria-expanded'),'false');
    assert.equal(await page.locator('#chart-title').textContent(),'Pie');
    await page.screenshot({path:resolve(out,'mobile.png'),fullPage:true});
    await page.setViewportSize({width:1440,height:1050}); await settle();
    await page.locator('#back-to-gallery').click();
    await page.evaluate(()=>scrollTo(0,0));
    await page.screenshot({path:resolve(out,'home-viewport.png')});
    await page.screenshot({path:resolve(out,'catalogue.png'),fullPage:true});
    checked('dark theme, responsive mobile chart relayout and catalogue return');
  }

  assert.deepEqual(report.errors,[]); assert.deepEqual(report.networkErrors,[]); assert.deepEqual(report.analytics,[]);
  if(flags.url) for(const [asset,value] of Object.entries(headers)) if(new URL(asset).origin===new URL(url).origin) assert(value.includes('no-transform'),`no-transform for ${asset}`);
  report.assetHeaders=headers;
  checked('no browser errors, failed requests or injected analytics; remote asset policy');
  report.passed=true;
} catch(error) {
  report.error=String(error.stack??error);
  if(page) {
    try{report.lastState=await snapshot();await page.screenshot({path:resolve(out,'failure.png'),fullPage:true});}catch{}
  }
} finally {
  await browser?.close(); if(server) await new Promise(r=>server.close(r));
  await writeFile(resolve(out,'report.json'),JSON.stringify(report,null,2)+'\n');
}
console.log(JSON.stringify({passed:report.passed,charts:report.charts.length,motions:report.motions.length,checks:report.checks,error:report.error,report:resolve(out,'report.json')},null,2));
if(!report.passed) process.exitCode=1;

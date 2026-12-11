import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {extname, resolve, sep} from 'node:path';
import {chromium, firefox, webkit} from 'playwright';

const [packagePath, engineName = 'chromium'] = process.argv.slice(2);
const engine = {chromium, firefox, webkit}[engineName];
assert(packagePath && engine, 'usage: node scripts/acceptance/data-controls-acceptance.mjs <package directory> [browser]');
const pkg = resolve(packagePath);
const server = createServer(async (request, response) => {
    try {
        const path = new URL(request.url, 'http://localhost').pathname;
        if (path === '/') {
            response.setHeader('Content-Type', 'text/html');
            response.end(`<!doctype html><meta charset="utf-8"><button id="start">Start</button>
                <div style="position:absolute;left:2000px;width:520px">
                    <div id="svg-root" style="width:520px;height:340px"></div>
                    <div id="canvas-root" style="width:520px;height:340px"></div>
                </div>
                <script type="module">
                import init, * as host from '/pkg/host.js';
                await init();
                window.host = host;
                </script>`);
            return;
        }
        assert(path.startsWith('/pkg/'));
        const file = resolve(pkg, path.slice(5));
        assert(file.startsWith(pkg + sep));
        const contents = await readFile(file);
        response.setHeader('Content-Type', extname(file) === '.wasm' ? 'application/wasm' : 'text/javascript');
        response.end(contents);
    } catch {
        response.writeHead(404).end();
    }
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
let browser;
try {
    browser = await engine.launch();
    const page = await browser.newPage({viewport: {width: 950, height: 850}});
    page.setDefaultTimeout(15000);
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    await page.goto(`http://127.0.0.1:${server.address().port}`);
    try {
        await page.waitForFunction(() => !!window.host);
    } catch (error) {
        throw new Error(errors.join("\n") || "WASM fixture did not initialize", {cause: error});
    }

    async function tabTo(control) {
        await control.waitFor({state: 'attached'});
        for (let count = 0; count < 24; count++) {
            await page.keyboard.press('Tab');
            if (await control.evaluate(node => node === document.activeElement)) return;
        }
        assert.fail('keyboard navigation did not reach the chart control');
    }

    await page.evaluate(() => {
        host.funnel_interaction_mount('keyboard', 0);
        host.funnel_interaction_operation('keyboard', 'legend', 1);
        host.funnel_interaction_operation('keyboard', 'tip', 1);
    });
    const funnel = page.locator('#funnel-interaction-keyboard');
    const funnelDatum = funnel.locator('[data-kartis-datum="funnel:s1"]');
    const funnelLegend = funnel.locator('[data-kartis-legend="funnel:s1"]');
    await page.locator('#start').focus();
    await tabTo(funnelDatum);
    assert.match(await funnelDatum.textContent(), /stage-0.*value=8\.0/);
    await page.waitForFunction(() => JSON.parse(host.funnel_interaction_snapshot('keyboard')).tooltip?.sourceIndex === 0);
    await page.keyboard.press('Enter');
    const funnelEvents = await page.evaluate(() => JSON.parse(host.funnel_interaction_take('keyboard')).events);
    assert(funnelEvents.some(event => event.kind === 'Click' && event.sourceIndex === 0 && event.trusted));
    await page.evaluate(() => {
        window.firstFunnelControl = document.activeElement;
        host.funnel_interaction_operation('keyboard', 'source', 2);
    });
    assert(await page.evaluate(() => document.activeElement === window.firstFunnelControl));
    await tabTo(funnelLegend);
    await page.keyboard.press('Space');
    await page.waitForFunction(() => document.querySelector('[data-kartis-legend="funnel:s1"]').getAttribute('aria-pressed') === 'false');
    assert.equal(await funnelDatum.count(), 0);
    await page.keyboard.press('Enter');
    await funnelDatum.waitFor({state: 'attached'});
    assert.equal(await funnelLegend.getAttribute('aria-pressed'), 'true');
    await page.evaluate(() => host.funnel_interaction_operation('keyboard', 'source', 5));
    assert.match(await funnelDatum.textContent(), /<img src=x onerror=alert\(1\)> & 漏斗/);
    assert.equal(await funnelDatum.locator('img').count(), 0);
    const unlabelled = funnel.getByRole('button', {name: '1: value=4.0', exact: true});
    await unlabelled.focus();
    await page.evaluate(() => host.funnel_interaction_operation('keyboard', 'source', 3));
    assert.equal(await unlabelled.count(), 0);
    assert(await funnel.locator('.kartis-funnel-owner').evaluate(node => node === document.activeElement));
    await page.evaluate(() => host.funnel_interaction_operation('keyboard', 'program', 3));
    assert.equal(await funnel.locator('.kartis-data-controls button').count(), 0);
    await page.evaluate(() => host.funnel_interaction_drop('keyboard'));

    await page.evaluate(() => {
        host.waffle_svg_mount('keyboard', 0);
        const program = JSON.parse(host.waffle_svg_operation('keyboard', 'program', 7, 0));
        if (!program.Ok) throw new Error(program.error);
        const result = JSON.parse(host.waffle_svg_operation('keyboard', 'standard-tip', 1, 0));
        if (!result.Ok) throw new Error(result.error);
    });
    const waffle = page.locator('#waffle-svg-keyboard');
    const waffleDatum = waffle.locator('[data-kartis-datum="alpha"]');
    const waffleLegend = waffle.locator('[data-kartis-legend="alpha"]');
    assert.equal(await waffleDatum.count(), 1, 'one control per Waffle group');
    assert.equal(await waffle.locator('[data-kartis-datum="zero"]').count(), 0);
    await page.locator('#start').focus();
    await tabTo(waffleDatum);
    await page.waitForFunction(() => JSON.parse(host.waffle_svg_owner('keyboard')).tooltip?.sourceIndex === 0);
    await page.keyboard.press('Space');
    const waffleHit = await page.evaluate(() => JSON.parse(host.waffle_svg_owner('keyboard')).lastHit);
    assert.equal(waffleHit.sourceIndex, 0);
    assert.equal(waffleHit.trusted, true);
    assert.equal(waffleHit.nativeType, 'click');
    await tabTo(waffleLegend);
    await page.keyboard.press('Enter');
    await page.waitForFunction(() => document.querySelector('[data-kartis-legend="alpha"]').getAttribute('aria-pressed') === 'false');
    assert.equal(await waffleDatum.count(), 0);
    assert(await waffleLegend.evaluate(node => node === document.activeElement));
    await page.keyboard.press('Space');
    await waffleDatum.waitFor({state: 'attached'});
    assert.equal(await waffleLegend.getAttribute('aria-pressed'), 'true');
    await page.evaluate(() => host.waffle_svg_operation('keyboard', 'program', 6, 0));
    assert.equal(await waffle.locator('.kartis-data-controls button').count(), 0);
    await page.evaluate(() => host.waffle_svg_drop('keyboard'));
    assert.deepEqual(errors, []);
    console.log(`${engineName}: Funnel and Waffle keyboard controls passed`);
} finally {
    await browser?.close();
    server.close();
}

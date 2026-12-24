// Standalone gallery catalog acceptance test. Run the built site on localhost first.
import assert from 'node:assert/strict';
const { chromium } = await import(process.env.PLAYWRIGHT ?? 'playwright');
const base = process.env.PREVIEW_URL ?? 'http://127.0.0.1:8765';
const b = await chromium.launch({args:['--use-angle=swiftshader','--enable-unsafe-swiftshader']});
for (const theme of ['light','dark']) {
  for (const width of [320,390,768,1440]) {
    const page=await b.newPage({viewport:{width,height:900},colorScheme:theme});
    const errors=[];
    page.on('pageerror', e=>errors.push(e.message));
    await page.goto(base + '/');
    const count=page.locator('#result-count');
    const core = await page.locator('#collections button[data-collection=Core] span').textContent();
    assert.equal(await count.textContent(),`${core} results in Core`);
    assert.equal(await page.locator('.card').count(),Number(core));
    await page.locator('#collections button[data-collection=Patterns]').focus();
    await page.keyboard.press('Space');
    const patterns = Number(await page.locator('#collections button[data-collection=Patterns] span').textContent());
    assert.equal(await count.textContent(),`${patterns} results in Patterns`);
    assert.equal(await page.locator('.card').count(),patterns);
    assert.equal(await page.locator('#collections button[data-collection=Patterns]').evaluate(e=>e===document.activeElement),true);
    await page.locator('#collections button[data-collection=Labs]').click();
    const labs = Number(await page.locator('#collections button[data-collection=Labs] span').textContent());
    assert.equal(await page.locator('.card').count(),labs);
    await page.locator('#collections button[data-collection=All]').click();
    assert.equal(await page.locator('.card').count(),Number(core)+patterns+labs);
    const search=page.getByRole('searchbox',{name:'Search components'});
    await search.fill('file badge');
    assert.ok(await page.locator('a.card[href="#file-badge"]').count()===1);
    await search.fill('zzzz-no-such-component');
    assert.equal(await page.locator('.card').count(),0);
    assert.match(await page.locator('.empty').textContent(),/No component matches/);
    await search.fill('');
    await page.locator('#collections button[data-collection=Core]').click();
    const size=await page.evaluate(()=>({actual: document.documentElement.scrollWidth,view:innerWidth}));
    assert.ok(size.actual<=size.view+1,`overflow ${theme} ${width}: ${JSON.stringify(size)}`);
    assert.deepEqual(errors,[]);
    await page.goto(base + '/#principles');
    assert.equal(await page.locator('#principles-heading').textContent(),'One system, not one app.');
    await page.close();
    console.log(theme,width,'OK');
  }
}
await b.close();

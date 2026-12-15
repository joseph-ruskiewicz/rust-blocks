const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const p = await browser.newPage({ viewport: { width: 1360, height: 940 } });
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    p.on("response", (r) => {
      if (r.status() >= 400) console.log(r.url(), r.status());
    });
    p.setDefaultTimeout(6000);
    const base = process.argv[2] || "http://127.0.0.1:39442/timeline";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const bar = (id) => $('[data-id="' + id + '"] .ttl-bar');
    const title = async (id) => bar(id).getAttribute("title");
    assert.match(await title(1), /04-05/);
    await bar(1).press("ArrowRight");
    assert.match(await title(1), /04-06/);
    assert.match(await title(2), /04-09/);
    await click("[data-reset]");
    await click("[data-zoom=week]");
    await bar(4).click();
    await $("[name=days]").fill("6");
    await $("[name=progress]").fill("90");
    await click("button[type=submit]");
    assert.match(await title(4), /90%/);
    assert.match(await title(5), /04-18/);
    await click("[data-reset]");
    await click("[data-zoom=day]");
    const r = await bar(1).boundingBox();
    await p.mouse.move(r.x + 20, r.y + 15);
    await p.mouse.down();
    await p.mouse.move(r.x + 80, r.y + 15, { steps: 5 });
    await p.mouse.up();
    assert.doesNotMatch(await title(1), /04-05/);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const context = await browser.newContext({
        viewport: { width: 1360, height: 940 },
      }),
      p = await context.newPage();
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    p.on("response", (r) => {
      if (r.status() >= 400) console.log(r.url(), r.status());
    });
    p.setDefaultTimeout(6000);
    const base = process.argv[2] || "http://127.0.0.1:39555/canvas";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const c = $(".tb-canvas canvas"),
      b = await c.boundingBox();
    await $(".tb-canvas select").selectOption("Rectangle");
    await p.mouse.move(b.x + 40, b.y + 44);
    await p.mouse.down();
    await p.mouse.move(b.x + 150, b.y + 120, { steps: 6 });
    await p.mouse.up();
    const buttons = $(".tb-canvas button");
    await buttons.nth(0).click();
    assert.match(await $(".tb-canvas output").innerText(), /0 strokes/);
    await buttons.nth(1).click();
    assert.match(await $(".tb-canvas output").innerText(), /1 strokes/);
    const d = p.waitForEvent("download");
    await buttons.last().click();
    assert.equal(
      require("node:fs")
        .readFileSync(await (await d).path())
        .readUInt32BE(16),
      1200,
    );

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

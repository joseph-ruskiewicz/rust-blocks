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
    const base = process.argv[2] || "http://127.0.0.1:39482/filters";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const count = () => $("tbody tr:visible").count();
    assert.equal(await count(), 4);
    await $(".tfb-rule input").first().fill("20");
    assert.equal(await count(), 1);
    await $(".tfb-head select").first().selectOption("any");
    assert.equal(await count(), 6);
    await click('[aria-label="Remove group"]');
    assert.equal(await count(), 2);
    await click('button:has-text("+ Group")');
    assert.equal(await count(), 7);
    await click(".tfb-top button");
    assert.equal(await count(), 4);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

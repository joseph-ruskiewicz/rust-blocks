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
    const base = process.argv[2] || "http://127.0.0.1:39550/databuilder";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    await click(".tb-databuilder [data-add]");
    assert.equal(await $(".schema div").count(), 4);
    await $(".schema input").last().fill("Team");
    assert(await $(".tb-databuilder .primary").isDisabled());
    await $(".schema button").last().click();
    const d = p.waitForEvent("download");
    await click(".tb-databuilder .primary");
    const records = JSON.parse(
      require("node:fs").readFileSync(await (await d).path(), "utf8"),
    );
    assert.equal(records[0].Visits, 445);
    assert.equal(records.length, 6);

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

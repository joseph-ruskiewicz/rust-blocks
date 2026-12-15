const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const context = await browser.newContext({
        viewport: { width: 1440, height: 960 },
      }),
      p = await context.newPage();
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    p.on("response", (r) => {
      if (r.status() >= 400) console.log(r.url(), r.status());
    });
    p.setDefaultTimeout(6000);
    const base = process.argv[2] || "http://127.0.0.1:39560/publisher";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });

    if (await $(".rb-tabs").count()) {
      await $(".rb-tabs [role=tab]").last().click();
      await $(".rb-code button:enabled").waitFor();
      assert.equal(await $(".rb-code option").count(), 4);
      await $(".rb-tabs [role=tab]").first().click();
    }
    await $(".rbmarkdown nav button").nth(1).click();
    assert.match(await $("#caption").innerText(), /2/);
    await click("#attach");
    assert.equal(await $(".rbslides article:visible img").count(), 1);
    await click(".rbslides [data-next]");
    assert.equal(await $(".rbslides article:visible img").count(), 0);
    await click(".rbslides [data-prev]");
    await click("#remove");
    assert.equal(await $(".rbslides img").count(), 0);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

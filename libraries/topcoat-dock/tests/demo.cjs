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
    const base = process.argv[2] || "http://127.0.0.1:39481/dock";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const t = (id) => $('[data-key="' + id + '"]');
    await $("textarea").fill("Keep this");
    await t("notes").dragTo(t("plan"));
    assert.equal(await $(".tdk-tabs").first().locator("button").count(), 3);
    await t("notes").press("ArrowRight");
    assert.equal(await t("plan").getAttribute("aria-selected"), "true");
    await $(".tdk-move").first().click();
    await $(".tdk-grip").press("ArrowRight");
    assert.equal(await $(".tdk-grip").getAttribute("aria-valuenow"), "61");
    await click(".tdk-top button");
    assert.equal(await $("textarea").inputValue(), "Keep this");
    assert.equal(await $(".tdk-grip").getAttribute("aria-valuenow"), "56");
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

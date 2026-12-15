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
    const base = process.argv[2] || "http://127.0.0.1:39451/layout";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const panel = (id) => $('[data-id="' + id + '"]'),
      bar = $("[role=separator]").first();
    const width = async () => (await panel("inbox").boundingBox()).width;
    const w = await width();
    await bar.press("ArrowRight");
    assert((await width()) > w);
    await click('[data-ticket="1"]');
    await click(".resolve:visible");
    assert.equal(await $(".state:visible").innerText(), "Resolved");
    await click("[data-switch=inbox]");
    assert(!(await panel("inbox").isVisible()));
    await click("[data-reset]");
    await panel("profile").locator(".tly-handle").dragTo(panel("inbox"));
    assert.equal(
      await $(".tly-panel").first().getAttribute("data-id"),
      "profile",
    );
    await click("[data-reset]");
    assert.equal(await width(), w);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

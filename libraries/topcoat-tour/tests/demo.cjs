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
    const base = process.argv[2] || "http://127.0.0.1:39483/tour";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const title = () => $(".ttour-card h2").innerText();
    await click(".ttour-start");
    assert.equal(await title(), "Edit the story");
    await p.keyboard.press("ArrowRight");
    assert.equal(await title(), "Choose a channel");
    await click('.ttour-buttons button:has-text("Back")');
    assert.equal(await title(), "Edit the story");
    await p.keyboard.press("Escape");
    assert(await $("dialog").isHidden());
    assert(
      await $(".ttour-start").evaluate((el) => el === document.activeElement),
    );
    await click(".ttour-start");
    for (let i = 0; i < 3; i++) await click(".ttour-buttons button:last-child");
    assert.equal(await title(), "Before you publish");
    await click('.ttour-buttons button:has-text("Finish")');
    assert(await $("dialog").isHidden());
    await p.setViewportSize({ width: 375, height: 850 });
    await click(".ttour-start");
    const rect = await $(".ttour-card").boundingBox();
    assert(rect.x >= 0 && rect.x + rect.width <= 375);
    await click(".ttour-buttons button:first-child");
    await p.setViewportSize({ width: 1360, height: 940 });
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

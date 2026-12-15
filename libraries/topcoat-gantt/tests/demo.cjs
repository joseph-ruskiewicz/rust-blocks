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
    const base = process.argv[2] || "http://127.0.0.1:39511/gantt";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const bars = $(".plot button");
    await bars.first().press("ArrowRight");
    assert.match(await bars.last().getAttribute("title"), /Day 16 /);
    assert.match(await bars.nth(1).getAttribute("title"), /Day 1 /);
    await $(".edit input").nth(1).fill("6");
    await click(".edit button");
    assert.match(await bars.last().getAttribute("title"), /Day 18 /);
    await click(".tools:not(.edit) button");
    const b = await bars.first().boundingBox();
    await p.mouse.move(b.x + 20, b.y + 12);
    await p.mouse.down();
    await p.mouse.move(b.x + 110, b.y + 12);
    await p.mouse.up();
    assert.match(await bars.first().getAttribute("title"), /Day 3 /);
    await $(".tools select").selectOption("16");

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

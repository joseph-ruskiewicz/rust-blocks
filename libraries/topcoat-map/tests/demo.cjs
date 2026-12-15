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
    const base = process.argv[2] || "http://127.0.0.1:39472/map";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const pins = $(".tm-pins button");
    assert((await pins.count()) < 10);
    await $(".tm-pins button:not(:empty)").first().click();
    assert(
      await $(".tm-area svg").evaluate(
        (el) => el.clientWidth > el.parentElement.clientWidth,
      ),
    );
    await click('.tm-list button:has-text("Tokyo")');
    assert.match(await $("output").innerText(), /Tokyo/);
    await click('button:has-text("Reset")');
    assert.equal(await $("output").innerText(), "All locations");
    await $(".tm-area").press("+");
    const pos = await $(".tm-area svg").evaluate((el) => el.style.left);
    await $(".tm-area").press("ArrowRight");
    assert.notEqual(
      await $(".tm-area svg").evaluate((el) => el.style.left),
      pos,
    );
    await click('button:has-text("Reset")');
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

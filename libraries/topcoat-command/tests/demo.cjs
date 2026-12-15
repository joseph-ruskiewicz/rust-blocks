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
    const base = process.argv[2] || "http://127.0.0.1:39443/command";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const search = $("[role=combobox]");
    await search.fill("nwt");
    await search.press("Enter");
    await $(".sample form input").fill("Check links");
    await $(".sample form button").click();
    assert.equal(await $(".sample li").count(), 4);
    await search.fill("undo");
    await search.press("Enter");
    assert.equal(await $(".sample li").count(), 3);
    await search.press("Escape");
    assert(!(await search.isVisible()));
    await p.keyboard.press("Control+k");
    await search.fill("dark");
    await search.press("Enter");
    assert(await $(".desk.night").count());
    await search.press("ArrowDown");
    await search.press("Enter");
    assert.equal(await $(".count").innerText(), "2 / 3");
    await search.fill("xyzyz");
    assert.equal(await $("[role=option]").count(), 0);
    await search.fill("");
    await p.keyboard.press("Alt+Shift+KeyM");
    assert.equal(await $(".desk.night").count(), 0);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

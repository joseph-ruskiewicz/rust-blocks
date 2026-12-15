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
    const base = process.argv[2] || "http://127.0.0.1:39649/checkout";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    await $(".rbcheckout select").selectOption("500");
    assert.match(await $(".rbcheckout output").innerText(), /36.00/);
    await click(".rbcheckout .primary");
    await click(".rbcheckout .primary");
    assert.match(await $(".rbcheckout p").innerText(), /complete/);

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

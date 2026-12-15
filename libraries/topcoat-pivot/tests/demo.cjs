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
    const base = process.argv[2] || "http://127.0.0.1:39501/pivot";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    assert.equal(
      await $("tr:last-child td:last-child button").innerText(),
      "123,760",
    );
    await $(".tools select").first().selectOption({ label: "Count" });
    await click("tr:last-child td:last-child button");
    assert.match(await $(".detail").innerText(), /10 records/);
    await $(".tools span").first().dragTo($(".tools span").last());
    assert.equal(await $("th").first().innerText(), "Channel");
    await click(".tools button");
    assert.equal(await $("th").first().innerText(), "Region");

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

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
    const base = process.argv[2] || "http://127.0.0.1:39560/lab";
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
    await $(".rbdatabuilder input").first().fill("3");
    assert.equal(await $(".rbquery tbody tr").count(), 3);
    await $(".rbquery select").first().selectOption("Visits");
    await $(".rbquery select").nth(1).selectOption("Greater than");
    await $(".rbquery input").fill("600");
    assert.equal(
      JSON.parse(await $(".rbinspector textarea").inputValue()).length,
      1,
    );
    const d = p.waitForEvent("download");
    await click("#download");
    assert.equal(
      JSON.parse(
        require("node:fs").readFileSync(await (await d).path(), "utf8"),
      )[0].Visits,
      719,
    );
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

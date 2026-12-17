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
    const base = process.argv[2] || "http://127.0.0.1:39533/activity";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    assert.equal(await $(".events article").count(), 4);
    await $(".tb-activity select").first().selectOption("Maya");
    assert.equal(await $(".events article").count(), 2);
    await $(".tb-activity select").last().selectOption("Moved");
    assert(await $("[data-export]").isDisabled());
    const event = {
      id: "new",
      actor: "Maya",
      action: "Moved",
      target: "<b>Cover</b>",
      time: Date.now(),
    };
    await $(".tb-activity").evaluate((n, detail) => {
      for (let i = 0; i < 2; i++)
        n.dispatchEvent(new CustomEvent("activityadd", { detail }));
    }, event);
    assert.equal(await $(".events article").count(), 1);
    const download = p.waitForEvent("download");
    await click("[data-export]");
    assert.deepEqual(
      JSON.parse(
        require("node:fs").readFileSync(await (await download).path(), "utf8"),
      ),
      [event],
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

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
    const base = process.argv[2] || "http://127.0.0.1:39453/diff";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    await $(".tdf .keyword").first().waitFor();
    assert((await $(".tdf mark").count()) > 0);
    await click("[data-view=unified]");
    await click("[data-next]");
    assert.match(await $(".tdf [role=status]").innerText(), /Change 1/);
    await click("[data-edit]");
    const a = $("textarea").first(),
      b = $("textarea").last();
    await a.fill("start\nold\nend");
    await b.fill("start\n<img src=x>\nend");
    await click(".tdf button[type=submit]");
    assert.equal(await $(".tdf-add").innerText(), "+1");
    assert.equal(await $(".tdf-remove").innerText(), "−1");
    assert.equal(await $(".tdf img").count(), 0);
    await click(".tdf input");
    assert.equal(await $(".tdf-row").count(), 2);
    await click("[data-view=split]");
    assert.equal(await $(".tdf-row").count(), 1);
    await click("[data-edit]");
    await b.fill("start\nold\nend");
    await click(".tdf button[type=submit]");
    assert(await $("[data-next]").isDisabled());
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

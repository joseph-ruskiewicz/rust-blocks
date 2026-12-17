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
    const base = process.argv[2] || "http://127.0.0.1:39531/comments";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    await $(".tb-comments article button").nth(1).click();
    await $(".tb-comments textarea").fill("@Lee <img>");
    await click("[data-post]");
    assert.equal(await $(".posts article").count(), 3);
    assert.equal(await $(".posts img").count(), 0);
    assert.equal(await $(".posts mark").last().innerText(), "@Lee");
    await $(".posts button").first().click();
    assert.match(await $(".posts button").first().innerText(), /1/);
    await click("[data-resolve]");
    assert(await $(".tb-comments textarea").isDisabled());
    await click("[data-resolve]");
    await $(".tb-comments").evaluate((n) =>
      n.dispatchEvent(new CustomEvent("commentselect", { detail: "Other" })),
    );
    assert.equal(await $(".posts article").count(), 0);

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

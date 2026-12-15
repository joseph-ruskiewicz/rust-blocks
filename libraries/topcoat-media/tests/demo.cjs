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
    const base = process.argv[2] || "http://127.0.0.1:39513/media";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    assert.equal(await $(".stage img").evaluate((e) => e.naturalWidth), 800);
    await click("[data-next]");
    await $(".stage video").evaluate(async (v) => {
      v.muted = true;
      await v.play();
    });
    await p.waitForFunction(
      () =>
        document.querySelector(".stage video").currentTime > 0 &&
        document.querySelector("track").readyState === 2,
    );
    const video = await $(".stage video").elementHandle();
    await click("[data-next]");
    assert(await video.evaluate((v) => v.paused));
    await $(".stage audio").evaluate(async (a) => {
      a.muted = true;
      await a.play();
    });
    await p.waitForFunction(
      () => document.querySelector(".stage audio").currentTime > 0,
    );
    await $("[data-next]").press("ArrowRight");
    assert.equal(await $(".stage img").count(), 1);
    await click("[data-prev]");
    assert.equal(await $(".stage audio").count(), 1);

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

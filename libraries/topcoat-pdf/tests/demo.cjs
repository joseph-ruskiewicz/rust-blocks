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
    const base = process.argv[2] || "http://127.0.0.1:39521/pdf";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    await $('canvas[data-page="1"]').waitFor();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    await $('canvas[data-page="1"]').waitFor();
    await $(".tb-pdf [type=search]").fill("budget");
    await click("[data-find]");
    await $('canvas[data-page="2"]').waitFor();
    await $(".controls button").nth(3).click();
    assert.match(await $(".tb-pdf output").innerText(), /125%/);
    await $(".tb-pdf select").selectOption({ label: "Note" });
    p.once("dialog", (d) => d.accept("Confirm quote"));
    await $(".tb-pdf canvas").click({ position: { x: 120, y: 115 } });
    await $("[data-undo]:enabled").waitFor();
    const download = p.waitForEvent("download");
    await click("[data-save]");
    const path = await (await download).path();
    assert(require("node:fs").statSync(path).size > 5000);
    await $(".tb-pdf [type=file]").setInputFiles({
      name: "copy.pdf",
      mimeType: "application/pdf",
      buffer: require("node:fs").readFileSync(path),
    });
    await $('canvas[data-page="1"]').waitFor();
    assert.match(await $(".tb-pdf output").innerText(), /1 \/ 3/);

    await $(".controls button").nth(1).click();
    await $('canvas[data-page="2"]').waitFor();
    assert(
      await $(".tb-pdf canvas").evaluate((c) => {
        const d = c.getContext("2d").getImageData(0, 0, c.width, c.height).data;
        for (let i = 0; i < d.length; i += 4)
          if (
            d[i] > 248 &&
            d[i + 1] > 210 &&
            d[i + 1] < 226 &&
            d[i + 2] > 120 &&
            d[i + 2] < 145
          )
            return true;
        return false;
      }),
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

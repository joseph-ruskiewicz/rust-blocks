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
    const base = process.argv[2] || "http://127.0.0.1:39522/image";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const cv = $(".tb-image canvas");
    await p.waitForFunction(
      () => document.querySelector(".tb-image canvas").width === 800,
    );
    const b = await cv.boundingBox();
    await p.mouse.move(b.x + 20, b.y + 20);
    await p.mouse.down();
    await p.mouse.move(b.x + b.width * 0.7, b.y + b.height * 0.7);
    await p.mouse.up();
    assert(await cv.evaluate((e) => e.width < 800));
    await click("[data-back]");
    await click("[data-turn]");
    await $(".tb-image select").selectOption({ label: "Mono" });
    await $(".tb-image [type=number]").fill("225");
    assert.equal(await $(".tb-image output").innerText(), "225 × 400 px");
    const ev = p.waitForEvent("download");
    await click(".tb-image [data-export]");
    const bytes = require("node:fs").readFileSync(await (await ev).path());
    assert.equal(bytes.readUInt32BE(16), 225);
    assert.equal(bytes.readUInt32BE(20), 400);
    await $(".tb-image [type=file]").setInputFiles({
      name: "again.png",
      mimeType: "image/png",
      buffer: bytes,
    });
    await $(".tb-image strong").filter({ hasText: "again.png" }).waitFor();

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

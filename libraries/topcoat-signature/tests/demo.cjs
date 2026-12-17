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
    const base = process.argv[2] || "http://127.0.0.1:39523/signature";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const pad = $(".surface svg");
    const b = await pad.boundingBox();
    await p.mouse.move(b.x + 45, b.y + 40);
    await p.mouse.down();
    await p.mouse.move(b.x + 174, b.y + 92, { steps: 12 });
    await p.mouse.up();
    assert.equal(await $(".surface polyline").count(), 1);
    await click("[data-undo]");
    assert(await $("[data-action=png]").isDisabled());
    await click("[data-type]");
    await $(".tb-signature input").fill("Test & Co");
    for (const ext of ["svg", "png"]) {
      const ev = p.waitForEvent("download");
      await click(".tb-action-dropdown summary");
      await click("[data-action=" + ext + "]");
      const bytes = require("node:fs").readFileSync(await (await ev).path());
      if (ext === "svg") assert(bytes.toString().includes("Test &amp; Co"));
      else assert.equal(bytes.readUInt32BE(16), 1440);
    }
    await click("[data-clear]");
    assert(await $("[data-action=svg]").isDisabled());

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

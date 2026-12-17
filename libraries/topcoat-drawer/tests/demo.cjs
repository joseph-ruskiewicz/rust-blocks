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
    const base = process.argv[2] || "http://127.0.0.1:39654/drawer";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const launch = $(".tb-drawer .launch"),
      panel = $(".tb-drawer .panel");
    await launch.click();
    await panel.waitFor();
    await p.keyboard.press("Escape");
    await panel.waitFor({ state: "hidden" });
    await launch.click();
    await click(".tb-drawer .primary");
    await p.waitForFunction(
      () =>
        document.querySelector(".tb-drawer output").textContent ===
        "Acknowledge",
    );
    assert.equal(await launch.getAttribute("aria-expanded"), "false");

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

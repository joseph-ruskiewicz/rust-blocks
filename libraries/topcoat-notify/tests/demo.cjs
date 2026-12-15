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
    const base = process.argv[2] || "http://127.0.0.1:39473/notify";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const count = () => $(".tn h2 span").innerText();
    assert.equal(await count(), "3");
    await click("#export");
    await $(".tn-items progress").waitFor();
    await $('.tn-items strong:has-text("Export complete")').waitFor();
    assert.equal(await count(), "4");
    await click(".tn-head button");
    await click('.tn-tabs button:has-text("Unread")');
    assert(await $(".tn p").isVisible());
    await click('.composer button:has-text("Error")');
    assert.equal(await count(), "1");
    assert.equal(
      await $(".tn-toasts [data-kind=error] strong").innerText(),
      "Upload failed",
    );
    await click('.tn-items button[aria-label="Dismiss Upload failed"]');
    assert.equal(await count(), "0");
    await click('.tn-tabs button:has-text("All")');
    await click('.tn-items strong:has-text("Access granted")');
    assert.equal(await count(), "1");
    await $(".tn-toasts button").first().click();
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

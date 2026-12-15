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
    const base = process.argv[2] || "http://127.0.0.1:39493/files";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    await click('[data-path="README.md"] button');
    assert.match(await $(".tfm-preview pre").innerText(), /Studio/);
    await $('[data-path="README.md"]').dragTo($('[data-path="docs"]'));
    await $('[data-path="docs/README.md"]').waitFor();
    await click(".tfm-path button:first-child");
    await click('[data-path="src"] button:last-child');
    await click('[data-path="src/main.rs"] button');
    await $(".tfm select").selectOption("");
    await click(".tfm-bottom button");
    await $('[data-path="main.rs"]').waitFor();
    await click(".tfm-top button");
    assert.equal(await $('[data-path="main.rs"]').count(), 0);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

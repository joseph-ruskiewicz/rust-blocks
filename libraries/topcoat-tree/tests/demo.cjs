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
    const base = process.argv[2] || "http://127.0.0.1:39441/tree";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const row = (id) => $('[data-id="' + id + '"]');
    await row(2).click();
    await p.waitForFunction(() =>
      document.querySelector("textarea").value.includes("fn main"),
    );
    await $("textarea").fill("edited");
    await row(9).click();
    await row(2).click();
    assert.equal(await $("textarea").inputValue(), "edited");
    await row(2).press("Space");
    assert.equal(await row(2).getAttribute("aria-selected"), "true");
    await row(2).press("F2");
    await $(".ttr-name input").fill("example.rs");
    await $(".ttr-name input").press("Enter");
    await row(2).dragTo(row(4));
    assert.equal(await row(2).getAttribute("data-parent"), "4");
    await click("[data-fold]");
    await $(".ttr input[type=search]").fill("packing");
    assert.equal(await $("mark").innerText(), "packing");
    assert(await row(7).isVisible());
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

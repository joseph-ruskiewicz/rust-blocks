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
    const base = process.argv[2] || "http://127.0.0.1:39492/code";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const area = $(".tce textarea");
    assert((await area.inputValue()).startsWith("//"));
    assert((await $(".tce-tokens .keyword").count()) > 1);
    await area.press("Control+f");
    await $('[aria-label="Find text"]').fill("item");
    await $('[aria-label="Replacement"]').fill("product");
    await click('button:has-text("Replace all")');
    assert.match(await area.inputValue(), /let product/);
    await area.press("Escape");
    await $(".tce").evaluate((el) =>
      el.dispatchEvent(
        new CustomEvent("codeopen", {
          detail: { name: "test.js", text: "const a = 1;\n// <i>" },
        }),
      ),
    );
    assert.equal(await $(".tce-lines").innerText(), "1\n2");
    assert.equal(await $(".tce-tokens i").count(), 0);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

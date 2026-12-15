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
    const base = process.argv[2] || "http://127.0.0.1:39541/select";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const input = $(".rbselect input");
    await input.fill("geo");
    await input.press("Enter");
    assert.match(await $(".tags").innerText(), /Georgia/);
    await input.press("ArrowDown");
    await input.press("Enter");
    assert.equal(await $(".tags button").count(), 2);
    await click("[data-clear]");
    await $(".rbselect").evaluate((n) =>
      n.dispatchEvent(
        new CustomEvent("selectoptions", {
          detail: [{ group: "New", label: "Test" }],
        }),
      ),
    );
    await click(".options button");
    assert.match(await $(".tags").innerText(), /Test/);

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

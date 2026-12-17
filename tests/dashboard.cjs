const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const p = await browser.newPage({ viewport: { width: 1360, height: 960 } });
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    p.setDefaultTimeout(7000);
    const base = process.argv[2] || "http://127.0.0.1:39504/dashboard";
    await p.goto(base + "?preset=7d");
    const $ = (s) => p.locator(s);
    await $(".tb-metrics svg").first().waitFor();
    if (process.env.SHOT)
      await p.screenshot({ path: process.env.SHOT, quality: 92 });
    const sales = await $(
      ".tb-pivot tr:last-child td:last-child button",
    ).innerText();
    assert.equal(
      sales.replaceAll(",", ""),
      (
        await $(".tb-report tr:last-child td:last-child").last().innerText()
      ).replace("$", ""),
    );
    await $(".tb-metrics select").selectOption("3");
    await $(".tb-pivot .tools button").click();
    assert.equal(await $(".tb-pivot th").first().innerText(), "Channel");
    if (await $(".tb-example-tabs").count()) {
      await $(".tb-example-tabs button").last().click();
      await $(".tb-code button:enabled").waitFor();
      await $(".tb-example-tabs button").first().click();
      assert.equal(await $(".tb-pivot th").first().innerText(), "Channel");
    }
    for (const name of [
      "Explore segments",
      "Search daily totals",
      "Model targets",
    ]) {
      await p.locator("summary").filter({ hasText: name }).click();
    }
    await $(".tfb-rule").first().waitFor();
    await $(".tsh-box").waitFor();
    await $("[data-slot=data-grid]").waitFor();
    await $("#dates summary").click();
    await $("#dates [value='30d']").first().click();
    await p.waitForURL(/preset=30d/);
    assert.equal(await $(".tb-report tr").count(), 31);
    await p.setViewportSize({ width: 375, height: 850 });
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Dashboard passed", base);
  } finally {
    await browser.close();
  }
})();

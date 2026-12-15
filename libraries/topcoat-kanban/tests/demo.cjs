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
    const base = process.argv[2] || "http://127.0.0.1:39432/kanban";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const col = (i) => $(".tkb-lane").nth(i),
      card = (id) => $('[data-id="' + id + '"]');
    await card(24).press("Alt+ArrowDown");
    assert.equal(
      await col(0).locator(".tkb-card").nth(1).getAttribute("data-id"),
      "24",
    );
    await card(18).press("Alt+ArrowRight");
    assert.match(await $("[role=status]").innerText(), /full/);
    await card(24).dragTo(col(1).locator("h2"));
    assert.equal(await col(1).locator(".tkb-card").count(), 3);
    await click("[data-create]");
    await $("[name=title]").fill("Ship");
    await click("[type=submit]");
    await p.getByText("Ship", { exact: true }).click();
    await $("[name=lane]").selectOption("In review");
    await click("[type=submit]");
    assert.match(await $("[role=alert]").innerText(), /full/);
    await $("[name=lane]").selectOption("Done");
    await click("[type=submit]");
    await col(3).getByText("Ship", { exact: true }).click();
    await click("[data-delete]");
    assert.equal(await $(".tkb-card").count(), 9);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    await p.reload();
    await p.waitForTimeout(350);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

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
    const weight = p.getByLabel("Font weight");
    const menu = $(".tb-action-dropdown");
    const trigger = menu.locator("summary");
    const preview = $(".tb-type-demo > p");
    assert.equal(await weight.inputValue(), "400");
    await weight.selectOption("700");
    assert.equal(await preview.evaluate(n => getComputedStyle(n).fontWeight), "700");
    await trigger.press("ArrowDown");
    assert.equal(await p.evaluate(() => document.activeElement.dataset.action), "uppercase");
    await p.keyboard.press("Escape");
    assert(await trigger.evaluate(n => n === document.activeElement));
    await trigger.press("ArrowUp");
    await p.keyboard.press("ArrowDown");
    await p.keyboard.press("Enter");
    assert.equal(await preview.evaluate(n => n.style.textTransform), "uppercase");
    assert.equal(await menu.evaluate(n => n.open), false);
    await trigger.click();
    await preview.click({ position: { x: 2, y: 2 } });
    assert.equal(await menu.evaluate(n => n.open), false);
    await p.setViewportSize({ width: 375, height: 800 });
    await trigger.click();
    await menu.getByText("Reset preview").click();
    assert.equal(await weight.inputValue(), "400");
    assert.equal(await preview.evaluate(n => n.style.textTransform), "");
    await p.setViewportSize({ width: 1360, height: 940 });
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

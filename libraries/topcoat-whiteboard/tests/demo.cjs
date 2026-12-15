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
    const base = process.argv[2] || "http://127.0.0.1:39512/whiteboard";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const draw = async (tool) => {
      await click('[data-tool="' + tool + '"]');
      const b = await $(".paper").boundingBox();
      await p.mouse.move(b.x + 55, b.y + 48);
      await p.mouse.down();
      await p.mouse.move(b.x + 179, b.y + 170, { steps: 10 });
      await p.mouse.up();
    };
    p.once("dialog", (d) => d.accept("Updated"));
    await $(".paper text").first().dblclick();
    assert.equal(await $(".paper text").first().textContent(), "Updated");
    await draw("Pan");
    await click("[data-fit]");
    await draw("Pen");
    assert.equal(await $(".paper polyline").count(), 1);
    await draw("Box");
    assert.equal(await $(".paper rect").count(), 7);
    await click("[data-undo]");
    assert.equal(await $(".paper rect").count(), 6);
    await click("[data-redo]");
    assert.equal(await $(".paper rect").count(), 7);
    p.once("dialog", (d) => d.accept("Check <this>"));
    await click("[data-tool=Note]");
    await $(".paper").click();
    assert.match(await $(".paper").textContent(), /Check <this>/);
    await click('[aria-label="Zoom in"]');
    const event = p.waitForEvent("download");
    await click("[data-save]");
    const path = await (await event).path();
    assert(
      require("node:fs")
        .readFileSync(path, "utf8")
        .includes("Check &lt;this&gt;"),
    );

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

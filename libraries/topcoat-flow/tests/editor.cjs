const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert");
(async () => {
  const b = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const p = await b.newPage({ viewport: { width: 1360, height: 920 } });
    p.setDefaultTimeout(4000);
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    await p.goto("http://127.0.0.1:" + (process.argv[2] || 39411) + "/");
    await p.waitForTimeout(300);
    const node = (id) => p.locator('[data-id="' + id + '"]'),
      click = (s) => p.locator(s).click();
    const count = () => p.locator(".tf-links path").count();
    assert.equal(await count(), 7);
    const connect = async (a, b) => {
      await node(a).locator(".tf-out").click();
      await node(b).locator(".tf-in").click();
    };
    await connect("pr", "lint");
    assert.match(await p.innerText(".tf-status"), /already/);
    await connect("ship", "pr");
    assert.match(await p.innerText(".tf-status"), /cycle/);
    await connect("lint", "test");
    assert.equal(await count(), 8);
    await click("[data-action=delete]");
    assert.equal(await count(), 7);
    const a = await node("test").boundingBox();
    await p.mouse.move(a.x + 84, a.y + 42);
    await p.mouse.down();
    await p.mouse.move(a.x + 115, a.y + 42, { steps: 5 });
    await p.mouse.up();
    assert((await node("test").boundingBox()).x > a.x + 24);
    await click("[data-action=layout]");
    assert.equal((await node("test").boundingBox()).x, a.x);
    await click("[data-action=in]");
    assert.equal(await p.innerText("output"), "120%");
    await click("[data-action=fit]");
    p.once("dialog", (d) => d.accept("Review"));
    await click("[data-action=add]");
    assert.equal(
      await node("step-1")
        .innerText()
        .then((s) => s.includes("Review")),
      true,
    );
    await click("[data-action=delete]");
    await click("#run");
    await p.waitForSelector("[data-status=Complete]");
    await p.waitForFunction(
      () => document.querySelectorAll("[data-status=Complete]").length === 6,
    );
    await p.setViewportSize({ width: 390, height: 844 });
    await p.waitForTimeout(250);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 390));
    await click("[data-action=fit]");
    assert((await node("ship").boundingBox()).x < 390);
    assert.deepEqual(errors, []);
    console.log("Passed");
  } finally {
    await b.close();
  }
})();

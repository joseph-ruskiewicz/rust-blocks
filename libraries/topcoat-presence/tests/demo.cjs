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
    const base = process.argv[2] || "http://127.0.0.1:39532/presence";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const q = await p.context().newPage();
    await q.goto(base);
    await $(".tb-presence output").getByText("2 online").waitFor();
    await q.locator(".tb-presence .tools input").fill("Leo");
    await q.locator(".tb-presence .surface").hover();
    await $(".tb-peer").getByText("Leo").waitFor();
    await q.locator(".practice input").fill("Private text");
    await $(".editing").getByText("Leo is editing").waitFor();
    assert(!(await $(".tb-presence").innerText()).includes("Private text"));
    await q.locator("[data-leave]").click();
    await $(".tb-presence output").getByText("1 online").waitFor();
    await q.close();

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

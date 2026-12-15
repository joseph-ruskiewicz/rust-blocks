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
    const base = process.argv[2] || "http://127.0.0.1:39503/report";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    assert.equal(await $(".sheet").count(), 2);
    await $(".tools input").fill("4");
    await $(".tools input").press("Tab");
    assert.equal(await $(".sheet").count(), 3);
    await $(".tools select").last().selectOption({ label: "Landscape" });
    await p.evaluate(() => {
      const proto = HTMLIFrameElement.prototype,
        old = Object.getOwnPropertyDescriptor(proto, "contentWindow").get;
      Object.defineProperty(proto, "contentWindow", {
        get() {
          const w = old.call(this);
          w.print = () => (window.printed = w.document.body.innerText);
          return w;
        },
      });
    });
    await click(".tools .primary");
    assert.match(await p.evaluate(() => window.printed), /Month 12/);

    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

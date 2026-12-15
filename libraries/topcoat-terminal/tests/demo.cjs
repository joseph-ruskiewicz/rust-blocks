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
    const base = process.argv[2] || "http://127.0.0.1:39491/terminal";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    await click('button:has-text("colors")');
    assert(
      await $(".tcsh-log span").evaluateAll((es) =>
        es.some((el) => el.style.color && el.textContent.includes("Color 31")),
      ),
    );
    await $(".tcsh input").press("ArrowUp");
    assert.equal(await $(".tcsh input").inputValue(), "colors");
    await click(".tcsh-top button");
    await click('button:has-text("build")');
    await $(".tcsh-log").getByText("Finished").waitFor();
    await $(".tcsh").evaluate((el) => {
      for (const detail of ["\x1b[3", "2m<test>\x1b[0m"])
        el.dispatchEvent(new CustomEvent("terminalwrite", { detail }));
    });
    assert.match(await $(".tcsh-log").innerText(), /<test>/);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

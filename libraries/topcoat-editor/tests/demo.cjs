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
    const base = process.argv[2] || "http://127.0.0.1:39433/editor";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    await $(".ted-output h1").waitFor();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    await $(".ted-output h1").waitFor();
    const area = $("textarea");
    await area.fill("Launch");
    await area.selectText();
    await click("[data-format=bold]");
    assert.equal(await area.inputValue(), "**Launch**");
    await $(".ted-output strong").waitFor();
    await area.fill(
      "# Sample\n\n<script>alert(1)</script>\n\n![Example](https://example.com)",
    );
    await p.getByRole("heading", { name: "Sample" }).waitFor();
    assert.equal(await $(".ted-output script,.ted-output img").count(), 0);
    await click("[data-mode=Preview]");
    assert(!(await area.isVisible()));
    await click("[data-mode=Write]");
    assert(await area.isVisible());
    const download = p.waitForEvent("download");
    await click("[data-download]");
    assert.match((await download).suggestedFilename(), /\.md$/);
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

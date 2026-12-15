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
    const base = process.argv[2] || "http://127.0.0.1:39452/upload";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const pick = $(".tup input[type=file]");
    await pick.setInputFiles({
      name: "too-big.txt",
      mimeType: "text/plain",
      buffer: Buffer.alloc(2097153),
    });
    assert.match(await $(".tup [role=status]").innerText(), /too large/);
    await click("[data-sample]");
    await click("[data-send]");
    await $(".tup [data-state=Complete]").waitFor();
    await click("[data-clear]");
    await pick.setInputFiles({
      name: "invalid.png",
      mimeType: "image/png",
      buffer: Buffer.from([0, 3, 255]),
    });
    await click("[data-send]");
    await $(".tup [data-state=Rejected]").waitFor();
    await click("[data-clear]");
    await p.evaluate(() => {
      const dt = new DataTransfer();
      dt.items.add(new File(["Sample"], "demo.txt", { type: "text/plain" }));
      document
        .querySelector(".tup-drop")
        .dispatchEvent(new DragEvent("drop", { dataTransfer: dt }));
    });
    assert.equal(await $(".tup li strong").innerText(), "demo.txt");
    await click(".tup li button");
    assert.equal(await $(".tup li").count(), 0);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

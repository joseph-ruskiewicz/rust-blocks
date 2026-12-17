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
    const base = process.argv[2] || "http://127.0.0.1:39471/sheet";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const td = (a) => $('[data-cell="' + a + '"]'),
      bar = $(".tsh-formula input");
    async function enter(a, text) {
      await td(a).click();
      await bar.fill(text);
      await bar.press("Enter");
    }
    assert.equal(await td("E2").innerText(), "1700");
    await enter("C2", "4");
    assert.equal(await td("E2").innerText(), "3400");
    assert.equal(await td("E9").innerText(), "6804");
    await enter("C2", "=C2");
    assert.equal(await td("E2").innerText(), "#CYCLE!");
    await click("[data-do=undo]");
    await enter("D11", "=(10+2)*3");
    assert.equal(await td("D11").innerText(), "36");
    await td("A10").click();
    await td("B11").click({ modifiers: ["Shift"] });
    assert.equal(await $(".tsh .chosen").count(), 4);
    await td("A10").click();
    await td("A10").evaluate((el) => {
      const d = new DataTransfer();
      d.setData("text/plain", "10\t20\n30\t40");
      el.dispatchEvent(
        new ClipboardEvent("paste", { clipboardData: d, bubbles: true }),
      );
    });
    assert.equal(await td("B11").innerText(), "40");
    await click(".tsh-head .tb-action-dropdown summary");
    const chooser = p.waitForEvent("filechooser");
    await click("[data-action=import]");
    await (await chooser).setFiles({
      name: "test.csv",
      mimeType: "text/csv",
      buffer: Buffer.from('Name,Count\r\n"A, B",3'),
    });
    await p.waitForFunction(
      () => document.querySelector("[data-cell=A2]").textContent === "A, B",
    );
    const download = p.waitForEvent("download");
    await click(".tsh-head .tb-action-dropdown summary");
    await click("[data-action=export]");
    assert.match(
      require("node:fs").readFileSync(await (await download).path(), "utf8"),
      /"A, B",3/,
    );
    await click("[data-do=reset]");
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

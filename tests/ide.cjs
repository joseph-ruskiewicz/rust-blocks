const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const p = await browser.newPage({ viewport: { width: 1360, height: 890 } });
    const errors = [];
    p.on("pageerror", (e) => {
      errors.push(e.message);
      console.log(e.message);
    });
    p.setDefaultTimeout(5000);
    await p.goto(process.argv[2] || "http://127.0.0.1:39494/ide");
    const $ = (s) => p.locator(s);
    const tab = (key) => $('[data-key="' + key + '"]').click();
    const editor = $(".tce textarea"),
      terminal = $(".tcsh input");
    const run = async (command) => {
      await terminal.fill(command);
      await terminal.press("Enter");
    };
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    assert.match(await editor.inputValue(), /remaining/);
    await editor.fill("fn main() {}");
    if (await $(".tb-example-tabs").count()) {
      await $(".tb-example-tabs button").filter({ hasText: "Code" }).click();
      await $(".tb-code button:enabled").waitFor();
      assert((await $(".tb-code code").innerText()).length > 80);
      await $(".tb-example-tabs button").filter({ hasText: "Preview" }).click();
      assert.equal(await editor.inputValue(), "fn main() {}");
    }
    await tab("changes");
    assert.equal(await $(".tdf-add").textContent(), "+1");
    await run("status");
    assert.match(await $(".tcsh-log").innerText(), /Modified main.rs/);
    await run("open README.md");
    assert.match(await editor.inputValue(), /Studio/);
    await tab("pins");
    await $('.ttr [data-id="1"] .ttr-name').click();
    assert.equal(await editor.inputValue(), "fn main() {}");
    await $(".tcp-launch").click();
    await $(".tcp input").fill("Save current");
    await $(".tcp input").press("Enter");
    await tab("log");
    await $(".tn-items strong")
      .filter({ hasText: "Saved in memory" })
      .waitFor();
    await tab("files");
    await $('[data-path="main.rs"] button').click();
    await $(".tfm select").selectOption("docs");
    await $(".tfm-bottom button").click();
    assert.equal(await $("#filename").innerText(), "docs/main.rs");
    await run("open docs/main.rs");
    assert.equal(await editor.inputValue(), "fn main() {}");
    const download = p.waitForEvent("download");
    await $("#download").click();
    assert.equal(
      require("node:fs").readFileSync(await (await download).path(), "utf8"),
      "fn main() {}",
    );
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(
      await p.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
    );
    assert.deepEqual(errors, []);
    console.log("IDE passed");
  } finally {
    await browser.close();
  }
})();

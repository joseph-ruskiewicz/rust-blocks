const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core"),
  assert = require("node:assert/strict");
(async () => {
  const b = await chromium.launch({ executablePath: process.env.CHROMIUM });
  try {
    const p = await b.newPage({ viewport: { width: 1400, height: 960 } }),
      base = process.argv[2] || "https://topcoat-blocks.dev";
    p.setDefaultTimeout(6500);
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    const $ = (s) => p.locator(s);
    await p.goto(base + "/docs");
    await $("#guide").waitFor();
    const index = await p.evaluate(async () =>
      (await fetch("/docs-index.json")).json(),
    );
    assert.equal(await $("#catalog a").count(), Object.keys(index).length);
    await $("#search").fill("radial gauge");
    await $("#catalog a").first().click();
    await $("#modules button").filter({ hasText: "radial_gauge" }).waitFor();
    assert.equal(await $("#commands").innerText(), "topcoat-blocks add radial_gauge");
    assert.equal(await $(".tb-native-select #method, .tb-native-select #preset").count(), 2);
    assert.deepEqual(await $("#method option").allTextContents(), [
      "Topcoat Blocks CLI", "Shared global skill", "Codex skill", "Claude Code skill", "Antigravity CLI (agy) skill",
    ]);
    const repo = "https://github.com/joseph-ruskiewicz/topcoat-blocks";
    assert.equal(await $('nav a[href^="https:"]').getAttribute("href"), repo);
    assert.equal(await $("#crate").getAttribute("href"), repo + "/tree/main/libraries/topcoat-gauge");
    await $("#method").selectOption({ label: "Shared global skill" });
    assert.match(await $("#commands").innerText(), /-- --global$/);
    await $("#method").selectOption({ label: "Codex skill" });
    assert.match(await $("#commands").innerText(), /codex$/);
    await $("#method").selectOption({ label: "Antigravity CLI (agy) skill" });
    assert.match(await $("#commands").innerText(), /-- agy$/);
    await $("#play").click();
    await $("#editor").waitFor();
    const f = p.frameLocator("#preview");
    await f.locator(".rbgauge").waitFor();
    await $('[data-tab="css"]').click();
    await $("#editor").fill(".example { color: red; }\n".repeat(80));
    await $("#paint .rb-property").first().waitFor();
    await $("#editor").evaluate(el => { el.scrollTop = el.scrollHeight; });
    await p.waitForFunction(() => {
      const editor = document.querySelector("#editor");
      return editor.scrollTop > 0 && editor.scrollTop === document.querySelector("#paint").scrollTop;
    });
    await $('[data-tab="html"]').click();
    await $("#editor").fill("<h1>Edited</h1>");
    await $("#paint .rb-tag").first().waitFor();
    assert.equal(await $("#paint").textContent(), "<h1>Edited</h1>");
    await f.locator("h1").filter({ hasText: "Edited" }).waitFor();
    await $('[data-tab="js"]').click();
    await $("#editor").fill(
      'document.querySelector("h1").textContent="Running"',
    );
    await $("#paint .rb-string").first().waitFor();
    await f.getByText("Running").waitFor();
    await $("#editor").fill('throw Error("visible")');
    await $("#status.error").waitFor();
    p.on("dialog", (d) => d.accept());
    assert.deepEqual(errors.splice(0), ["visible"]);
    await $("#reset").click();
    await f.locator(".rbgauge").waitFor();
    await $("#preset").selectOption("Midnight");
    assert.match(await $("#tokens").textContent(), /#16202e/);
    const trigger = $("#palette .tb-action-dropdown summary");
    await trigger.press("ArrowDown");
    assert.equal(await p.evaluate(() => document.activeElement.dataset.action), "css");
    await p.keyboard.press("Escape");
    assert(await trigger.evaluate(el => document.activeElement === el));
    for (const ext of ["json", "css", "html"]) {
      await trigger.click();
      const ev = p.waitForEvent("download");
      await $('#palette [data-action="' + ext + '"]').click();
      assert.equal(await $("#palette details").evaluate(el => el.open), false);
      const file = await ev;
      assert(file.suggestedFilename().endsWith(ext));
      assert(
        require("fs")
          .readFileSync(await file.path(), "utf8")
          .includes("--rb-accent"),
      );
    }
    await p.goto(base + "/playground");
    await f.locator(".rbheatmap").waitFor();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    for (const name of Object.keys(index).filter((k) => index[k].editable)) {
      await p.locator('#catalog a[href$="=' + name + '"]').click();
      await p.waitForFunction(
        (n) =>
          document.querySelector("#studio:not([hidden])") &&
          document.querySelector("#breadcrumb").textContent.endsWith("-" + n),
        name,
      );
      await p.waitForTimeout(130);
      if (await $("#status.error").count())
        errors.push(name + " " + (await $("#status").innerText()));
    }
    await p.setViewportSize({ width: 375, height: 800 });
    for (const route of ["docs", "themes", "playground"]) {
      await p.goto(base + "/" + route);
      await $(route === "docs" ? "#guide" : "#studio").waitFor();
      assert(
        await p.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
        route,
      );
    }
    assert.deepEqual(errors, []);
    console.log("Checked docs, sandbox, themes and all editable demos");
  } finally {
    await b.close();
  }
})();

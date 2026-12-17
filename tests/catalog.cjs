const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");

(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const page = await browser.newPage({
      permissions: ["clipboard-read", "clipboard-write"],
    });
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.setDefaultTimeout(4000);
    const el = (selector) => page.locator(selector);
    await page.goto(process.argv[2] || "https://topcoat-blocks.dev", {
      waitUntil: "domcontentloaded",
    });
    const find = el("#find");
    const category = async (name) => {
      const button = el('[data-category="' + name + '"]');
      await button.click();
      await el('[data-category="' + name + '"][aria-pressed=true]').waitFor();
    };
    const count = () => el(".catalog-info h2").textContent();
    const commands = () =>
      el("#cards .install").evaluateAll((nodes) =>
        nodes.map((n) => n.title).sort(),
      );
    const expand = async () => {
      while (await el("#next-page").isVisible()) await el("#next-page").click();
    };
    await el("#cards .sample").first().waitFor();
    assert.equal(await count(), "150 components");
    await expand();
    const all = await commands();
    assert.equal(new Set(all).size, 150);
    const links = await el("#cards .catalog-caption a:first-child").evaluateAll(
      (nodes) => nodes.map((n) => n.hash),
    );
    for (const hash of links) {
      const [, lib, id] = hash.split("/");
      const reference = JSON.parse(
        fs.readFileSync("dist/modules/" + lib + "/" + id + ".json", "utf8"),
      );
      assert(
        reference.source && reference.api.length && reference.description,
        hash,
      );
      if (lib === "foundations") {
        assert(fs.existsSync("dist/modules/foundations/" + id + ".html"));
        assert(reference.usage && !reference.usage.includes("sample("), hash);
        assert.equal(
          reference.usage.split("(").length,
          reference.usage.split(")").length,
          hash,
        );
      }
    }
    assert.equal(
      all.filter((command) => command.startsWith("topcoat ui add ")).length,
      34,
    );
    const collected = [];
    for (const name of await el("[data-category]").evaluateAll((ns) =>
      ns.map((n) => n.dataset.category).slice(1),
    )) {
      await category(name);
      await expand();
      const paths = await el("#cards a, #cards img").evaluateAll((nodes) =>
        nodes.map((n) => n.getAttribute("href") || n.getAttribute("src")),
      );
      for (const path of paths)
        if (/\.(html|zip|jpg)$/.test(path))
          assert(fs.existsSync("dist" + path), path);
      collected.push(...(await commands()));
    }
    assert.deepEqual(collected.sort(), all);
    assert.equal(await count(), "12 templates");
    await category("all");
    await page.keyboard.press("Control+k");
    assert(await find.evaluate((n) => n === document.activeElement));
    await find.fill("sales dashboard");
    assert.equal(await count(), "1 result");
    await find.fill("select");
    for (const [name, cmd] of [
      ["Select", "topcoat-blocks add select"],
      ["Select (Topcoat UI)", "topcoat ui add select"],
    ]) {
      await page
        .getByRole("button", {
          name: "Copy install command for " + name,
          exact: true,
        })
        .click();
      assert.equal(
        await page.evaluate(() => navigator.clipboard.readText()),
        cmd,
      );
    }
    await page
      .getByRole("button", { name: "Preview Select (Topcoat UI)" })
      .click();
    await page
      .frameLocator("#reader iframe")
      .locator("#select.fb-sample")
      .waitFor();
    await el("#reader .save-item").click();
    await el('.view-tabs a[href$="/api"]').click();
    await el("[data-view=api] pre").first().waitFor();
    assert((await el("[data-view=api]").textContent()).includes("fn select"));
    await page.reload({ waitUntil: "domcontentloaded" });
    await el("[data-view=api] pre").first().waitFor();
    await el("#favorites").click();
    await el("#favorites[aria-pressed=true]").waitFor();
    assert.equal(await count(), "1 favorite");
    await el("#cards .save-item").click();
    await category("all");
    await find.fill("select");
    await page
      .getByRole("button", { name: "Preview Select", exact: true })
      .click();
    await el('.view-tabs a[href$="/code"]').click();
    const studio = page.frameLocator(".reader-frame.view-studio");
    await studio.locator("#editor").waitFor();
    await studio.locator("#editor").fill("<strong>Sandbox test</strong>");
    await studio.locator("#run").click();
    await studio.frameLocator("#preview").getByText("Sandbox test").waitFor();
    await el('.view-tabs a[href$="/usage"]').click();
    await el("[data-view=usage] pre").first().waitFor();
    await el('.view-tabs a[href$="/code"]').click();
    assert.equal(
      await studio.locator("#editor").inputValue(),
      "<strong>Sandbox test</strong>",
    );
    await el('.subitems a[href="#components/select/dropdown"]').click();
    await page.waitForURL("**/#components/select/dropdown");
    await el('a[data-page="docs"]').click();
    await el('.doc-menu a[href="#docs/themes"]').click();
    await page
      .frameLocator(".reader-frame.view-studio")
      .locator("#palette")
      .waitFor();
    await el('a[data-page="templates"]').click();
    await el("#cards .sample").first().waitFor();
    assert.equal(await count(), "12 templates");
    await category("all");
    await find.fill("not-a-real-component");
    await el("#no-match button").click();
    await el("#no-match").waitFor({ state: "hidden" });
    assert.equal(await count(), "150 components");
    await category("foundations");
    assert.equal(await count(), "49 components");
    await el("#cli summary").click();
    await el("#copy").click();
    assert.equal(
      await page.evaluate(() => navigator.clipboard.readText()),
      "cargo install topcoat-blocks-cli --locked",
    );
    await page.keyboard.press("Escape");
    await el("#theme").click();
    await page.reload({ waitUntil: "domcontentloaded" });
    assert(await el("html").evaluate((e) => e.classList.contains("dark")));
    for (const width of [320, 390, 768, 1024, 1280]) {
      await page.setViewportSize({ width, height: 800 });
      assert(
        await el("#catalog").evaluate(
          (n) => n.scrollWidth <= n.clientWidth + 1,
        ),
        width,
      );
    }
    assert.deepEqual(errors, []);
    console.log(
      "Catalog, source links, templates, search, commands, preview and responsive layout passed",
    );
  } finally {
    await browser.close();
  }
})();

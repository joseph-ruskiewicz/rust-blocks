const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "https://rustblocks.dev";
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const p = await browser.newPage({
      viewport: { width: 1280, height: 900 },
      permissions: ["clipboard-read", "clipboard-write"],
    });
    const errors = [];
    p.on("pageerror", (e) => errors.push(e.message));
    p.setDefaultTimeout(10000);
    async function verify(root, label) {
      const tabs = root.locator(".rb-tabs [role=tab]");
      assert.equal(await tabs.count(), 2, label);
      await tabs.first().press("ArrowRight");
      const code = root.locator(".rb-code code");
      const copy = root.locator(".rb-code button");
      await root.locator(".rb-code button:enabled").waitFor();
      const file = root.locator(".rb-code select");
      const count = await file.locator("option").count();
      assert(count > 0, label);
      for (let i = 0; i < count; i++) {
        await file.selectOption({ index: i });
        assert((await code.textContent()).length > 80, label);
        assert(await code.evaluate(el => {
          const base = getComputedStyle(el).color;
          return Array.from(el.querySelectorAll("span")).some(
            token => getComputedStyle(token).color !== base,
          );
        }), label + " file " + i);
      }
      if (label === "prompt") {
        assert.equal(await code.textContent(), promptSource.at(-1));
        await copy.click();
        assert.equal(
          await p.evaluate(() => navigator.clipboard.readText()),
          await code.textContent(),
        );
      }
      await tabs.last().press("ArrowLeft");
      assert(await code.isHidden(), label);
      console.log("Passed", label);
    }
    await p.goto(base + "/code/prompt.html");
    await p.locator("code .rb-string").first().waitFor();
    const promptSource = await p.locator("pre code").allTextContents();
    await p.goto(base);
    await p.locator("#prompt textarea").first().fill("Show signups");
    await verify(p.locator("#prompt"), "prompt");
    assert.equal(
      await p.locator("#prompt textarea").first().inputValue(),
      "Show signups",
    );
    await verify(p.locator("#grid"), "grid");
    const selectors = await p.locator(".choices [aria-controls]").all();
    assert.equal(selectors.length, 66);
    for (const button of selectors) {
      const id = await button.getAttribute("aria-controls");
      await button.click();
      await verify(p.locator("#" + id), id);
    }
    await p.setViewportSize({ width: 375, height: 840 });
    const standalone = process.env.STATIC_ONLY
      ? "sheet map notify dock filters tour terminal code files pivot metrics report gantt whiteboard media pdf image signature comments presence activity sidebar tabs breadcrumbs agent artifacts reasoning pricing cart checkout inbox mentions reactions modal drawer popover markdown slides canvas databuilder query inspector heatmap gauge sparkline select datepicker color auth settings onboarding layout diff timeline"
      : "sheet map notify dock filters tour terminal code files pivot metrics report gantt whiteboard media pdf image signature comments presence activity sidebar tabs breadcrumbs agent artifacts reasoning pricing cart checkout inbox mentions reactions modal drawer popover markdown slides canvas databuilder query inspector heatmap gauge sparkline select datepicker color auth settings onboarding layout diff grid calendar flow forms kanban editor tree timeline command upload";
    for (const name of standalone.split(" ")) {
      await p.goto(base + "/" + name);
      if (name === "map") await p.locator(".tm-list button").first().click();
      await verify(p.locator("main"), name);
      assert.equal(await p.locator(".rb-home").count(), 1, name);
      assert.equal(await p.locator(".rb-related div a").count(), 3, name);
      if (name === "map")
        assert.match(await p.locator("output").innerText(), /San Francisco/);
      assert(
        await p.evaluate(
          () => document.documentElement.scrollWidth <= innerWidth,
        ),
        name,
      );
    }
    if (!process.env.STATIC_ONLY) {
      for (const path of [
        "prompt",
        "graph",
        "graph/docs/bar_chart",
        "prompt/blocks",
        "graph/blocks",
      ]) {
        await p.goto(base + "/" + path);
        await p
          .getByText("← Back to Rust Blocks", { exact: true })
          .first()
          .waitFor();
        await p
          .getByText("More from Rust Blocks ↗", { exact: true })
          .first()
          .waitFor();
        const group = p.locator("[role=tablist]").first();
        const code = group.getByRole("tab", { name: "Code", exact: true });
        await code.click();
        await group
          .locator("[aria-selected=true]")
          .filter({ hasText: "Code" })
          .waitFor();
        await group.getByRole("tab", { name: "Preview", exact: true }).click();
        console.log("Passed", path);
      }
      for (const path of [
        "prompt/showcase",
        "prompt/full/live",
        "prompt/full/chat-app",
        "prompt/full/chart-answer",
      ]) {
        await p.goto(base + "/" + path);
        await verify(p.locator("main"), path);
      }
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();

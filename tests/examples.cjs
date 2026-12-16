const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
const base = process.argv[2] || "https://topcoat-blocks.dev";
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
    async function choose(input, query) {
      await input.click();
      await input.fill(query);
      await input.press("Enter");
      assert.equal(await input.getAttribute("aria-expanded"), "false", query);
    }
    async function verify(root, label) {
      const tabs = root.locator(".rb-tabs [role=tab]");
      assert.equal(await tabs.count(), 2, label);
      await tabs.first().press("ArrowRight");
      const code = root.locator(".rb-code code");
      const copy = root.locator(".rb-code button");
      await root.locator(".rb-code button:enabled").waitFor();
      const file = root.getByLabel("Source file", { exact: true });
      const language = root.getByLabel("Highlight language", { exact: true });
      await file.click();
      const titles = await root.locator(".rb-source").getByRole("option").allTextContents();
      assert(titles.length > 0, label);
      await file.press("Escape");
      for (const title of titles) {
        await choose(file, title);
        assert.equal(await file.inputValue(), title);
        assert((await code.textContent()).length > 80, label);
        if (title.endsWith(".txt")) {
          assert.equal(await language.inputValue(), "Auto (Plain text)");
          assert.equal(await code.locator("span").count(), 0);
          const original = await code.textContent();
          await choose(language, "js");
          assert.equal(await code.textContent(), original);
          assert(await code.locator(".rb-number").count() > 0);
          await choose(language, "auto");
          continue;
        }
        assert(await code.evaluate(el => {
          const base = getComputedStyle(el).color;
          return Array.from(el.querySelectorAll("span")).some(
            token => getComputedStyle(token).color !== base,
          );
        }), label + " file " + title);
      }
      if (label === "sheet") {
        await file.click();
        await file.fill("assets/");
        const menu = await root.getByRole("listbox").boundingBox();
        assert(menu.x >= 0 && menu.x + menu.width <= p.viewportSize().width);
        await file.press("ArrowDown");
        await file.press("Enter");
        assert.equal(await file.inputValue(), "assets/sheet.js");
        await language.click();
        const bounds = await root.getByRole("listbox").boundingBox();
        assert(bounds.x >= 0 && bounds.x + bounds.width <= p.viewportSize().width);
        await language.fill(".ts");
        await language.press("Enter");
        assert.equal(await language.inputValue(), "TypeScript");
      }
      if (label === "prompt") {
        assert.equal(await code.textContent(), promptSource.at(-1));
        assert.equal(await language.inputValue(), "Auto (Rust)");
        await choose(language, "plain");
        assert.equal(await code.locator("span").count(), 0);
        await file.click();
        await file.fill("missing-file");
        await root.getByText("No matches", { exact: true }).waitFor();
        await file.press("Escape");
        assert.equal(await file.inputValue(), "src/data.rs");
        await choose(file, "CHART CONTROLS");
        assert.equal(await code.textContent(), promptSource[2]);
        assert.equal(await language.inputValue(), "Auto (JavaScript)");
        await file.click();
        await file.fill("data");
        await root.getByRole("option", { name: "src/data.rs" }).click();
        assert.equal(await language.inputValue(), "Plain text");
        await choose(language, "PYt");
        assert.equal(await language.inputValue(), "Python");
        assert.equal(await code.textContent(), promptSource.at(-1));
        await copy.click();
        assert.equal(
          await p.evaluate(() => navigator.clipboard.readText()),
          await code.textContent(),
        );
        await choose(language, "auto");
        assert(await code.locator(".rb-keyword").count() > 0);
      }
      await tabs.last().press("ArrowLeft");
      assert(await code.isHidden(), label);
      console.log("Passed", label);
    }
    await p.goto(base + "/code/prompt.html");
    await p.locator("code .rb-string").first().waitFor();
    const promptSource = await p.locator("pre code").allTextContents();
    const picker = p.getByLabel("Highlight language").first();
    await picker.click();
    await picker.fill("no such language");
    await p.getByText("No matches", { exact: true }).waitFor();
    await picker.press("Escape");
    assert.equal(await picker.inputValue(), "Auto (Rust)");
    await picker.click();
    await picker.fill("java");
    await picker.press("ArrowDown");
    await picker.press("Enter");
    assert.equal(await picker.inputValue(), "JavaScript");
    await picker.click();
    await picker.fill("htm");
    await p.getByRole("option", { name: "HTML", exact: true }).click();
    assert.equal(await picker.inputValue(), "HTML");
    assert(await p.locator("pre code").first().locator(".rb-tag").count() > 0);
    assert.deepEqual(await p.locator("pre code").allTextContents(), promptSource);
    await picker.evaluate(async input => {
      const { default: prism } = await import("/prism.js");
      const code = input.closest("section").querySelector("code");
      const original = code.textContent;
      const list = document.getElementById(input.getAttribute("aria-controls"));
      input.click();
      const names = Array.from(list.children, item => item.textContent);
      if (names.length < 77) throw Error("Missing languages");
      for (const name of names) {
        input.click();
        Array.from(list.children).find(item => item.textContent === name).click();
        const value = code.dataset.override;
        if (value && !prism.languages[value]) throw Error("Missing grammar " + value);
        if (code.textContent !== original) throw Error("Changed source in " + value);
      }
    });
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
          .getByText("← Back to Topcoat Blocks", { exact: true })
          .first()
          .waitFor();
        await p
          .getByText("More from Topcoat Blocks ↗", { exact: true })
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

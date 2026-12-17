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
    async function checkDropdowns(scope, name) {
      const wrong = await scope.locator(
        "select:not([multiple]), .tb-action-dropdown summary"
      ).evaluateAll(nodes => nodes.filter(node => {
        if (node.size > 1 || !node.clientWidth) return false;
        const css = getComputedStyle(node);
        if (node.matches("summary")) {
          const arrow = getComputedStyle(node, "::after");
          return css.paddingInlineEnd !== "12px" || parseFloat(css.columnGap) < 11 ||
            arrow.content === "none" || arrow.flexShrink !== "0";
        }
        return css.paddingInlineStart !== "12px" || css.paddingInlineEnd !== "34px" ||
          !css.backgroundPosition.includes("12px") || css.backgroundImage === "none" ||
          css.appearance !== "none";
      }).map(node => node.outerHTML.slice(0, 100)));
      assert.deepEqual(wrong, [], name);
    }
    async function checkStates(root, label) {
      // Enter keyboard modality before examining the preview's tab stops.
      await p.keyboard.press("Tab");
      const failures = await root.evaluate(main => {
        const failures = [];
        for (const el of main.querySelectorAll("button,input,select,textarea,summary,a[href],[tabindex]")) {
          if (!el.checkVisibility() || el.tabIndex < 0) continue;
          el.focus({ preventScroll: true });
          if (el.matches(":disabled")) {
            if (el.matches(":focus") || getComputedStyle(el).cursor !== "not-allowed")
              failures.push("disabled " + el.outerHTML.slice(0, 80));
          } else if (el.matches(":focus")) {
            const ring = el.closest(".tcsh form, .tb-image .open, .tf-input_group") || el;
            const css = getComputedStyle(ring);
            if (css.outlineStyle === "none" || parseFloat(css.outlineWidth) < 2)
              failures.push("focus " + el.outerHTML.slice(0, 80));
          }
        }
        document.activeElement.blur?.();
        return failures;
      });
      assert.deepEqual(failures, [], label);
    }
    await p.goto(base + "/docs");
    await $("#guide").waitFor();
    await checkDropdowns(p, "docs");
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
    await checkDropdowns(p, "playground");
    const f = p.frameLocator("#preview");
    await f.locator(".tb-gauge").waitFor();
    await $('[data-tab="css"]').click();
    await $("#editor").fill(".example { color: red; }\n".repeat(80));
    await $("#paint .tb-property").first().waitFor();
    await $("#editor").evaluate(el => { el.scrollTop = el.scrollHeight; });
    await p.waitForFunction(() => {
      const editor = document.querySelector("#editor");
      return editor.scrollTop > 0 && editor.scrollTop === document.querySelector("#paint").scrollTop;
    });
    await $('[data-tab="html"]').click();
    await $("#editor").fill("<h1>Edited</h1>");
    await $("#paint .tb-tag").first().waitFor();
    assert.equal(await $("#paint").textContent(), "<h1>Edited</h1>");
    await f.locator("h1").filter({ hasText: "Edited" }).waitFor();
    await $('[data-tab="js"]').click();
    await $("#editor").fill(
      'document.querySelector("h1").textContent="Running"',
    );
    await $("#paint .tb-string").first().waitFor();
    await f.getByText("Running").waitFor();
    await $("#editor").fill('throw Error("visible")');
    await $("#status.error").waitFor();
    p.on("dialog", (d) => d.accept());
    assert.deepEqual(errors.splice(0), ["visible"]);
    await $("#reset").click();
    await f.locator(".tb-gauge").waitFor();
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
          .includes("--topcoat-accent"),
      );
    }
    await p.goto(base + "/playground");
    await f.locator(".tb-heatmap").waitFor();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const editable = Object.keys(index).filter((k) => index[k].editable);
    const order = new Set(["diff", "tabs", ...editable]);
    for (const name of order) {
      const response = p.waitForResponse("**/samples/" + name + ".json");
      await p.locator('#catalog a[href$="=' + name + '"]').click();
      const sample = await (await response).json();
      await p.waitForFunction(
        (n) =>
          document.querySelector("#studio:not([hidden])") &&
          document.querySelector("#breadcrumb").textContent.endsWith("-" + n),
        name,
      );
      assert.equal(await $("#editor").inputValue(), sample.html, name);
      const root = sample.html.match(/class="([^" ]+)/)[1];
      await f.locator('[class~="' + root + '"]').first().waitFor();
      for (const preset of ["Lagoon", "Ember", "Orchard", "Midnight"]) {
        await $("#preset").selectOption(preset);
        // Exercise narrow layouts in each preset. Changing presets replaces the frame.
        await $("#preview").evaluate(frame => frame.style.width = "320px");
        await checkDropdowns(f, name + " " + preset);
        const radius = await $("#radius").inputValue() + "px";
        const failures = await f.locator("main").evaluate((main, radius) => {
          const failures = [];
          const target = innerWidth <= 650 ? 44 : 40;
          for (const el of main.querySelectorAll(
            "select:not([multiple]), input:not([type]), input:is([type=text],[type=number],[type=search],[type=date],[type=time],[type=color]), " +
            ".tools button, .tfb button, .schema button, .tb-action-dropdown summary"
          )) {
            if (!el.getClientRects().length) continue;
            if (el.offsetHeight < target || el.scrollHeight > el.clientHeight + 2)
              failures.push([el.outerHTML.slice(0, 80), el.offsetHeight, target]);
          }
          function checkType(selector, size, weight) {
            for (const el of main.querySelectorAll(selector)) {
              const css = getComputedStyle(el);
              if (css.fontSize !== size + "px" || css.fontWeight !== String(weight))
                failures.push([selector, css.fontSize, css.fontWeight]);
            }
          }
          checkType("h1:not(.tb-markdown article *)", 20, 700);
          checkType(".tools > strong, .tcsh-top > strong, .tce-head > strong", 15, 600);
          checkType("select", 14, 500);
          checkType(".tools button.primary, .tools button[aria-pressed=true]", 14, 600);
          checkType(".tly .ticket small, .tm-area output, .tb-activity time", 13, 400);
          checkType(".tdf-cell small", 12, 400);
          function check(selector, expected) {
            for (const el of main.querySelectorAll(selector)) {
              const actual = getComputedStyle(el).borderRadius;
              if (actual !== expected) failures.push([el.className, actual, expected]);
            }
          }
          check(":scope > section, .tn, .ttour-card, .tdf-box, .tdf form, .tdk-body, " +
            ".tfb-group, .tfb-results, .tly-work, .tm-body, .tsh-box, .ttl-scroll, " +
            ".tb-popover .panel, .tb-modal .panel, .ttl dialog", radius);
          check(".tools, .tce-head, .tce-foot, .tcsh-top, .tn-head, .ttour dialog", "0px");
          check(".tfm-path", radius + " " + radius + " 0px 0px");
          check(".tfm-bottom", "0px 0px " + radius + " " + radius);
          check(".tb-drawer .panel", radius + " 0px 0px " + radius);
          if (document.documentElement.scrollWidth > innerWidth + 1)
            failures.push("horizontal page overflow");
          for (const el of main.querySelectorAll(".tools, .tb-mentions, .tfb-rule, .schema")) {
            if (el.scrollWidth > el.clientWidth + 1) failures.push(el.className + " overflow");
          }
          const ctx = document.createElement("canvas").getContext("2d");
          for (const select of main.querySelectorAll("select")) {
            if (!select.clientWidth || !select.selectedOptions.length) continue;
            const css = getComputedStyle(select);
            ctx.font = css.font;
            ctx.letterSpacing = css.letterSpacing;
            const available = select.clientWidth - parseFloat(css.paddingLeft) - parseFloat(css.paddingRight);
            for (const option of select.options) {
              const label = option.label;
              if (ctx.measureText(label).width > available + 2) failures.push("clipped option " + label);
            }
          }
          for (const el of main.querySelectorAll(".ticket, .tdk .work, .desk textarea, .examples button, .composer button")) {
            if (parseFloat(getComputedStyle(el).paddingLeft) < 12) failures.push(el.className + " padding");
          }
          return failures;
        }, radius);
        assert.deepEqual(failures, [], name + " " + preset);
        await $("#preview").evaluate(frame => frame.style.removeProperty("width"));
        const checkContrast = async () => {
          const failures = await f.locator("main").evaluate(require("./contrast.cjs"));
          assert.deepEqual(failures, [], name + " " + preset + " text contrast");
        };
        await checkContrast();
        await checkStates(f.locator("main"), name + " " + preset);
        if (name === "auth" || name === "agent" || name === "signature" || name === "select") {
          if (name === "signature" || name === "select")
            await f.locator(".tb-action-dropdown summary").click();
          const target = f.locator(name === "signature" || name === "select"
            ? ".tb-action-dropdown button" : "button").first();
          const paint = el => {
            const css = getComputedStyle(el);
            return [css.color, css.backgroundColor, css.boxShadow, css.opacity, css.cursor];
          };
          const before = await target.evaluate(paint);
          await target.hover();
          if (name === "signature") {
            assert(await target.isDisabled());
            assert.deepEqual(await target.evaluate(paint), before);
          } else {
            assert.notDeepEqual(await target.evaluate(paint), before);
          }
          await checkContrast();
          await p.mouse.move(0, 0);
        }
        if (name === "notify") {
          await f.getByRole("button", { name: "Success", exact: true }).click();
          await f.getByRole("button", { name: "Mark all as read" }).click();
          await checkContrast();
        }
        if (name === "map") {
          await f.locator(".tm-list button").first().click();
          await checkContrast();
        }
        if (name === "files") {
          const preview = f.locator(".tfm-preview");
          await preview.getByText("Choose a file to preview it.").waitFor();
          await f.getByRole("button", { name: "README.md" }).click();
          await preview.getByText(/A sample Rust workspace/).waitFor();
          await checkContrast();
        }
        if (["tour", "drawer", "popover", "modal"].includes(name)) {
          await f.locator("button").first().click();
          await f.locator("dialog[open], :popover-open, .panel:visible").first().waitFor();
          await checkContrast();
        }
        if (name === "terminal") {
          await f.getByRole("button", { name: "colors", exact: true }).click();
          await checkContrast();
        }
      }
      if (name === "code") {
        const source = f.getByLabel("Source code");
        for (const preset of ["Lagoon", "Midnight"]) {
          await $("#preset").selectOption(preset);
          await f.locator(".tce-tokens .keyword").first().waitFor();
          await source.fill('fn main() { println!("Hello"); }');
          const colors = await source.evaluate(el => {
            const tokens = el.parentElement.querySelector(".tce-tokens");
            return {
              text: getComputedStyle(el).color,
              background: getComputedStyle(el).backgroundColor,
              keyword: getComputedStyle(tokens.querySelector(".keyword")).color,
              string: getComputedStyle(tokens.querySelector(".string")).color,
            };
          });
          assert.equal(colors.text, "rgba(0, 0, 0, 0)");
          assert.equal(colors.background, "rgba(0, 0, 0, 0)");
          assert.notEqual(colors.keyword, colors.string);
        }
      }
      if (name === "tabs") {
        await f.getByRole("tab", { name: "Tasks" }).click();
        await f.getByText("Finish product photography").waitFor();
      }
      if (await $("#status.error").count())
        errors.push(name + " " + (await $("#status").innerText()));
    }
    // Simulate a browser that leaves srcdoc frames blank.
    await p.addInitScript(() => {
      Object.defineProperty(HTMLIFrameElement.prototype, "srcdoc", {
        set() {},
      });
    });
    await p.goto(base + "/playground?library=canvas");
    await f.locator(".tb-canvas canvas").waitFor();
    await $("#status").filter({ hasText: "Preview updated" }).waitFor();
    await $('#catalog a[href$="=cart"]').click();
    await f.getByText("Subtotal $31.00").waitFor();
    await f.getByText("Remove").first().click();
    await f.getByText("Subtotal $13.00").waitFor();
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

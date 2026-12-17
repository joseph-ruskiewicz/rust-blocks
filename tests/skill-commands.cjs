const assert = require("node:assert/strict");
const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright");
const fs = require("node:fs");

(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM,
  });
  try {
    const page = await browser.newPage({
      viewport: { width: 375, height: 840 },
      permissions: ["clipboard-read", "clipboard-write"],
    });
    const names = fs.readdirSync("skills/topcoat-blocks/references")
      .filter(file => file.endsWith(".md"))
      .map(file => file.slice(0, -3))
      .filter(name => !process.env.STATIC_ONLY || fs.existsSync("dist/" + name + "-embed.html"));
    const base = process.argv[2] || "https://topcoat-blocks.dev";
    assert(names.length > 0);
    for (const name of ["all", ...names]) {
      const native = ["graph", "prompt"].includes(name);
      const path =
        name === "all" ? "" : name + (native ? "/docs/installation" : "");
      await page.goto(base + "/" + path, {
        waitUntil: "domcontentloaded",
      });
      assert(await page.locator('a[href$="/skills/topcoat-blocks.zip"]').count(), name);
      const command = (client) =>
        "curl -fsSL https://topcoat-blocks.dev/install.sh | sh -s -- " +
        client;
      if (native) {
        assert.match(await page.locator("body").innerText(), /Antigravity CLI/);
        assert(
          (await page.locator("body").textContent()).includes(command("--global")),
          name,
        );
        continue;
      }
      const row = page.locator('[data-skill="topcoat-blocks"]').first();
      assert(await row.count(), name);
      await row.evaluate((element) => {
        for (let p = element.parentElement; p; p = p.parentElement)
          if (p.tagName === "DETAILS") p.open = true;
      });
      for (const client of ["--global", "codex", "claude", "agy"]) {
        await row.locator(".tb-native-select select").selectOption(client);
        const block = row.locator('[data-slot="code-block"]:visible');
        assert.equal(await block.locator("code").textContent(), command(client));
        const copy = block.getByRole("button", { name: "Copy code" });
        await copy.locator("svg:visible").waitFor({ timeout: 3000 });
        await copy.click();
        await block.getByRole("button", { name: "Copied" }).waitFor({ timeout: 3000 });
        assert.equal(
          await page.evaluate(() => navigator.clipboard.readText()),
          command(client),
        );
      }
    }
    console.log(
      "Checked installation commands on the homepage and",
      names.length,
      "library sites",
    );
  } finally {
    await browser.close();
  }
})();

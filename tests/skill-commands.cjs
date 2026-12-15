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
    const catalog = fs.readFileSync("dist/install.sh", "utf8");
    const names = [...catalog.matchAll(/topcoat-([a-z]+) [a-f0-9]{64}/g)].map(
      (m) => m[1],
    );
    assert(names.includes("grid"));
    for (const name of ["all", ...names]) {
      const native = ["graph", "prompt"].includes(name);
      const path =
        name === "all" ? "" : name + (native ? "/docs/installation" : "");
      await page.goto("https://rustblocks.dev/" + path, {
        waitUntil: "domcontentloaded",
      });
      const command = (client) =>
        "curl -fsSL https://rustblocks.dev/install.sh | sh -s -- " +
        client +
        " " +
        name;
      if (native) {
        assert(
          (await page.locator("body").textContent()).includes(command("codex")),
          name,
        );
        continue;
      }
      const row = page.locator('[data-skill="' + name + '"]').first();
      assert(await row.count(), name);
      await row.evaluate((element) => {
        for (let p = element.parentElement; p; p = p.parentElement)
          if (p.tagName === "DETAILS") p.open = true;
      });
      for (const client of ["codex", "claude", "gemini"]) {
        await row.locator("select").selectOption(client);
        assert.equal(await row.locator("code").textContent(), command(client));
        await row.locator("button").click();
        await row
          .getByText("Copied", { exact: true })
          .waitFor({ timeout: 3000 });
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

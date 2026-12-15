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
    const base = process.argv[2] || "http://127.0.0.1:39431/forms";
    await p.goto(base);
    const $ = (s) => p.locator(s),
      click = (s) => $(s).click();
    if (process.env.SHOT) await p.screenshot({ path: process.env.SHOT });
    const next = () => click("[type=submit]");
    await next();
    assert(await $("input[name=field_name]").getAttribute("aria-invalid"));
    await $("[name=field_name]").fill("Alex Lee");
    await $("[name=field_email]").fill("a@example.com");
    await next();
    await $("[name=field_team]").selectOption("Design");
    await $("[name=field_start]").fill("2027-02-18");
    await $("[name=field_location]").selectOption("Remote");
    assert(await $("[name=field_city]").isVisible());
    await $("[name=field_city]").fill("Reno");
    await next();
    await $("[name=field_contact]").fill("b@example.org");
    await click("[data-add]");
    await $("[name=field_contact]").last().fill("c@example.org");
    await next();
    assert.match(await $("dl").innerText(), /Reno/);
    await next();
    await p.getByText("Validation passed.").waitFor();
    await next();
    assert.equal(await $("[name=field_name]").inputValue(), "");
    const res = await p.evaluate(
      async () =>
        await (
          await fetch("/forms/validate", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: "{}",
          })
        ).json(),
    );
    assert(res.name && res.email && res.start);
    await p.setViewportSize({ width: 375, height: 850 });
    await p.waitForTimeout(200);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    await p.reload();
    await p.waitForTimeout(350);
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= 375));
    assert.deepEqual(errors, []);
    console.log("Passed", base);
  } finally {
    await browser.close();
  }
})();

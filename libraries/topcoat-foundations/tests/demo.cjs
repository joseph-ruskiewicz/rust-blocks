const { chromium } = require(process.env.PLAYWRIGHT_PATH || "playwright-core");
const assert = require("node:assert/strict");
(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM});
  try {
    const page = await browser.newPage({permissions:["clipboard-read","clipboard-write"]});
    page.setDefaultTimeout(3500);
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    const $ = selector => page.locator(selector);
    await page.goto(process.argv[2] || "https://topcoat-blocks.dev/foundations");
    assert.equal(await $("#built-ins .fb-sample").count(),34);
    assert.equal(await $("#extensions .fb-sample").count(),15);
    if (process.env.SHOT) await page.screenshot({path:process.env.SHOT});
    for (const [id,cmd] of [["button","topcoat ui add button"],["toast","topcoat-blocks add toast"]]) {
      await $("#"+id+" .fb-copy").click();
      assert.equal(await page.evaluate(() => navigator.clipboard.readText()),cmd);
    }
    await $(".fb-tools input").fill("input otp");
    assert.equal(await $(".fb-sample:visible").count(),1);
    await $(".tf-input_otp").fill("12a34");
    assert.equal(await $(".tf-input_otp").inputValue(),"1234");
    await $(".fb-tools input").fill("");
    await $(".tf-range").press("ArrowRight");
    assert.equal(await $(".tf-slider output").innerText(),"66");
    const toastButton = $("[data-show-toast]");
    const toastMessage = $(".tf-toast span");
    async function checkToast(visible) {
      assert.equal(await toastMessage.isVisible(), visible);
      assert.equal(await toastButton.innerText(), visible ? "Hide toast" : "Show toast");
    }
    await checkToast(false);
    await toastButton.click();
    await toastMessage.click();
    await checkToast(true);
    await $(".fb-tools input").click();
    await checkToast(false);
    await toastButton.click();
    await $(".tf-toast [aria-label=Dismiss]").click();
    await checkToast(false);
    await toastButton.click();
    await checkToast(true);
    await toastButton.click();
    await checkToast(false);
    await toastButton.click();
    await checkToast(true);
    await page.keyboard.press("Escape");
    await checkToast(false);
    await $(".tf-collapsible summary").click();
    assert(await $(".tf-collapsible p").isVisible());
    await $("[data-step='-1']").click();
    assert.equal(await $("[data-slides] > :visible").innerText(),"Winter");
    await $(".tf-context_menu > button").click({button:"right"});
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    assert.equal(await $("#context_menu output").innerText(),"Duplicate selected");
    await $(".tf-menubar button").first().press("ArrowDown");
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("Enter");
    assert.equal(await $("#menubar output").innerText(),"Cut selected");
    for (const name of ["dialog","alert_dialog","sheet"]) {
      await $("#"+name+" [data-open]").click();
      await $("#"+name+" dialog button").click();
    }
    for (const width of [1200,768,390,320]) {
      await page.setViewportSize({width,height:800});
      assert.deepEqual(await page.evaluate(() => [...document.querySelectorAll(".fb-sample")]
        .filter(c => c.scrollWidth > c.clientWidth + 1).map(c => c.id)),[],String(width));
      assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth),String(width));
    }
    await page.goto(new URL("/docs?library=foundations", page.url()).href);
    await $("#guide").waitFor();
    assert.equal(await $("#modules button").count(),49);
    await $("#modules button").filter({hasText:/^button$/}).click();
    assert.equal(await $("#commands").innerText(),"topcoat ui add button");
    await $("#modules button").filter({hasText:/^button_group$/}).click();
    assert.equal(await $("#commands").innerText(),"topcoat-blocks add button_group");
    assert.deepEqual(errors,[]);
    console.log("Foundations passed");
  } finally {await browser.close();}
})();

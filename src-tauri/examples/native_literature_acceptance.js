(async () => {
  const start = performance.now();
  let stage = 0;
  const wait = async (fn) => {
    stage += 1;
    for (let i = 0; i < 200; i++) {
      if (fn()) return;
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
    throw new Error(
      `Native view timed out at stage ${stage}: ${document.body.textContent.slice(-1500)}`,
    );
  };
  const button = (label) =>
    [...document.querySelectorAll("button")].find((node) =>
      node.textContent.trim().endsWith(label),
    );
  try {
    await wait(() => button("Literature Analysis"));
    button("Literature Analysis").click();
    await wait(() => button("Article Analysis"));
    button("Article Analysis").click();
    await wait(() =>
      [...document.querySelectorAll("option")].some((node) =>
        node.textContent.includes("Soil carbon"),
      ),
    );
    const option = [...document.querySelectorAll("option")].find((node) =>
      node.textContent.includes("Soil carbon"),
    );
    const select = option.parentElement;
    Object.getOwnPropertyDescriptor(
      HTMLSelectElement.prototype,
      "value",
    ).set.call(select, option.value);
    select.dispatchEvent(new Event("change", { bubbles: true }));
    await wait(() => document.body.textContent.includes("10.1234/soil-study"));
    button("Collection Analysis").click();
    await wait(() => document.querySelectorAll("figure svg").length === 8);
    if (!document.body.textContent.includes("1 unique articles"))
      throw new Error("Missing collection count");
    if (button("Datasets") || button("Monitoring") || button("Evidence Search"))
      throw new Error("Removed navigation remains");
    document.querySelector('[aria-label="Toggle color theme"]').click();
    await wait(() => document.documentElement.dataset.theme === "dark");
    await window.__TAURI_INTERNALS__.invoke("native_report", {
      message: `PASS: offline persisted article, DOI, collection, eight SVG figures, removed navigation and dark mode; ready in ${Math.round(performance.now() - start)} ms after page load.`,
      failed: false,
    });
  } catch (error) {
    await window.__TAURI_INTERNALS__.invoke("native_report", {
      message: String(error),
      failed: true,
    });
  }
})();

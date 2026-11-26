(async () => {
  const report = (message, failed = false) =>
    window.__TAURI_INTERNALS__.invoke("native_report", { message, failed });
  const button = (name) => {
    const buttons = [...document.querySelectorAll("button")];
    return (
      buttons.find((el) => el.textContent.trim() === name) ??
      buttons.find((el) => el.textContent.trim().endsWith(name))
    );
  };
  const wait = async (predicate, label) => {
    const deadline = Date.now() + 180000;
    while (!predicate()) {
      if (Date.now() > deadline) throw new Error(`Timed out: ${label}`);
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
  };
  const setInput = (input, value) => {
    Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value",
    ).set.call(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  };
  const number = (label) =>
    [...document.querySelectorAll("label")]
      .find((el) => el.textContent.startsWith(label))
      .querySelector("input");
  try {
    await wait(() => button("Citation Map"), "application mount");
    setInput(document.querySelector("#search"), "10.7717/peerj.4375");
    await new Promise((r) => setTimeout(r, 100));
    button("Search").click();
    await wait(
      () =>
        document.querySelector(".title-button") && !button("Search").disabled,
      "publication search",
    );
    button("Save").click();
    await wait(
      () => document.body.textContent.includes("Saved to your local library."),
      "save searched publication",
    );
    button("Monitor this search").click();
    await wait(
      () => document.body.textContent.includes("Search saved."),
      "save search",
    );
    button("Library").click();
    await wait(() => document.querySelector(".title-button"), "saved library");
    button("Select this page").click();
    button("Search selected evidence").click();
    await wait(() => button("Find evidence"), "evidence view");
    setInput(document.querySelector('input[maxlength="1000"]'), "open access");
    await new Promise((r) => setTimeout(r, 100));
    button("Find evidence").click();
    await wait(() => document.querySelector("blockquote"), "selected evidence");
    button("Timeline").click();
    await wait(() => document.querySelector("tbody tr"), "library timeline");
    button("Monitoring").click();
    await wait(() => button("Check now"), "persisted saved search");
    button("Datasets").click();
    await wait(
      () => document.querySelector('[aria-label="Search datasets"]'),
      "dataset view",
    );
    button("Settings").click();
    await wait(() => button("Use saved key"), "credential settings");
    document.querySelector('[aria-label="Toggle color theme"]').click();
    await wait(
      () => document.documentElement.dataset.theme === "dark",
      "dark theme",
    );
    document.querySelector('[aria-label="Toggle color theme"]').click();
    await report(
      "PASS: discovery, save, library, selected Evidence Search, timeline, saved search, dataset/settings pages and theme toggle.",
    );
    button("Citation Map").click();
    await wait(
      () => document.querySelector('[aria-label="OpenAlex work ID"]'),
      "citation view",
    );
    setInput(
      document.querySelector('[aria-label="OpenAlex work ID"]'),
      "W2741809807",
    );
    setInput(number("Maximum papers"), "60");
    setInput(number("API request budget"), "4");
    const direction = document.querySelector(
      '[aria-label="Citation direction"]',
    );
    direction.value = "both";
    direction.dispatchEvent(new Event("change", { bubbles: true }));
    await new Promise((r) => setTimeout(r, 100));
    button("Explore").click();
    await wait(
      () =>
        document.querySelectorAll(".citation-card").length > 1 &&
        !button("Explore").disabled,
      "real multi-hop network",
    );
    await wait(
      () => document.querySelector(".citation-insights"),
      "worker analysis",
    );
    const title = document.querySelector(".citation-anchor h2").textContent;
    const before = document.querySelectorAll(".citation-card").length;
    await report(
      `Rendered ${before} real papers with analysis and field-normalized metrics.`,
    );
    setInput(number("Maximum papers"), "100");
    await new Promise((r) => setTimeout(r, 100));
    button("Expand selected paper").click();
    await wait(
      () =>
        !button("Explore").disabled &&
        document.querySelectorAll(".citation-card").length > before,
      "incremental expansion",
    );
    if (document.querySelector(".citation-anchor h2").textContent !== title)
      throw new Error("Assessed paper changed during expansion");
    const after = document.querySelectorAll(".citation-card").length;
    const year = [...document.querySelectorAll("label")]
      .find((el) => el.textContent.startsWith("Publication year"))
      .querySelector("select");
    year.value = year.options[1].value;
    year.dispatchEvent(new Event("change", { bubbles: true }));
    await wait(
      () => document.querySelectorAll(".citation-card").length < after,
      "year filter",
    );
    year.value = "";
    year.dispatchEvent(new Event("change", { bubbles: true }));
    button("Network").click();
    await wait(
      () => document.querySelector(".citation-canvas canvas"),
      "chronological canvas",
    );
    button("Save to library").click();
    await wait(
      () => document.body.textContent.includes("Saved to library."),
      "native SQLite save",
    );
    await wait(
      () => document.querySelector(".citation-insights"),
      "expanded worker analysis",
    );
    document.querySelector(".citation-insights").open = false;
    await new Promise((r) => setTimeout(r, 500));
    document
      .querySelector(".citation-canvas")
      .scrollIntoView({ block: "center" });
    await report(
      `PASS: ${before} → ${after} papers, anchor preserved, year filter, worker analysis, chronological canvas and SQLite save. Window left open for visual inspection.`,
    );
  } catch (error) {
    await report(String(error), true);
  }
})();

// #213: menu Help «Mit KI verbinden»: instructions for Claude Desktop, Claude Code, ChatGPT Desktop and LM Studio, each
// with the place of the configuration and a setup line to copy. The app only shows and copies (AK4): no command of the
// desktop app besides app_info, no request outside the development server.
// Desktop app stand-in: every call recorded, app_info with a given path of the command line; the clipboard is
// replaced so that the test reads what was copied.
const { test, expect } = require("@playwright/test");
const { open, noErrors, previewIdle, prefs, settingsTab } = require("./helpers");

const MAC_CLI = "/Applications/VivaPlan.app/Contents/MacOS/vivaplan";
const WIN_CLI = "C:\\Program Files\\VivaPlan\\vivaplan.exe";

const PLAN_DIR = "/Users/test/Planungen";

/** #384: what the stand-in of the app says about the package for Claude Desktop (default: none in the bundle). */
const NO_PACKAGE = { outdated: false, bundled: false, older: false, offer: false, version: "1.2.3" };

async function openApp(page, cliPath, planDir = PLAN_DIR, picked = null, pkg = NO_PACKAGE) {
  await page.addInitScript(([cli, dir, chosen, mcpb]) => {
    window.__calls = []; window.__listeners = {}; window.__copied = [];
    Object.defineProperty(navigator, "clipboard", { value: { writeText: async t => { window.__copied.push(t); } } });
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          window.__calls.push(cmd);
          const example = async () => (await fetch("/api/example_plan", { method: "POST", body: "{}" })).json();
          if (cmd === "settings_get") return { disclaimerAccepted: 2, updateCheck: false };
          if (cmd === "first_start_language") return null;
          if (cmd === "startup_plan") return { path: "/x/Familie.vplan", plan: await example(), notice: null, first: false };
          if (cmd === "app_info") return { version: "1.2.3", buildEpoch: 1, cliPath: cli, planDir: dir };
          if (cmd === "pick_plan_folder") { window.__picked = args; return chosen; }
          if (cmd === "mcpb_status") return mcpb;
          if (cmd === "mcpb_install") { if (mcpb.installError) throw new Error(mcpb.installError); return null; }
          if (["settings_set", "set_dirty", "quit_app", "set_window_title", "set_menu_language", "open_link"].includes(cmd)) return null;
          const res = await fetch(`/api/${cmd}`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(args) });
          const j = await res.json(); if (!res.ok) throw new Error(j.error); return j;
        }
      },
      event: { listen: (name, cb) => { (window.__listeners[name] ??= []).push(cb); return Promise.resolve(() => {}); } }
    };
    window.__menu = id => { for (const cb of window.__listeners.menu || []) cb({ payload: id }); };
  }, [cliPath, planDir, picked, pkg]);
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  await page.goto("/#nobench");
  await page.waitForSelector("html[data-ready='1']");
  return errors;
}

/** Records every request that leaves the local development server (AK4: the app itself loads nothing). */
function external(page) {
  const out = [];
  page.on("request", r => { if (!/^http:\/\/127\.0\.0\.1:\d+\//.test(r.url()) && !r.url().startsWith("data:")) out.push(r.url()); });
  return out;
}

/** Opens the dialog through the menu; returns the commands sent to the desktop app meanwhile. */
async function openDialog(page) {
  const before = await page.evaluate(() => window.__calls.length);
  await page.evaluate(() => { lastCommand = {}; window.__menu("connectai"); });
  await expect(page.locator("#ask")).toHaveAttribute("open", "");
  await expect(page.locator("#connectAi")).toBeVisible();
  // #335: the estimate of the taxes next to the spending computes on its own like the preview, it is not the dialog's
  return page.evaluate(n => window.__calls.slice(n).filter(c => c !== "spending_taxes"), before);
}
const copyOf = async (page, locator) => {
  await locator.locator("button.aicopy").click();
  return page.evaluate(() => window.__copied.at(-1));
};

test.describe("Connect to AI (#213)", () => {
  test("AK2: menu Help «connectai» shows four programs, each with configuration and setup line to copy", async ({ page }) => {
    const ext = external(page);
    const errors = await openApp(page, MAC_CLI);
    await previewIdle(page); // the preview of the start computes on its own; only the dialog's commands count below
    const calls = await openDialog(page);
    await expect(page.locator("#askTitle")).toHaveText("Mit KI verbinden");
    const d = page.locator("#connectAi");
    await expect(d).toContainText("richtet nichts selbst ein");
    // path of the program on top, copyable
    const top = d.locator(":scope > .aicode");
    await expect(top.locator("pre")).toHaveText(MAC_CLI);
    expect(await copyOf(page, top)).toBe(MAC_CLI);
    await expect(top.locator("button.aicopy")).toHaveText("Kopiert ✓");
    await expect(top.locator("button.aicopy")).toHaveText("Kopieren", { timeout: 4000 });

    const sections = d.locator("section.aiprog");
    await expect(sections.locator("h4")).toHaveText(["Claude Desktop", "Claude Code", "ChatGPT Desktop", "LM Studio"]);
    const json = { mcpServers: { vivaplan: { command: MAC_CLI, args: ["mcp", "--allow-dir", PLAN_DIR] } } };
    const want = {
      claudeDesktop: { line: JSON.stringify(json), config: "claude_desktop_config.json" },
      claudeCode: { line: `claude mcp add --scope user vivaplan -- ${MAC_CLI} mcp --allow-dir ${PLAN_DIR}`, config: "Terminal" },
      chatgpt: { line: `[mcp_servers.vivaplan]\ncommand = '${MAC_CLI}'\nargs = ["mcp", "--allow-dir", "${PLAN_DIR}"]`, config: "/.codex/config.toml" },
      lmstudio: { line: JSON.stringify(json), config: "/.lmstudio/mcp.json" },
    };
    for (const [id, w] of Object.entries(want)) {
      const s = d.locator(`section[data-program="${id}"]`);
      await expect(s).toContainText(w.config);
      await expect(s.locator("pre")).toHaveText(w.line);
      expect(await copyOf(page, s)).toBe(w.line);
      // the setup line names the program with its full path
      expect(w.line).toContain(MAC_CLI);
    }
    // the dialog stays open while copying; Claude Desktop names the one-click package (macOS) of the version
    await expect(page.locator("#ask")).toHaveAttribute("open", "");
    if (await page.evaluate(() => IS_MAC)) await expect(d.locator('section[data-program="claudeDesktop"]')).toContainText("VivaPlan_1.2.3_aarch64.mcpb");
    // AK4: nothing set up, nothing loaded: only app_info (and #384 whether the bundle has a package) was asked, no
    // request left the computer
    expect(calls).toEqual(["app_info", "mcpb_status"]);
    expect(ext).toEqual([]);
    await noErrors(page, errors);
  });

  test("AK2: a path with spaces stays one argument in every setup line", async ({ page }) => {
    const errors = await openApp(page, WIN_CLI, "C:\\Users\\test\\Meine Planungen");
    await openDialog(page);
    const line = id => page.locator(`section[data-program="${id}"] pre`).textContent();
    expect(JSON.parse(await line("claudeDesktop")).mcpServers.vivaplan.command).toBe(WIN_CLI);
    expect(JSON.parse(await line("lmstudio")).mcpServers.vivaplan.command).toBe(WIN_CLI);
    expect(await line("claudeCode")).toBe(`claude mcp add --scope user vivaplan -- "${WIN_CLI}" mcp --allow-dir "C:\\Users\\test\\Meine Planungen"`);
    // TOML literal string: backslashes stay as they are; the arguments are basic strings with escaped backslashes
    expect(await line("chatgpt")).toContain(`command = '${WIN_CLI}'`);
    expect(await line("chatgpt")).toContain(`args = ["mcp", "--allow-dir", "C:\\\\Users\\\\test\\\\Meine Planungen"]`);
    await noErrors(page, errors);
  });

  test("AK2: without the path of the desktop app the dialog shows the usual path of the system", async ({ page }) => {
    const errors = await openApp(page, null);
    await openDialog(page);
    const usual = await page.evaluate(() => CLI_DEFAULT);
    expect(usual).toMatch(/vivaplan(\.exe)?$/);
    await expect(page.locator("#connectAi > .aicode pre")).toHaveText(usual);
    await expect(page.locator('section[data-program="claudeCode"] pre')).toContainText(usual);
    await noErrors(page, errors);
  });

  test("AK2, AK3: privacy note in the dialog, links to the help topics privacy and MCP server", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI);
    await openDialog(page);
    await expect(page.locator("#connectAi")).toContainText("lokalen Modell in LM Studio bleibt alles auf diesem Rechner");
    await page.locator('#connectAi a[data-topic="privacy"]').click();
    await expect(page.locator("#ask")).not.toHaveAttribute("open", "");
    await expect(page.locator("#help:not([hidden]) #helpBody")).toContainText("lokalen Modell");
    await openDialog(page);
    await page.locator("#connectAi").getByRole("link", { name: "Mehr zum MCP-Server" }).click();
    await expect(page.locator("#help:not([hidden]) #helpBody")).toContainText("Mit KI verbinden");
    await noErrors(page, errors);
  });

  test("AK2: the dialog in all four languages, without unknown texts", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI);
    const want = { de: "Mit KI verbinden", en: "Connect to AI", fr: "Connecter à une IA", it: "Collegare a un’IA" };
    for (const [lang, title] of Object.entries(want)) {
      await page.evaluate(l => I18n.use(l), lang);
      await openDialog(page);
      await expect(page.locator("#askTitle")).toHaveText(title);
      await expect(page.locator("#connectAi")).not.toContainText(/\bai\.[a-zA-Z]/);
      await expect(page.locator("#connectAi button.aicopy")).toHaveCount(5);
      const t = await (await page.request.get(`/i18n/${lang}.json`)).json();
      expect(t["menu.help.connectAi"]).toBe(`${title} …`);
      await page.evaluate(() => $("#ask").close());
    }
    await noErrors(page, errors);
  });

  test("AK3: help topic privacy: with a cloud AI data goes to its provider, with a local model it stays (four languages)", async ({ page }) => {
    const errors = await open(page);
    const want = { de: ["Cloud-KI", "Anbieter", "lokalen Modell", "bleiben sie auf Ihrem Rechner"],
      en: ["cloud AI", "provider", "local model", "stays on your computer"],
      fr: ["IA dans le cloud", "fournisseur", "modèle local", "restent sur votre ordinateur"],
      it: ["IA nel cloud", "fornitore", "modello locale", "restano sul Suo computer"] };
    for (const [lang, words] of Object.entries(want)) {
      await page.evaluate(l => I18n.use(l), lang);
      await page.evaluate(() => Help.show("privacy"));
      for (const w of words) await expect(page.locator("#help:not([hidden]) #helpBody")).toContainText(w);
    }
    expect(await page.evaluate(() => Help.check())).toEqual([]);
    await noErrors(page, errors);
  });

  test("AK2: in the browser (development server) the dialog opens with the usual path", async ({ page }) => {
    const ext = external(page);
    const errors = await open(page);
    await page.evaluate(() => showConnectAi());
    await expect(page.locator("#connectAi section.aiprog")).toHaveCount(4);
    await expect(page.locator("#connectAi > .aicode pre")).toHaveText(await page.evaluate(() => CLI_DEFAULT));
    expect(ext).toEqual([]);
    await noErrors(page, errors);
  });
});

test.describe("Plan folder for every AI (#263)", () => {
  const lines = page => page.locator("#connectAi section.aiprog pre").allTextContents();
  const argsOf = async page => {
    const [desktop, code, chatgpt, lm] = await lines(page);
    return {
      desktop: JSON.parse(desktop).mcpServers.vivaplan.args, lm: JSON.parse(lm).mcpServers.vivaplan.args,
      code: code.split(" -- ")[1], chatgpt: JSON.parse(chatgpt.split("args = ")[1]),
    };
  };

  test("AK4: the folder of the last plan is suggested and set as --allow-dir into all four setup lines", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI);
    await openDialog(page);
    await expect(page.locator("#aiDir")).toHaveText(PLAN_DIR);
    await expect(page.locator("#connectAi")).toContainText("nur in diesem Ordner und seinen Unterordnern");
    const want = ["mcp", "--allow-dir", PLAN_DIR];
    const a = await argsOf(page);
    expect(a.desktop).toEqual(want);
    expect(a.lm).toEqual(want);
    expect(a.chatgpt).toEqual(want);
    expect(a.code).toBe(`${MAC_CLI} ${want.join(" ")}`);
    // the copied line is the shown one
    const s = page.locator('section[data-program="claudeCode"]');
    expect(await copyOf(page, s)).toBe(await s.locator("pre").textContent());
    await noErrors(page, errors);
  });

  test("AK4: «Choose folder …» opens the folder dialog at the shown folder and puts the chosen one into every line", async ({ page }) => {
    const chosen = "/Users/test/Andere Pläne";
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, chosen);
    await openDialog(page);
    const button = page.locator('#connectAi [data-action="ai-folder"]');
    await expect(button).toHaveText("Ordner wählen …");
    await button.click();
    await expect(page.locator("#aiDir")).toHaveText(chosen);
    expect(await page.evaluate(() => window.__picked)).toEqual({ start: PLAN_DIR });
    const a = await argsOf(page);
    for (const args of [a.desktop, a.lm, a.chatgpt]) expect(args).toEqual(["mcp", "--allow-dir", chosen]);
    expect(a.code).toBe(`${MAC_CLI} mcp --allow-dir "${chosen}"`);
    expect(await copyOf(page, page.locator('section[data-program="lmstudio"]'))).toContain(chosen);
    await noErrors(page, errors);
  });

  test("AK4: cancelling the folder dialog keeps the folder; without a last plan the documents folder", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI, "/Users/test/Documents", null);
    await openDialog(page);
    await expect(page.locator("#aiDir")).toHaveText("/Users/test/Documents");
    await page.locator('#connectAi [data-action="ai-folder"]').click();
    await expect.poll(() => page.evaluate(() => window.__picked)).toEqual({ start: "/Users/test/Documents" });
    await expect(page.locator("#aiDir")).toHaveText("/Users/test/Documents");
    expect((await argsOf(page)).desktop).toEqual(["mcp", "--allow-dir", "/Users/test/Documents"]);
    await noErrors(page, errors);
  });

  test("AK5: switch «read only», off by default, adds --read-only to every line and removes it again", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI);
    await openDialog(page);
    const box = page.locator("#aiReadOnly");
    await expect(box).not.toBeChecked();
    await expect(page.locator("#connectAi .aiopt")).toContainText("nicht speichern");
    await box.check();
    let a = await argsOf(page);
    for (const args of [a.desktop, a.lm, a.chatgpt]) expect(args).toEqual(["mcp", "--allow-dir", PLAN_DIR, "--read-only"]);
    expect(a.code).toMatch(/ --read-only$/);
    expect(await copyOf(page, page.locator('section[data-program="chatgpt"]'))).toContain('"--read-only"]');
    await box.uncheck();
    a = await argsOf(page);
    expect(a.desktop).toEqual(["mcp", "--allow-dir", PLAN_DIR]);
    await noErrors(page, errors);
  });

  test("AK4, AK5: the folder row and the switch in all four languages, without unknown texts", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI);
    const want = { de: "Ordner wählen …", en: "Choose folder …", fr: "Choisir le dossier …", it: "Scegliere la cartella …" };
    for (const [lang, label] of Object.entries(want)) {
      await page.evaluate(l => I18n.use(l), lang);
      await openDialog(page);
      await expect(page.locator('#connectAi [data-action="ai-folder"]')).toHaveText(label);
      await expect(page.locator("#connectAi")).not.toContainText(/\b(ai|dialog)\.[a-zA-Z]/);
      if (await page.evaluate(() => IS_MAC)) await expect(page.locator('section[data-program="claudeDesktop"]')).toContainText("Plan folder");
      await page.evaluate(() => $("#ask").close());
    }
    await noErrors(page, errors);
  });
});

test.describe("Incognito chats and privacy (#298)", () => {
  test("AK6, AK3: the dialog names incognito chats and links to the paragraph in «Connecting AI programs»", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI);
    await openDialog(page);
    await expect(page.locator("#aiIncognito")).toContainText("Auch in Inkognito-Chats von Claude steht VivaPlan zur Verfügung");
    const link = page.locator('#aiIncognito a[data-topic="ref-mcp"]');
    await expect(link).toHaveText("Inkognito-Chats");
    await link.click();
    await expect(page.locator("#ask")).not.toHaveAttribute("open", "");
    const body = page.locator("#help:not([hidden]) #helpBody");
    await expect(body).toContainText("Inkognito-Chats:");
    await expect(body).toContainText("wie in einem normalen Chat zur Verfügung");
    await noErrors(page, errors);
  });

  test("AK4: the privacy note says that names are replaced, amounts and dates go to the provider", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI);
    await openDialog(page);
    const note = page.locator("#connectAi").getByText(/^Datenschutz:/);
    await expect(note).toContainText("ersetzt Namen von Personen");
    await expect(note).toContainText("Beträge und Daten wie Geburtsdaten gehen unverändert an den Anbieter");
    await noErrors(page, errors);
  });

  test("AK2, AK5: help paragraph «Incognito chats» with its alternatives and keyword, four languages", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI);
    const want = {
      de: ["Inkognito-Chats:", "wie in einem normalen Chat zur Verfügung", "normalen Chat", "Gedächtnis", "LM Studio", "Inkognito-Chats"],
      en: ["Incognito chats:", "available as in a normal chat", "normal chat", "memory", "LM Studio", "Incognito chats"],
      fr: ["Chats incognito :", "disponible comme dans un chat normal", "chat normal", "mémoire", "LM Studio", "Chats incognito"],
      it: ["Chat in incognito:", "disponibile come in una chat normale", "chat normale", "memoria", "LM Studio", "Chat in incognito"] };
    for (const [lang, [head, available, normal, memory, local, linkText]] of Object.entries(want)) {
      await page.evaluate(l => I18n.use(l), lang);
      await page.evaluate(() => Help.show("ref-mcp"));
      const body = page.locator("#help:not([hidden]) #helpBody");
      for (const w of [head, available, normal, memory, local]) await expect(body).toContainText(w);
      await page.evaluate(q => Help.show("search:" + q), lang === "de" ? "inkognito" : "incognito");
      await expect(page.locator('#help:not([hidden]) #helpBody a[data-topic="ref-mcp"]').first()).toBeVisible();
      await openDialog(page);
      await expect(page.locator('#aiIncognito a[data-topic="ref-mcp"]')).toHaveText(linkText);
      await expect(page.locator("#connectAi")).not.toContainText(/\bai\.[a-zA-Z]/);
      await page.evaluate(() => $("#ask").close());
    }
    expect(await page.evaluate(() => Help.check())).toEqual([]);
    await noErrors(page, errors);
  });
});

test.describe("Fields the app does not show, set by an AI (#333)", () => {
  test("AK6: opening a plan with a spending factor names it and offers to reset it; the variation starts from it", async ({ page }) => {
    const errors = await open(page);
    // a plan as an AI could have saved it: factor 0.85 without an input in the app
    const shown = page.evaluate(async () => { const p = await examplePlan(); p.flows.spendingFactor = 0.85; await showNotes(await adopt(p)); });
    await expect(page.locator("#askTitle")).toHaveText("Werte ohne Eingabefeld");
    await expect(page.locator('#askText li[data-hidden="flows.spendingFactor"]')).toHaveText("Faktor auf die Lebenshaltung (ohne Wohnen) = 0.85");
    // the variation of the spending takes the stored value as the current one
    expect(await page.evaluate(() => sweepNow("flows.spendingFactor"))).toBe(0.85);
    await page.locator('#ask button[value="ok"]').click();
    await shown;
    expect(await page.evaluate(() => state.flows.spendingFactor)).toBeUndefined();
    expect(await page.evaluate(() => sweepNow("flows.spendingFactor"))).toBe(1);
    // keep: the value stays
    const kept = page.evaluate(async () => { const p = await examplePlan(); p.flows.spendingFactor = 0.9; await showNotes(await adopt(p)); });
    await page.locator('#ask button[value="discard"]').click();
    await kept;
    expect(await page.evaluate(() => state.flows.spendingFactor)).toBe(0.9);
    // without such a value no question
    await page.evaluate(async () => { await showNotes(await adopt(await examplePlan())); });
    await expect(page.locator("#ask")).not.toHaveAttribute("open", "");
    await noErrors(page, errors);
  });
});

test.describe("Outdated package for Claude Desktop (#384)", () => {
  /** Opens the browser with the test access `#mcpb=<n>` and waits for the answer of the development server. */
  async function start(page, api) {
    const answer = page.waitForResponse(r => r.url().endsWith("/api/mcpb_status"));
    const errors = await open(page, `mcpb=${api}`);
    await answer;
    return errors;
  }

  test("AK2: a recorded number below the smallest accepted one shows the hint with the button", async ({ page }) => {
    const ext = external(page);
    const errors = await start(page, 0);
    const d = page.locator("#mcpbOffer");
    await expect(d).toHaveAttribute("open", "");
    await expect(page.locator("#mcpbOfferTitle")).toHaveText("Das KI-Paket in Claude Desktop ist veraltet");
    await expect(page.locator("#mcpbInstall")).toHaveText("KI-Paket aktualisieren");
    await expect(page.locator("#mcpbInstall")).toBeVisible();
    // AK3: the button asks the app to open the package of its bundle and closes the hint; nothing is loaded
    const install = page.waitForRequest(r => r.url().endsWith("/api/mcpb_install"));
    await page.locator("#mcpbInstall").click();
    await install;
    await expect(d).not.toHaveAttribute("open", "");
    expect(ext).toEqual([]);
    await noErrors(page, errors);
  });

  test("AK2: no hint with a matching number or without a record", async ({ context }) => {
    for (const api of [1, "none"]) {
      const page = await context.newPage(); // a new page: only the hash would change, and the app would not start anew
      const errors = await start(page, api);
      await expect(page.locator("html")).toHaveAttribute("data-ready", "1");
      await expect(page.locator("#mcpbOffer")).not.toHaveAttribute("open", "");
      await noErrors(page, errors);
    }
  });

  test("AK2: the desktop app shows the hint at the start only for an outdated package, «later» closes it", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, null, { outdated: true, bundled: true });
    await expect(page.locator("#mcpbOffer")).toHaveAttribute("open", "");
    await page.locator("#mcpbLater").click();
    await expect(page.locator("#mcpbOffer")).not.toHaveAttribute("open", "");
    expect(await page.evaluate(() => window.__calls.includes("mcpb_install"))).toBe(false);
    await noErrors(page, errors);
  });

  test("AK2: no hint in the desktop app with a matching package", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, null, { outdated: false, bundled: true });
    await expect.poll(() => page.evaluate(() => window.__calls.includes("mcpb_status"))).toBe(true);
    await expect(page.locator("#mcpbOffer")).not.toHaveAttribute("open", "");
    await noErrors(page, errors);
  });

  test("AK4: «connect to AI» offers the button for Claude Desktop also without a hint", async ({ page }) => {
    const ext = external(page);
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, null, { outdated: false, bundled: true });
    await openDialog(page);
    const claude = page.locator('#connectAi section[data-program="claudeDesktop"]');
    const button = claude.locator('button[data-action="mcpb-install"]');
    await expect(button).toHaveText("KI-Paket installieren");
    await expect(claude).not.toContainText(".mcpb herunter");
    await button.click();
    expect(await page.evaluate(() => window.__calls.filter(c => c === "mcpb_install"))).toEqual(["mcpb_install"]);
    expect(ext).toEqual([]);
    await noErrors(page, errors);
  });

  test("AK5: hint and button in all four languages, without unknown texts", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, null, { outdated: true, bundled: true });
    await page.locator("#mcpbLater").click();
    const want = { de: "veraltet", en: "outdated", fr: "obsolète", it: "obsoleto" };
    for (const [lang, word] of Object.entries(want)) {
      await page.evaluate(l => I18n.use(l), lang);
      await expect(page.locator("#mcpbOfferTitle")).toContainText(word);
      await expect(page.locator("#mcpbOffer")).not.toContainText(/\bmcpb\.[a-zA-Z]/);
      await openDialog(page);
      await expect(page.locator('#connectAi button[data-action="mcpb-install"]')).not.toHaveText(/\./);
      await expect(page.locator("#connectAi")).not.toContainText(/\bai\.[a-zA-Z]/);
      await page.evaluate(() => $("#ask").close());
    }
    await noErrors(page, errors);
  });
});

test.describe("Offer of the package after an update of the app (#412)", () => {
  /** #412: what the app says after an update: an older package, one in the bundle, not yet offered. */
  const OFFER = { outdated: false, bundled: true, older: true, offer: true, version: "1.2.3" };

  test("AK2, AK3: an older package is offered at the start, «Öffnen» opens the package of the bundle", async ({ page }) => { // check-english: allow (UI text)
    const ext = external(page);
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, null, OFFER);
    const d = page.locator("#mcpbUpdate");
    await expect(d).toHaveAttribute("open", "");
    await expect(page.locator("#mcpbUpdateTitle")).toHaveText("KI-Paket für Claude Desktop aktualisieren");
    await expect(page.locator("#mcpbUpdateText")).toHaveText("Das KI-Paket für Claude Desktop wird auf 1.2.3 aktualisiert. Bitte im Fenster von Claude bestätigen und Claude Desktop danach neu starten.");
    await expect(page.locator("#mcpbOffer")).not.toHaveAttribute("open", "");
    await page.locator("#mcpbUpdateOpen").click();
    await expect(d).not.toHaveAttribute("open", "");
    expect(await page.evaluate(() => window.__calls.filter(c => c === "mcpb_install"))).toEqual(["mcpb_install"]);
    expect(ext).toEqual([]);
    await noErrors(page, errors);
  });

  test("AK3: «Später» closes the offer without opening the package", async ({ page }) => { // check-english: allow (UI text)
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, null, OFFER);
    await expect(page.locator("#mcpbUpdate")).toHaveAttribute("open", "");
    await page.locator("#mcpbUpdateLater").click();
    await expect(page.locator("#mcpbUpdate")).not.toHaveAttribute("open", "");
    expect(await page.evaluate(() => window.__calls.includes("mcpb_install"))).toBe(false);
    await noErrors(page, errors);
  });

  test("AK4: an error of the opening stays in the dialog with the way out", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, null, { ...OFFER, installError: "no program" });
    const d = page.locator("#mcpbUpdate");
    await page.locator("#mcpbUpdateOpen").click();
    await expect(page.locator("#mcpbUpdateStatus")).toContainText("no program");
    await expect(page.locator("#mcpbUpdateStatus")).toContainText("Hilfe → Mit KI verbinden …");
    await expect(d).toHaveAttribute("open", "");
    await page.locator("#mcpbUpdateLater").click();
    await expect(d).not.toHaveAttribute("open", "");
    await noErrors(page, errors);
  });

  test("AK2, AK3, AK5: no offer when the app does not offer (same or newer package, already offered, setting off)", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, null, { ...OFFER, offer: false });
    await expect.poll(() => page.evaluate(() => window.__calls.includes("mcpb_status"))).toBe(true);
    await expect(page.locator("html")).toHaveAttribute("data-ready", "1");
    await expect(page.locator("#mcpbUpdate")).not.toHaveAttribute("open", "");
    await noErrors(page, errors);
  });

  test("AK6: with an outdated contract only the hint of #384 appears", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, null, { ...OFFER, outdated: true });
    await expect(page.locator("#mcpbOffer")).toHaveAttribute("open", "");
    await expect(page.locator("#mcpbUpdate")).not.toHaveAttribute("open", "");
    await noErrors(page, errors);
  });

  test("AK1, AK2: the test access with an older version shows the offer, with a newer one not", async ({ context }) => {
    for (const [version, shown] of [["0.0.1", true], ["99.0.0", false], ["abc", false]]) {
      const page = await context.newPage();
      const answer = page.waitForResponse(r => r.url().endsWith("/api/mcpb_status"));
      const errors = await open(page, `mcpbv=${version}`);
      await answer;
      await expect(page.locator("html")).toHaveAttribute("data-ready", "1");
      if (shown) await expect(page.locator("#mcpbUpdate")).toHaveAttribute("open", "");
      else await expect(page.locator("#mcpbUpdate")).not.toHaveAttribute("open", "");
      await noErrors(page, errors);
      await page.close();
    }
  });

  test("AK5: the setting is in the settings, tab «Allgemein», on by default, and can be switched off", async ({ page }) => {
    const errors = await open(page);
    await page.locator('[data-action="settings"]').first().click();
    await settingsTab(page, "general");
    const box = page.locator("#set-mcpbAutoOffer");
    await expect(page.locator("#setpanel-general")).toContainText("Nach Updates das KI-Paket für Claude Desktop automatisch anbieten");
    await expect(box).toBeChecked();
    await box.uncheck();
    await page.locator("#settingsSave").click();
    expect((await prefs(page)).mcpbAutoOffer).toBe(false);
    await page.locator('[data-action="settings"]').first().click();
    await expect(page.locator("#set-mcpbAutoOffer")).not.toBeChecked();
    await noErrors(page, errors);
  });

  test("AK7: offer and setting in all four languages, without unknown texts", async ({ page }) => {
    const errors = await openApp(page, MAC_CLI, PLAN_DIR, null, { ...OFFER, installError: "x" });
    await page.locator("#mcpbUpdateOpen").click();
    const want = { de: "Claude Desktop", en: "Claude Desktop", fr: "Claude Desktop", it: "Claude Desktop" };
    for (const lang of Object.keys(want)) {
      await page.evaluate(l => I18n.use(l), lang);
      await expect(page.locator("#mcpbUpdateTitle")).toContainText(want[lang]);
      await expect(page.locator("#mcpbUpdate")).not.toContainText(/\bmcpb\.[a-zA-Z]/);
    }
    for (const lang of Object.keys(want)) {
      const texts = await page.evaluate(async l => { await I18n.use(l); return [tr("mcpb.updateText", { version: "9" }), tr("mcpb.openFailed", { reason: "r" }), tr("settings.mcpbAutoOffer"), tr("mcpb.open")]; }, lang);
      for (const t of texts) expect(t).not.toMatch(/^(mcpb|settings)\./);
      expect(texts[0]).toContain("9");
    }
    await noErrors(page, errors);
  });
});

test.describe("Package for Claude Desktop per platform (#321)", () => {
  /** The dialog as on another system: navigator.platform set before the scripts of the app read it. */
  async function claudeSection(page, platformName) {
    await page.addInitScript(p => Object.defineProperty(Navigator.prototype, "platform", { get: () => p }), platformName);
    const errors = await openApp(page, platformName === "Win32" ? WIN_CLI : MAC_CLI);
    await openDialog(page);
    return { errors, claude: page.locator('#connectAi section[data-program="claudeDesktop"]') };
  }

  test("AK5: Windows names the package of its own platform, macOS keeps its own", async ({ page }) => {
    const { errors, claude } = await claudeSection(page, "Win32");
    await expect(claude).toContainText("VivaPlan_1.2.3_x64.mcpb");
    await expect(claude).not.toContainText("aarch64");
    await noErrors(page, errors);
  });

  test("AK5: macOS still names the aarch64 package", async ({ page }) => {
    const { errors, claude } = await claudeSection(page, "MacIntel");
    await expect(claude).toContainText("VivaPlan_1.2.3_aarch64.mcpb");
    await noErrors(page, errors);
  });

  test("AK5: Linux has no package and no hint", async ({ page }) => {
    const { errors, claude } = await claudeSection(page, "Linux x86_64");
    await expect(claude).toBeVisible();
    await expect(claude).not.toContainText(".mcpb");
    await noErrors(page, errors);
  });
});

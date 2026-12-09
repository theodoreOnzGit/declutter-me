(() => {
  const STORAGE_KEY = "dun_blur_web_demo_v1_1";

  const DAY_MODES = [
    { id: "WORK_DAY", label: "Work Day", buckets: ["WORK", "PASSION"] },
    { id: "FAMILY_DAY", label: "Family Day", buckets: ["FAMILY", "FRIENDS"] },
    { id: "HOLIDAY", label: "Holiday", buckets: ["FAMILY", "FRIENDS", "PASSION"] },
    { id: "REST_DAY", label: "Rest Day", buckets: ["PASSION", "FAMILY"] },
  ];

  const ENERGIES = [
    { id: "DEEP", label: "Deep", rank: 3 },
    { id: "STEADY", label: "Steady", rank: 2 },
    { id: "LOW", label: "Low", rank: 1 },
  ];

  function createSampleProfile(profile) {
    if (profile === "home") {
      return {
        dayMode: "FAMILY_DAY",
        energy: "STEADY",
        briefingCompleted: true,
        nextId: 100,
        items: [
          {
            id: 1,
            title: "Plan weekend dinner with family",
            bucket: "FAMILY",
            lens: "MANAGER",
            energyReq: "LOW",
            importance: 3,
            estMinutes: 30,
            status: "ACTIVE",
            breadcrumb: "Check if Saturday 6pm works for everyone.",
            waitingOn: "Mom & sister group chat",
            freshness: 1.0,
          },
          {
            id: 2,
            title: "Sort holiday photos into shared album",
            bucket: "PASSION",
            lens: "MAKER",
            energyReq: "STEADY",
            importance: 2,
            estMinutes: 45,
            status: "ACTIVE",
            breadcrumb: "Culled Kyoto day 1–2; start from Fushimi Inari set.",
            workspaceRef: "photos/kyoto-2026",
            freshness: 0.92,
          },
          {
            id: 3,
            title: "Catch up with Wei Ming over kopi",
            bucket: "FRIENDS",
            lens: "MANAGER",
            energyReq: "LOW",
            importance: 2,
            estMinutes: 60,
            status: "ACTIVE",
            breadcrumb: "He's free Sunday morning near Tiong Bahru.",
            freshness: 0.85,
          },
          {
            id: 4,
            title: "Renew passport before Q2 trip",
            bucket: "FAMILY",
            lens: "MANAGER",
            energyReq: "LOW",
            importance: 2,
            estMinutes: 25,
            status: "PARKED",
            waitingOn: "Updated digital photo",
            freshness: 0.68,
          },
        ],
        anchors: [
          { id: "h-a1", title: "Family Lunch", start: "12:00", end: "13:30" },
        ],
        blocks: [
          { id: 1, itemId: 1, start: "10:00", end: "10:30", state: "ACCEPTED" },
          { id: 2, itemId: 3, start: "15:00", end: "16:00", state: "DRAFT" },
        ],
        rawDumps: [],
      };
    }

    return {
      dayMode: "WORK_DAY",
      energy: "STEADY",
      briefingCompleted: true,
      nextId: 100,
      items: [
        {
          id: 1,
          title: "Prototype Turso vector_top_k routing benchmark",
          bucket: "WORK",
          lens: "MAKER",
          energyReq: "DEEP",
          importance: 3,
          estMinutes: 120,
          status: "ACTIVE",
          breadcrumb: "Finished fixture setup; measure p95 query latency under 20ms.",
          workspaceRef: "declutter-me@develop",
          freshness: 1.0,
        },
        {
          id: 2,
          title: "Confirm Q3 hardware budget sign-off with Priya",
          bucket: "WORK",
          lens: "MANAGER",
          energyReq: "STEADY",
          importance: 2,
          estMinutes: 30,
          status: "ACTIVE",
          breadcrumb: "Sent cost table yesterday; verify final SKU lead times.",
          waitingOn: "Priya (Finance)",
          freshness: 0.95,
        },
        {
          id: 3,
          title: "Test local-only Android capture widget with 3 friends",
          bucket: "PASSION",
          lens: "BET",
          energyReq: "STEADY",
          importance: 3,
          estMinutes: 60,
          status: "ACTIVE",
          breadcrumb: "APK loads cleanly; observe if 2×2 desk feels calm.",
          riskiestBet: "People will use a zero-metadata 1-tap sink instead of self-chat.",
          freshness: 0.9,
        },
        {
          id: 4,
          title: "Email supplier on revised lead-time schedule",
          bucket: "WORK",
          lens: "MANAGER",
          energyReq: "LOW",
          importance: 2,
          estMinutes: 20,
          status: "PARKED",
          freshness: 0.72,
        },
        {
          id: 5,
          title: "Waiting on vendor security questionnaire",
          bucket: "WORK",
          lens: "MANAGER",
          energyReq: "LOW",
          importance: 2,
          estMinutes: 20,
          status: "WAITING_ON",
          waitingOn: "Alex (Security)",
          breadcrumb: "Follow up Thursday if no reply.",
          freshness: 0.75,
        },
        {
          id: 6,
          title: "Draft architecture note on dual-corpus ATTACH",
          bucket: "WORK",
          lens: "MAKER",
          energyReq: "DEEP",
          importance: 2,
          estMinutes: 90,
          status: "PARKED",
          workspaceRef: "declutter-me/docs",
          freshness: 0.62,
        },
      ],
      anchors: [
        { id: "w-a1", title: "Team Standup", start: "10:00", end: "10:30" },
        { id: "w-a2", title: "Architecture Sync", start: "14:00", end: "15:00" },
      ],
      blocks: [
        { id: 1, itemId: 1, start: "10:30", end: "12:30", state: "ACCEPTED" },
        { id: 2, itemId: 2, start: "13:00", end: "13:30", state: "DRAFT" },
        { id: 3, itemId: 3, start: "15:15", end: "16:15", state: "DRAFT" },
      ],
      rawDumps: [],
    };
  }

  function loadStore() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (raw) return JSON.parse(raw);
    } catch (_) {}
    return {
      profile: "work",
      theme: "light",
      profiles: {
        work: createSampleProfile("work"),
        home: createSampleProfile("home"),
      },
    };
  }

  let store = loadStore();
  let currentScreen = "desk"; // desk | timeline | vault
  let vaultSearch = "";
  let focusedItemId = null;
  let focusSeconds = 0;
  let focusTimerHandle = null;
  let toastHandle = null;

  function saveStore() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(store));
    } catch (_) {}
  }

  function activeData() {
    return store.profiles[store.profile];
  }

  function applyTheme() {
    document.body.dataset.profile = store.profile;
    let resolved = store.theme;
    if (resolved === "system") {
      resolved = window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
    }
    document.body.dataset.theme = resolved;
    const meta = document.getElementById("theme-color-meta");
    if (meta) {
      meta.content = resolved === "dark" ? "#12161b" : "#f7f8fa";
    }
  }

  function showToast(msg) {
    const el = document.getElementById("toast");
    el.textContent = msg;
    el.classList.remove("hidden");
    clearTimeout(toastHandle);
    toastHandle = setTimeout(() => el.classList.add("hidden"), 2200);
  }

  function escapeHtml(s) {
    return String(s ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function getSnapshot() {
    const data = activeData();
    const modeObj = DAY_MODES.find((m) => m.id === data.dayMode) || DAY_MODES[0];
    const energyObj = ENERGIES.find((e) => e.id === data.energy) || ENERGIES[1];

    const nonDone = data.items.filter((i) => i.status !== "DONE");
    const activeCandidates = [];
    const vaultItems = [];

    for (const item of nonDone) {
      if (item.status === "ACTIVE" && modeObj.buckets.includes(item.bucket)) {
        activeCandidates.push(item);
      } else {
        vaultItems.push(item);
      }
    }

    const energyRank = (id) => (ENERGIES.find((e) => e.id === id)?.rank ?? 2);
    activeCandidates.sort((a, b) => {
      const score = (it) => {
        const diff = energyRank(it.energyReq) - energyObj.rank;
        const eScore = diff === 0 ? 3 : diff < 0 ? 2 : 0;
        return eScore * 10 + (it.importance || 2);
      };
      return score(b) - score(a) || a.id - b.id;
    });

    const topThree = activeCandidates.slice(0, 3);
    for (const overflow of activeCandidates.slice(3)) {
      vaultItems.push(overflow);
    }

    const timeline = [
      ...data.anchors.map((a) => ({
        id: a.id,
        kind: "HARD_ANCHOR",
        title: a.title,
        start: a.start,
        end: a.end,
      })),
      ...data.blocks
        .filter((b) => b.state !== "VETOED")
        .map((b) => {
          const item = data.items.find((i) => i.id === b.itemId);
          return {
            id: `fb-${b.id}`,
            blockId: b.id,
            kind: b.state === "ACCEPTED" ? "FLUID_ACCEPTED" : "FLUID_DRAFT",
            title: item ? item.title : "Focus Block",
            start: b.start,
            end: b.end,
          };
        }),
    ].sort((a, b) => a.start.localeCompare(b.start));

    const untriaged = data.rawDumps.filter((d) => d.state === "UNTRIAGED");
    const pendingDecisions = untriaged.length >= 3 ? untriaged : [];

    return {
      dayMode: modeObj,
      energy: energyObj,
      topThree,
      vaultItems,
      timeline,
      untriagedCount: untriaged.length,
      pendingDecisions,
    };
  }

  function render() {
    applyTheme();
    const snap = getSnapshot();

    const titleEl = document.getElementById("top-title");
    titleEl.textContent =
      currentScreen === "desk"
        ? "dun-blur"
        : currentScreen === "timeline"
        ? "Timeline"
        : "Vault";

    const main = document.getElementById("main-viewport");
    if (currentScreen === "desk") {
      renderDesk(main, snap);
    } else if (currentScreen === "timeline") {
      renderTimeline(main, snap);
    } else {
      renderVault(main, snap);
    }

    renderFocusOverlay();
  }

  function renderDesk(container, snap) {
    const slots = [0, 1, 2].map((idx) => {
      const item = snap.topThree[idx];
      if (!item) {
        return `<button class="desk-tile empty-tile" data-action="add-item">Open slot</button>`;
      }
      const alpha = Math.max(0.42, Math.min(1, item.freshness ?? 1));
      return `
        <button class="desk-tile focus-tile" style="opacity:${alpha}" data-focus-id="${item.id}">
          <span class="lens-chip">${escapeHtml(item.lens)} · ${item.estMinutes}m</span>
          <p class="tile-title">${escapeHtml(item.title)}</p>
          <p class="tile-breadcrumb">${item.breadcrumb ? `"${escapeHtml(item.breadcrumb)}"` : ""}</p>
        </button>
      `;
    });

    const preview = snap.vaultItems.slice(0, 3);
    const totalInVault = snap.vaultItems.length + snap.untriagedCount;
    const previewHtml = preview.length
      ? preview.map((i) => `<div class="vault-preview-item">○ ${escapeHtml(i.title)}</div>`).join("")
      : `<div class="vault-preview-item">○ Quiet vault</div>`;

    const vaultSlot = `
      <button class="desk-tile vault-tile" data-action="open-vault">
        <div class="vault-preview-list">${previewHtml}</div>
        <div class="vault-tile-footer">${totalInVault > 0 ? `+${totalInVault} in vault` : "Open vault"}</div>
      </button>
    `;

    container.innerHTML = `
      <div class="desk-container">
        <div class="desk-grid">
          ${slots.join("")}
          ${vaultSlot}
        </div>
      </div>
    `;

    container.querySelectorAll("[data-focus-id]").forEach((btn) => {
      btn.addEventListener("click", () => enterFocus(Number(btn.dataset.focusId)));
    });
    container.querySelectorAll('[data-action="open-vault"]').forEach((btn) => {
      btn.addEventListener("click", () => {
        currentScreen = "vault";
        render();
      });
    });
    container.querySelectorAll('[data-action="add-item"]').forEach((btn) => {
      btn.addEventListener("click", () => openAddItemDialog());
    });
  }

  function renderTimeline(container, snap) {
    const blocksHtml = snap.timeline.length
      ? snap.timeline.map((b) => renderTimelineCardHtml(b)).join("")
      : `<p class="dialog-subtitle">No anchors or fluid blocks scheduled yet.</p>`;

    container.innerHTML = `
      <div class="screen-scroll">
        <div class="screen-header-row">
          <span class="mode-subtitle">${escapeHtml(snap.dayMode.label)} · ${escapeHtml(snap.energy.label)} Energy</span>
          <button class="btn btn-text" id="open-briefing-btn">Adjust Mode</button>
        </div>
        ${blocksHtml}
      </div>
    `;

    container.querySelector("#open-briefing-btn")?.addEventListener("click", openBriefingDialog);
    bindTimelineActions(container);
  }

  function renderTimelineCardHtml(b) {
    const cls =
      b.kind === "HARD_ANCHOR"
        ? "timeline-anchor"
        : b.kind === "FLUID_ACCEPTED"
        ? "timeline-accepted"
        : "timeline-draft";
    const tag =
      b.kind === "HARD_ANCHOR" ? "ANCHOR" : b.kind === "FLUID_ACCEPTED" ? "ACCEPTED" : "PROPOSED";
    const actions =
      b.kind === "FLUID_DRAFT"
        ? `
          <div class="timeline-actions">
            <button class="icon-btn" data-accept-block="${b.blockId}" aria-label="Accept">✓</button>
            <button class="icon-btn" data-veto-block="${b.blockId}" aria-label="Veto">✕</button>
          </div>
        `
        : "";
    return `
      <div class="timeline-card ${cls}">
        <div>
          <div class="timeline-meta">${escapeHtml(b.start)}–${escapeHtml(b.end)} · ${tag}</div>
          <div class="timeline-title">${escapeHtml(b.title)}</div>
        </div>
        ${actions}
      </div>
    `;
  }

  function bindTimelineActions(root) {
    root.querySelectorAll("[data-accept-block]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const id = Number(btn.dataset.acceptBlock);
        const block = activeData().blocks.find((b) => b.id === id);
        if (block) {
          block.state = "ACCEPTED";
          saveStore();
          showToast("Block accepted");
          render();
          if (!document.getElementById("dialog-backdrop").classList.contains("hidden")) {
            openBriefingDialog();
          }
        }
      });
    });
    root.querySelectorAll("[data-veto-block]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const id = Number(btn.dataset.vetoBlock);
        const block = activeData().blocks.find((b) => b.id === id);
        if (block) {
          block.state = "VETOED";
          saveStore();
          showToast("Block vetoed");
          render();
          if (!document.getElementById("dialog-backdrop").classList.contains("hidden")) {
            openBriefingDialog();
          }
        }
      });
    });
  }

  function renderVault(container, snap) {
    const filtered = vaultSearch.trim()
      ? snap.vaultItems.filter((i) => i.title.toLowerCase().includes(vaultSearch.trim().toLowerCase()))
      : snap.vaultItems;

    const decisionBtn =
      snap.pendingDecisions.length > 0
        ? `<button class="btn btn-primary" id="open-decisions-btn">Review ${snap.pendingDecisions.length} Clustered Captures</button>`
        : "";

    const rowsHtml = filtered
      .map(
        (i) => `
        <div class="vault-row" data-focus-id="${i.id}" style="opacity:${Math.max(0.45, Math.min(0.92, i.freshness ?? 0.8))}">
          <div class="vault-row-meta">${escapeHtml(i.lens)} · ${i.estMinutes}m</div>
          <div class="vault-row-title">${escapeHtml(i.title)}</div>
          ${i.waitingOn ? `<div class="vault-row-cue">Waiting on: ${escapeHtml(i.waitingOn)}</div>` : ""}
        </div>
      `
      )
      .join("");

    container.innerHTML = `
      <div class="screen-scroll">
        <input class="input" id="vault-search-input" type="search" placeholder="Search vault..." value="${escapeHtml(vaultSearch)}" />
        <div class="screen-header-row">
          <span class="dialog-subtitle">${snap.untriagedCount} raw captures · ${snap.vaultItems.length} parked / waiting</span>
          <button class="btn btn-outline" id="vault-add-item-btn">+ Item</button>
        </div>
        ${decisionBtn}
        ${rowsHtml || `<p class="dialog-subtitle">No matching items in vault.</p>`}
      </div>
    `;

    const searchEl = container.querySelector("#vault-search-input");
    searchEl.addEventListener("input", (e) => {
      vaultSearch = e.target.value;
      render();
      const restored = document.getElementById("vault-search-input");
      if (restored) {
        restored.focus();
        restored.setSelectionRange(restored.value.length, restored.value.length);
      }
    });
    container.querySelector("#vault-add-item-btn")?.addEventListener("click", openAddItemDialog);
    container.querySelector("#open-decisions-btn")?.addEventListener("click", openDecisionDialog);
    container.querySelectorAll("[data-focus-id]").forEach((row) => {
      row.addEventListener("click", () => enterFocus(Number(row.dataset.focusId)));
    });
  }

  function enterFocus(itemId) {
    focusedItemId = itemId;
    focusSeconds = 0;
    clearInterval(focusTimerHandle);
    focusTimerHandle = setInterval(() => {
      focusSeconds += 1;
      const timerEl = document.getElementById("focus-timer");
      if (timerEl) timerEl.textContent = formatMMSS(focusSeconds);
    }, 1000);
    renderFocusOverlay();
  }

  function leaveFocus() {
    focusedItemId = null;
    clearInterval(focusTimerHandle);
    renderFocusOverlay();
  }

  function formatMMSS(secs) {
    const m = String(Math.floor(secs / 60)).padStart(2, "0");
    const s = String(secs % 60).padStart(2, "0");
    return `${m}:${s}`;
  }

  function renderFocusOverlay() {
    const overlay = document.getElementById("focus-overlay");
    if (focusedItemId == null) {
      overlay.classList.add("hidden");
      overlay.innerHTML = "";
      return;
    }
    const item = activeData().items.find((i) => i.id === focusedItemId);
    if (!item) {
      leaveFocus();
      return;
    }

    overlay.classList.remove("hidden");
    overlay.innerHTML = `
      <div class="focus-inner">
        <div class="focus-top">
          <span class="focus-lens">${escapeHtml(item.lens)} FOCUS</span>
          <span class="focus-timer" id="focus-timer">${formatMMSS(focusSeconds)}</span>
        </div>

        <div class="focus-body">
          <h2>${escapeHtml(item.title)}</h2>
          ${item.workspaceRef ? `<p class="focus-cue">Workspace: ${escapeHtml(item.workspaceRef)}</p>` : ""}
          ${item.waitingOn ? `<p class="focus-cue">Waiting on: ${escapeHtml(item.waitingOn)}</p>` : ""}
          ${item.riskiestBet ? `<p class="focus-cue">Riskiest bet: ${escapeHtml(item.riskiestBet)}</p>` : ""}
          ${item.breadcrumb ? `<p class="focus-last-breadcrumb">Last breadcrumb: "${escapeHtml(item.breadcrumb)}"</p>` : ""}
        </div>

        <div class="focus-controls">
          <button class="btn btn-outline" id="focus-stray-btn">Capture stray thought</button>
          <div class="btn-row">
            <button class="btn btn-outline" id="focus-pause-btn">Pause</button>
            <button class="btn btn-primary" id="focus-done-btn">Done</button>
          </div>
        </div>
      </div>
    `;

    overlay.querySelector("#focus-stray-btn").addEventListener("click", openStrayCaptureDialog);
    overlay.querySelector("#focus-pause-btn").addEventListener("click", () => openBreadcrumbDialog(item, false));
    overlay.querySelector("#focus-done-btn").addEventListener("click", () => openBreadcrumbDialog(item, true));
  }

  function openMenuSheet() {
    const snap = getSnapshot();
    const backdrop = document.getElementById("menu-backdrop");
    const sheet = document.getElementById("menu-sheet");

    const navChips = [
      { id: "desk", label: "Desk" },
      { id: "timeline", label: "Timeline" },
      { id: "vault", label: "Vault" },
    ]
      .map(
        (s) =>
          `<button class="chip ${currentScreen === s.id ? "selected" : ""}" style="flex:1" data-nav="${s.id}">${s.label}</button>`
      )
      .join("");

    const profileChips = [
      { id: "work", label: "Work" },
      { id: "home", label: "Home" },
    ]
      .map(
        (p) =>
          `<button class="chip ${store.profile === p.id ? "selected" : ""}" data-profile="${p.id}">${p.label}</button>`
      )
      .join("");

    const themeChips = [
      { id: "light", label: "Light" },
      { id: "dark", label: "Dark" },
      { id: "system", label: "System" },
    ]
      .map(
        (t) =>
          `<button class="chip ${store.theme === t.id ? "selected" : ""}" data-theme="${t.id}">${t.label}</button>`
      )
      .join("");

    const decideBtn =
      snap.pendingDecisions.length > 0
        ? `<button class="btn btn-primary" id="menu-decide-btn">Decide (${snap.pendingDecisions.length})</button>`
        : `<button class="btn btn-outline" id="menu-reset-btn">Reset Demo</button>`;

    sheet.innerHTML = `
      <div class="sheet-handle"></div>
      <div class="chip-row">${navChips}</div>
      <form id="menu-capture-form" class="btn-row">
        <input class="input" id="menu-capture-input" type="text" placeholder="Quick capture to vault..." autocomplete="off" />
        <button class="btn btn-primary" type="submit" style="flex:0 0 auto">Save</button>
      </form>
      <div class="divider"></div>
      <div class="btn-row">
        <button class="btn btn-outline" id="menu-briefing-btn">Morning Briefing</button>
        ${decideBtn}
      </div>
      <div class="menu-row">
        <span class="menu-label">Vault Profile</span>
        <div class="chip-row">${profileChips}</div>
      </div>
      <div class="menu-row">
        <span class="menu-label">Theme</span>
        <div class="chip-row">${themeChips}</div>
      </div>
    `;

    backdrop.classList.remove("hidden");

    sheet.querySelectorAll("[data-nav]").forEach((btn) => {
      btn.addEventListener("click", () => {
        currentScreen = btn.dataset.nav;
        closeMenuSheet();
        render();
      });
    });

    sheet.querySelector("#menu-capture-form").addEventListener("submit", (e) => {
      e.preventDefault();
      const val = sheet.querySelector("#menu-capture-input").value.trim();
      if (!val) return;
      captureRaw(val);
      closeMenuSheet();
    });

    sheet.querySelector("#menu-briefing-btn").addEventListener("click", () => {
      closeMenuSheet();
      openBriefingDialog();
    });

    sheet.querySelector("#menu-decide-btn")?.addEventListener("click", () => {
      closeMenuSheet();
      openDecisionDialog();
    });

    sheet.querySelector("#menu-reset-btn")?.addEventListener("click", () => {
      store.profiles[store.profile] = createSampleProfile(store.profile);
      saveStore();
      closeMenuSheet();
      showToast("Sample day restored");
      render();
    });

    sheet.querySelectorAll("[data-profile]").forEach((btn) => {
      btn.addEventListener("click", () => {
        store.profile = btn.dataset.profile;
        saveStore();
        closeMenuSheet();
        render();
      });
    });

    sheet.querySelectorAll("[data-theme]").forEach((btn) => {
      btn.addEventListener("click", () => {
        store.theme = btn.dataset.theme;
        saveStore();
        applyTheme();
        openMenuSheet();
      });
    });
  }

  function closeMenuSheet() {
    document.getElementById("menu-backdrop").classList.add("hidden");
  }

  function captureRaw(text) {
    const data = activeData();
    data.rawDumps.unshift({
      id: data.nextId++,
      content: text,
      state: "UNTRIAGED",
      createdAt: new Date().toISOString(),
    });
    saveStore();
    showToast("Saved to vault");
    render();
  }

  function openDialog(html) {
    const backdrop = document.getElementById("dialog-backdrop");
    const card = document.getElementById("dialog-card");
    card.innerHTML = html;
    backdrop.classList.remove("hidden");
    return card;
  }

  function closeDialog() {
    document.getElementById("dialog-backdrop").classList.add("hidden");
  }

  function openBreadcrumbDialog(item, markDone) {
    const card = openDialog(`
      <h3 class="dialog-title">Single-Sentence Breadcrumb</h3>
      <p class="dialog-subtitle">Where is your head at right now? (1 sentence for future you)</p>
      <input class="input" id="breadcrumb-input" type="text" placeholder="Stopped at..." />
      <div class="dialog-actions">
        <button class="btn btn-text" id="bc-stay">Stay</button>
        <button class="btn btn-primary" id="bc-save">${markDone ? "Save & Finish" : "Save Breadcrumb"}</button>
      </div>
    `);
    const input = card.querySelector("#breadcrumb-input");
    input.focus();
    card.querySelector("#bc-stay").addEventListener("click", closeDialog);
    card.querySelector("#bc-save").addEventListener("click", () => {
      const sentence = input.value.trim();
      if (sentence) item.breadcrumb = sentence;
      item.freshness = 1.0;
      if (markDone) item.status = "DONE";
      saveStore();
      closeDialog();
      leaveFocus();
      showToast(markDone ? "Completed & saved breadcrumb" : "Breadcrumb saved");
      render();
    });
  }

  function openStrayCaptureDialog() {
    const card = openDialog(`
      <h3 class="dialog-title">Quick Capture</h3>
      <p class="dialog-subtitle">Unload a stray thought without losing focus.</p>
      <input class="input" id="stray-input" type="text" placeholder="No folders or tags needed..." />
      <div class="dialog-actions">
        <button class="btn btn-text" id="stray-cancel">Cancel</button>
        <button class="btn btn-primary" id="stray-save">Save to Vault</button>
      </div>
    `);
    const input = card.querySelector("#stray-input");
    input.focus();
    card.querySelector("#stray-cancel").addEventListener("click", closeDialog);
    card.querySelector("#stray-save").addEventListener("click", () => {
      const val = input.value.trim();
      if (val) captureRaw(val);
      closeDialog();
    });
  }

  function openBriefingDialog() {
    const snap = getSnapshot();
    const modeChips = DAY_MODES.map(
      (m) => `<button class="chip ${snap.dayMode.id === m.id ? "selected" : ""}" data-mode="${m.id}">${m.label}</button>`
    ).join("");
    const energyChips = ENERGIES.map(
      (e) => `<button class="chip ${snap.energy.id === e.id ? "selected" : ""}" data-energy="${e.id}">${e.label}</button>`
    ).join("");
    const blocksHtml = snap.timeline.slice(0, 3).map(renderTimelineCardHtml).join("");

    const card = openDialog(`
      <h3 class="dialog-title">30-Second Morning Briefing</h3>
      <div class="menu-label">Day Mode</div>
      <div class="chip-row">${modeChips}</div>
      <div class="menu-label">Mental Energy</div>
      <div class="chip-row">${energyChips}</div>
      <div class="menu-label">Proposed Blocks (Accept / Veto)</div>
      <div style="display:flex;flex-direction:column;gap:8px">${blocksHtml || `<p class="dialog-subtitle">No blocks proposed.</p>`}</div>
      <div class="dialog-actions">
        <button class="btn btn-text" id="brief-later">Later</button>
        <button class="btn btn-primary" id="brief-start">Start Day</button>
      </div>
    `);

    card.querySelectorAll("[data-mode]").forEach((btn) => {
      btn.addEventListener("click", () => {
        activeData().dayMode = btn.dataset.mode;
        saveStore();
        render();
        openBriefingDialog();
      });
    });
    card.querySelectorAll("[data-energy]").forEach((btn) => {
      btn.addEventListener("click", () => {
        activeData().energy = btn.dataset.energy;
        saveStore();
        render();
        openBriefingDialog();
      });
    });
    bindTimelineActions(card);
    card.querySelector("#brief-later").addEventListener("click", closeDialog);
    card.querySelector("#brief-start").addEventListener("click", () => {
      activeData().briefingCompleted = true;
      saveStore();
      closeDialog();
      showToast("Day started");
      render();
    });
  }

  function openDecisionDialog() {
    const snap = getSnapshot();
    const top = snap.pendingDecisions[0];
    if (!top) {
      closeDialog();
      return;
    }
    const card = openDialog(`
      <h3 class="dialog-title">Decision Needed (${snap.pendingDecisions.length})</h3>
      <p style="margin:0;font-size:0.96rem;font-weight:500">${escapeHtml(top.content)}</p>
      <div class="btn-row">
        <button class="btn btn-primary" id="dec-active">Make Active</button>
        <button class="btn btn-outline" id="dec-fyi">Keep as FYI</button>
      </div>
      <div class="dialog-actions">
        <button class="btn btn-text" id="dec-close">Close</button>
      </div>
    `);

    card.querySelector("#dec-active").addEventListener("click", () => {
      const data = activeData();
      top.state = "ACTION";
      data.items.push({
        id: data.nextId++,
        title: top.content,
        bucket: store.profile === "work" ? "WORK" : "FAMILY",
        lens: "MAKER",
        energyReq: "STEADY",
        importance: 2,
        estMinutes: 45,
        status: "ACTIVE",
        freshness: 1.0,
      });
      saveStore();
      showToast("Promoted to active item");
      render();
      openDecisionDialog();
    });

    card.querySelector("#dec-fyi").addEventListener("click", () => {
      top.state = "FYI";
      saveStore();
      showToast("Filed as FYI");
      render();
      openDecisionDialog();
    });

    card.querySelector("#dec-close").addEventListener("click", closeDialog);
  }

  function openAddItemDialog() {
    let lens = "MAKER";
    const card = openDialog(`
      <h3 class="dialog-title">New Vault Item</h3>
      <input class="input" id="new-item-title" type="text" placeholder="Title" />
      <div class="chip-row" id="new-item-lens">
        <button class="chip selected" data-lens="MAKER">MAKER</button>
        <button class="chip" data-lens="MANAGER">MANAGER</button>
        <button class="chip" data-lens="BET">BET</button>
      </div>
      <input class="input" id="new-item-cue" type="text" placeholder="Workspace / repo (optional)" />
      <div class="dialog-actions">
        <button class="btn btn-text" id="add-cancel">Cancel</button>
        <button class="btn btn-primary" id="add-confirm">Add</button>
      </div>
    `);

    const titleEl = card.querySelector("#new-item-title");
    const cueEl = card.querySelector("#new-item-cue");
    titleEl.focus();

    card.querySelectorAll("[data-lens]").forEach((btn) => {
      btn.addEventListener("click", () => {
        lens = btn.dataset.lens;
        card.querySelectorAll("[data-lens]").forEach((b) => b.classList.toggle("selected", b === btn));
        cueEl.placeholder =
          lens === "MAKER"
            ? "Workspace / repo (optional)"
            : lens === "MANAGER"
            ? "Waiting on (optional)"
            : "1-line riskiest bet (optional)";
      });
    });

    card.querySelector("#add-cancel").addEventListener("click", closeDialog);
    card.querySelector("#add-confirm").addEventListener("click", () => {
      const title = titleEl.value.trim();
      if (!title) return;
      const cue = cueEl.value.trim();
      const data = activeData();
      data.items.push({
        id: data.nextId++,
        title,
        bucket: store.profile === "work" ? "WORK" : "FAMILY",
        lens,
        energyReq: "STEADY",
        importance: 2,
        estMinutes: 45,
        status: "ACTIVE",
        workspaceRef: lens === "MAKER" && cue ? cue : undefined,
        waitingOn: lens === "MANAGER" && cue ? cue : undefined,
        riskiestBet: lens === "BET" && cue ? cue : undefined,
        freshness: 1.0,
      });
      saveStore();
      closeDialog();
      showToast("Added to vault");
      render();
    });
  }

  // Global bindings
  document.getElementById("menu-btn").addEventListener("click", openMenuSheet);
  document.getElementById("menu-backdrop").addEventListener("click", (e) => {
    if (e.target.id === "menu-backdrop") closeMenuSheet();
  });
  document.getElementById("dialog-backdrop").addEventListener("click", (e) => {
    if (e.target.id === "dialog-backdrop") closeDialog();
  });

  render();
})();

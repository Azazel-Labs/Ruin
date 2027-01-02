/* Pure catalog merge is also exercised by node --test. No network or dependencies. */
const COMPAT_LABELS = {
  subset: "Implemented subset", missing: "Missing", planned: "Planned",
  excluded: "Deliberately unsupported", difference: "Behavior differs",
  extension: "Ruin addition", reference: "Grammar reference"
};
/* Whether browsers ship it, from web-features' Baseline: in every major browser for 30 months (high), newly in
   every one (low), or not yet in all of them (limited). */
const SHIPS_LABELS = {high: "Widely available", low: "Newly available", limited: "Limited availability"};
const GAPS = ["missing", "planned", "excluded", "difference"];
/* The major browsers web-features tracks. "Most" is at least three of them: Chromium and one other engine. */
const BROWSERS = ["chrome", "edge", "firefox", "safari"];
const MOST = 3;
/* "Half" is at least two of them: in practice Chromium (Chrome and Edge), which alone is most of the browsers in use. */
const HALF = 2;
/* Vendor-prefixed spellings (-webkit-, -moz-, -ms-, ...): Ruin isn't any of those engines, and almost all of them
   have a standard spelling, so they're left out of coverage and the gap lists. The inventory still has them. */
const PREFIXED = /^[:@]*-[a-z]+-/;

function compatibilityRows(spec, data) {
  const props = new Map(spec.properties.map(p => [p.name, p]));
  const pseudos = new Set(spec.selectors.pseudo_classes);
  const groups = data.audit.groups;
  const shipping = new Map((data.baseline?.entries || []).map(e => [`${e.kind}|${e.name}|${e.context}`, e]));
  const ships = (kind, name, context = "") => shipping.get(`${kind}|${name}|${context}`);
  const rows = data.catalog.features.map(feature => {
    const row = { ...feature, status: "missing", note: "Not implemented.", accepted: "", evidence: "" };
    const rule = groups.find(g => g.kind === row.kind && g.names.includes(row.name) &&
      (!g.module || row.definitions.some(d => (d.href || "").includes(g.module))));
    if (row.kind === "property") {
      Object.assign(row, data.properties[row.name]);
      const prop = props.get(row.name);
      if (prop) {
        row.accepted = prop.status === "supported" ? prop.values : `Planned syntax (not accepted): ${prop.values}`;
        row.group = prop.group;
      }
      row.evidence = "crates/ruin-css/src/style/props/table.rs";
      if (data.audit.notes[row.name]) row.note += " " + data.audit.notes[row.name];
    } else if (row.kind === "selector" && pseudos.has(row.name)) {
      row.status = "subset";
      row.note = "Implemented for Ruin's element and host interaction model; see behavior differences.";
      row.evidence = "crates/ruin-css/src/style/selector.rs";
    } else if (row.kind === "grammar") {
      row.status = "reference";
      row.note = "Reference production, not a support claim. Read it with the accepted syntax of the property/function that uses it.";
    } else if (row.kind === "descriptor" && row.context === "@media") {
      // Webref lists media features as @media's descriptors: the audit rates them as media features.
      const feature = groups.find(g => g.kind === "media-feature" && g.names.includes(row.name));
      if (feature) Object.assign(row, {status: feature.status, note: feature.note, evidence: feature.evidence});
      else row.note = "Not a media feature Ruin recognizes; a query that uses it is reported and doesn't match.";
    } else if (row.kind === "descriptor") {
      row.note = `${row.context} descriptors are not implemented; property support does not imply descriptor support.`;
      row.evidence = "crates/ruin-css/src/style/sheet.rs";
    }
    if (rule) Object.assign(row, {status: rule.status, note: rule.note, evidence: rule.evidence});
    return row;
  });
  // Webref lists pseudo-selectors and symbolic combinators, but not all basic
  // selector spellings; include every simple selector from the implementation.
  for (const name of [...spec.selectors.simple, "descendant (space)", "selector list (,)"]) {
    rows.push({kind: "selector", name, status: "subset", accepted: name,
      note: name.startsWith("[")
        ? "All six value operators support ASCII-insensitive i and exact s flags. HTML default value casing is respected; SVG defaults stay sensitive. Namespace selector syntax is not implemented."
        : "Basic selector syntax; namespace selector syntax is not implemented.",
      evidence: "crates/ruin-css/src/style/selector.rs", definitions: []});
  }
  for (const group of groups.filter(g => g.kind === "unit")) for (const name of group.names) {
    rows.push({...group, name, definitions: [{href: "https://drafts.csswg.org/css-values-4/#units"}]});
  }
  // Explicitly sourced supplements cover extraction gaps in the pinned catalog.
  // Once an upstream definition exists, its row above owns the status and context.
  for (const group of groups.filter(g => g.definitions?.length)) for (const name of group.names) {
    if (!rows.some(r => r.kind === group.kind && r.name === name &&
      (!group.module || r.definitions.some(d => (d.href || "").includes(group.module))))) {
      rows.push({...group, name});
    }
  }
  // Nonstandard syntax is never quietly counted as standards support.
  for (const addition of data.audit.additions) {
    const prop = props.get(addition.name);
    rows.push({...addition, status: "extension", accepted: prop?.values || "",
      definitions: addition.proposal ? [{href: addition.proposal.href}] : []});
  }
  rows.push({kind: "property", name: "--* (custom properties)", status: "subset", accepted: spec.custom_properties,
    note: "Unregistered inherited token values; @property registration is missing.",
    evidence: "crates/ruin-css/src/style/sheet.rs", definitions: [{href: "https://drafts.csswg.org/css-variables-1/#defining-variables"}]});
  rows.push({kind: "syntax", name: "!important", status: "subset", note: "Per-longhand priority, including custom properties and reversed author/user/user-agent origins; overrides keyframes but not transitions. Invalid inside keyframes.",
    evidence: "crates/ruin-css/src/style/sheet.rs", definitions: []});
  rows.push({kind: "syntax", name: "inherit / initial / unset / revert", status: "subset",
    note: "CSS-wide keywords work on supported properties; revert rolls back the current origin, including author and user sheets.",
    evidence: "crates/ruin-css/src/style/cascade/rollback.rs", definitions: []});
  rows.push({kind: "syntax", name: "revert-layer", status: "subset", note: "Layer rollback on supported properties, including custom properties, shorthands, variables, inline importance and keyframes.",
    evidence: "crates/ruin-css/src/style/props/decl.rs", definitions: []});
  rows.push({kind: "syntax", name: "CSS escapes", status: "subset",
    note: "Simple/hex escapes in supported selectors, names, keywords, functions, units, strings and URLs. Unicode replacement and string continuations; source spans are preserved. This does not imply all CSS Syntax recovery rules are implemented.",
    evidence: "crates/ruin-css/src/style/token/escape.rs", definitions: [{href: "https://www.w3.org/TR/css-syntax-3/#escaping"}]});
  for (const row of rows) {
    row.baseline = ships(row.kind, row.name, row.context) ||
      (row.kind === "media-feature" ? ships("descriptor", row.name, "@media") : undefined);
    row.ships = row.baseline ? row.baseline.baseline || "limited" : "";
    row.browsers = row.baseline ? BROWSERS.filter(b => row.baseline.support[b]).length : 0;
    // Ruin's own prefix isn't another browser's.
    row.prefixed = row.status !== "extension" && PREFIXED.test(row.name);
  }
  return rows.sort((a,b) => a.name.localeCompare(b.name) || a.kind.localeCompare(b.kind));
}

/* Whether every major browser ships a row (Baseline), or at least most of them do, or at least half of them. */
const everywhere = row => ["high", "low"].includes(row.ships);
const most = row => everywhere(row) || row.browsers >= MOST;
const half = row => most(row) || row.browsers >= HALF;
const REACH = {everywhere, most, half};

/* What proposal for CSS an addition of Ruin's is based on or closest to, how far along it is, and how Ruin's differs. */
function proposalHtml({proposal}, link, esc) {
  if (proposal === undefined) return "";
  if (!proposal) return "<p>No proposal for CSS found that does this.</p>";
  return `<p><b>Closest proposal:</b> ${link(proposal.href, proposal.name)}. ${esc(proposal.stage)}</p><p>${esc(proposal.differs)}</p>`;
}

/* Which browsers don't ship a row, for one that most ship: "Safari", "Firefox and Safari". */
function lacking(row) {
  return browserNames(BROWSERS.filter(b => row.baseline && !row.baseline.support[b]));
}

/* Which browsers ship a row, for one that half of them ship: "Chrome and Edge". */
function shipping(row) {
  return browserNames(BROWSERS.filter(b => row.baseline && row.baseline.support[b]));
}

const browserNames = list => list.map(b => b[0].toUpperCase() + b.slice(1)).join(" and ");

function filterCompatibility(rows, {query = "", kind = "", status = "", ships = "", unprefixed = false} = {}) {
  const q = query.trim().toLowerCase();
  return rows.filter(row => (!kind || row.kind === kind) && (!status || row.status === status ||
    (status === "gaps" && GAPS.includes(row.status))) &&
    (!ships || row.ships === ships || (REACH[ships] && REACH[ships](row)) || (ships === "unknown" && !row.ships)) &&
    (!unprefixed || !row.prefixed) &&
    (!q || JSON.stringify(row).toLowerCase().includes(q)));
}

/* What browsers ship of a row: its Baseline, since when, and each browser's first version. */
function shipsText(row) {
  const b = row.baseline;
  if (!b) return "";
  const since = b.low ? ` since ${b.low.slice(0, 4)}` : "";
  const versions = Object.entries(b.support).map(([k, v]) => `${k[0].toUpperCase()}${k.slice(1)} ${v || "—"}`).join(" · ");
  const label = row.ships !== "limited" ? `In every browser${since}` :
    row.browsers ? `In ${row.browsers} of ${BROWSERS.length} browsers` : "In no major browser yet";
  return {label, versions};
}

/* Coverage by specification module, for the bars: a row's module is its first definition's spec, without its
   level (css-flexbox-2 is Flexbox). Grammar references and Ruin's own additions aren't counted. */
const COVERAGE = [
  ["supported", "Supported", "var(--pass)", ["supported", "subset"]],
  ["differs", "Supported, behaves differently", "var(--near)", ["difference"]],
  ["planned", "Planned", "var(--cyan)", ["planned"]],
  ["excluded", "Deliberately unsupported", "var(--crash)", ["excluded"]],
  ["missing", "Missing", "var(--fail)", ["missing"]],
];

function moduleOf(row) {
  const href = (row.definitions || []).map(d => d.href || "").find(Boolean) || "";
  const spec = href.split("/")[3] || "";
  return spec.replace(/-\d+$/, "") || "other";
}

function moduleName(module) {
  const names = {svgwg: "SVG", css2: "CSS 2", "fill-stroke": "Fill and stroke", "mathml-core": "MathML", mediaqueries: "Media queries", "css-ui": "UI", specs: "Other"};
  if (names[module]) return names[module];
  const words = module.replace(/^css-/, "").replace(/-/g, " ");
  return words[0].toUpperCase() + words.slice(1);
}

/* Each module's counts of rows of `kind` by coverage, most rows first. `ships` keeps only what every major browser
   ships ("everywhere", the default), what most do ("most") or what at least half do ("half"); "" counts everything. Vendor-prefixed spellings are
   never counted. Returns the modules and the total. */
function moduleCoverage(rows, {kind = "property", ships = "everywhere"} = {}) {
  const counted = rows.filter(r => r.kind === kind && COVERAGE.some(c => c[3].includes(r.status)) && !r.prefixed &&
    (!ships || REACH[ships](r)));
  const tally = list => {
    const t = {n: list.length};
    for (const [key, , , statuses] of COVERAGE) t[key] = list.filter(r => statuses.includes(r.status)).length;
    return t;
  };
  const modules = new Map();
  for (const row of counted) {
    const m = moduleOf(row);
    if (!modules.has(m)) modules.set(m, []);
    modules.get(m).push(row);
  }
  return {
    total: tally(counted),
    modules: [...modules].map(([module, list]) => ({module, name: moduleName(module), ...tally(list)}))
      .sort((a, b) => b.n - a.n || a.name.localeCompare(b.name)),
  };
}

function coverageBar(t, cls = "") {
  const share = t.n ? Math.round(100 * (t.supported + t.differs) / t.n) : 0;
  return `<div class="bar ${cls}" role="img" aria-label="${share}% supported">` +
    COVERAGE.map(([key, label, color]) => t[key] ? `<i title="${t[key]} ${label.toLowerCase()}" ` +
      `style="width:${100 * t[key] / t.n}%;background:${color}"></i>` : "").join("") + "</div>";
}

function renderCoverage(rows, filterTo) {
  const draw = () => {
    const kind = $("cov-kind").value, ships = $("cov-ships").value;
    const {total, modules} = moduleCoverage(rows, {kind, ships});
    const reach = {everywhere: " that every major browser ships", most: " that most major browsers ship",
      half: " that at least half the major browsers ship"}[ships] || "";
    const share = t => t.n ? Math.round(100 * (t.supported + t.differs) / t.n) : 0;
    $("cov-pct").textContent = `${share(total)}%`;
    $("cov-summary").textContent = `${total.supported + total.differs} of ${total.n} ` +
      `${kind === "property" ? "properties" : kind + "s"}${reach} are supported`;
    $("cov-bar").innerHTML = coverageBar(total, "tall");
    $("cov-modules").innerHTML = `<tr><th>Module</th><th class="r">Of</th><th style="width:45%">Coverage</th><th class="r">Supported</th></tr>` +
      modules.map(m => `<tr class="click" data-m="${esc(m.module)}" tabindex="0"><td><b>${esc(m.name)}</b></td>` +
        `<td class="r muted">${m.n}</td><td>${coverageBar(m)}</td><td class="r">${share(m)}%</td></tr>`).join("");
    for (const tr of $("cov-modules").querySelectorAll("tr.click")) {
      const go = () => filterTo(tr.dataset.m, kind, ships);
      tr.addEventListener("click", go);
      tr.addEventListener("keydown", e => { if (e.key === "Enter") go(); });
    }
  };
  $("cov-legend").innerHTML = COVERAGE.map(([, label, color]) => `<span style="--c:${color}">${esc(label)}</span>`).join("");
  for (const id of ["cov-kind", "cov-ships"]) $(id).addEventListener("input", draw);
  draw();
}

function renderCompatibility(spec, data) {
  const rows = compatibilityRows(spec, data);
  const source = path => `https://github.com/azazel-labs/Ruin/blob/main/${path}`;
  const link = (href, label) => /^https:\/\//.test(href || "") ? `<a href="${esc(href)}">${esc(label)}</a>` : esc(label);
  const counts = Object.entries(COMPAT_LABELS).map(([key,label]) => `${rows.filter(r => r.status === key).length} ${label.toLowerCase()}`);
  const gaps = rows.filter(r => GAPS.includes(r.status) && !r.prefixed);
  $("compat-summary").textContent = `${rows.length.toLocaleString()} entries: ` + counts.join(" · ") +
    `. Of the gaps, ${gaps.filter(everywhere).length} ship in every major browser, ${gaps.filter(most).length} ` +
    `in most of them (${MOST} of ${BROWSERS.length}) and ${gaps.filter(half).length} in at least half (${HALF} of ` +
    `${BROWSERS.length}), not counting vendor-prefixed spellings.`;
  $("compat-source").innerHTML = `${link("https://github.com/w3c/webref", data.catalog.source)} ${esc(data.catalog.version)}: ` +
    `${data.catalog.upstreamCounts.properties} properties, ${data.catalog.upstreamCounts.selectors} selectors, ` +
    `${data.catalog.upstreamCounts.atrules} at-rules, ${data.catalog.upstreamCounts.functions} functions, ` +
    `${data.catalog.upstreamCounts.types} grammar definitions, plus every extracted descriptor. ` +
    `Pinned data includes published specifications, editor drafts and legacy aliases; inclusion is not a claim of standard maturity. ` +
    `CSS has modular levels, not a single exhaustive “CSS3” checklist. Each definition links to its specification. ` +
    `Browser availability is ${link("https://github.com/web-platform-dx/web-features", "web-features")} ${esc(data.baseline?.version || "")} Baseline. ` +
    `${link("https://github.com/azazel-labs/Ruin/blob/main/conform/compatibility/README.md", "Scope, updates and license")}.`;
  $("compat-status").insertAdjacentHTML("beforeend", Object.entries(COMPAT_LABELS).map(([value,label]) =>
    `<option value="${value}">${label}</option>`).join(""));
  $("compat-kind").insertAdjacentHTML("beforeend", [...new Set(rows.map(r => r.kind))].sort().map(k =>
    `<option value="${k}"${k === "property" ? " selected" : ""}>${k}</option>`).join(""));
  function draw() {
    const shown = filterCompatibility(rows, {query: $("compat-query").value, kind: $("compat-kind").value,
      status: $("compat-status").value, ships: $("compat-ships").value, unprefixed: $("compat-unprefixed").checked});
    $("compat-count").textContent = `${shown.length} of ${rows.length} entries shown. All matching entries are listed.`;
    $("compat-body").innerHTML = shown.length ? shown.map(row => {
      const definitions = row.definitions.map(d => `<div>${link(d.href, (d.href || "Specification").split("/")[3] || "Specification")}` +
        (d.for?.length ? ` · ${esc([].concat(d.for).join(", "))}` : "") +
        (d.syntax || d.value ? `<pre>${esc(d.syntax || d.value)}</pre>` : "") + "</div>").join("");
      return `<tr><td><code>${esc(row.name)}</code><div class="muted">${esc(row.kind)}${row.context ? " · " + esc(row.context) : ""}</div></td>` +
        `<td><span class="compat-badge ${row.status}">${COMPAT_LABELS[row.status]}</span>` +
        (row.baseline ? `<div class="compat-ships ${row.ships}" title="${esc(shipsText(row).versions)}">${esc(shipsText(row).label)}</div>` : "") +
        `</td><td>` +
        `<p>${esc(row.note || "")}</p>${row.accepted ? `<p class="compat-accepted"><b>${row.status === "planned" ? "Planned" : "Accepted"} syntax</b><br><code>${esc(row.accepted)}</code></p>` : ""}` +
        `${row.aliasOf ? `<p>Legacy alias of <code>${esc(row.aliasOf)}</code>; support is assessed separately.</p>` : ""}` +
        `<details><summary>Specification and implementation evidence</summary>${definitions || "No catalog definition for this spelling."}` +
        `${row.evidence ? `<p>${link(source(row.evidence), row.evidence)}</p>` : ""}` +
        `${row.baseline ? `<p>${link(`https://webstatus.dev/features/${row.baseline.feature}`, `${row.baseline.title}: ${SHIPS_LABELS[row.ships]}`)} · ${esc(shipsText(row).versions)}</p>` : ""}` +
        `<p class="muted">Inventory/audit status, not a feature-specific browser test result. Layout evidence is reported separately below.</p></details></td></tr>`;
    }).join("") : '<tr><td colspan="3" class="empty">No matching entries. Clear a filter to see more.</td></tr>';
  }
  for (const id of ["compat-query", "compat-kind", "compat-status", "compat-ships", "compat-unprefixed"]) $(id).addEventListener("input", draw);
  const show = (status, ships, unprefixed) => {
    $("compat-query").value = ""; $("compat-kind").value = ""; $("compat-status").value = status;
    $("compat-ships").value = ships; $("compat-unprefixed").checked = unprefixed; draw();
  };
  $("compat-reset").addEventListener("click", () => show("", "", false));
  $("compat-modern").addEventListener("click", () => show("gaps", "everywhere", true));
  $("compat-most").addEventListener("click", () => show("gaps", "most", true));
  $("compat-half").addEventListener("click", () => show("gaps", "half", true));
  for (const [id, entries] of [["compat-additions", data.audit.additions], ["compat-differences", data.audit.differences]]) {
    $(id).innerHTML = entries.map(entry => `<article class="panel"><h3>${esc(entry.name)}</h3><p>${esc(entry.note)}</p>` +
      proposalHtml(entry, link, esc) +
      `<p class="muted">${link(source(entry.evidence), "Implementation / documentation")}</p></article>`).join("");
  }
  draw();
  renderCoverage(rows, (module, kind, ships) => {
    $("compat-query").value = module; $("compat-kind").value = kind; $("compat-status").value = "";
    $("compat-ships").value = ships; $("compat-unprefixed").checked = true; draw();
    $("compat-count").scrollIntoView({block: "start"});
  });
}

if (typeof module !== "undefined") module.exports = {HALF, MOST, compatibilityRows, everywhere, filterCompatibility, half, lacking, moduleCoverage, moduleName, moduleOf, most, proposalHtml, renderCompatibility, shipping, shipsText};

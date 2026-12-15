/* Pure catalog merge is also exercised by node --test. No network or dependencies. */
const COMPAT_LABELS = {
  subset: "Implemented subset", missing: "Missing", planned: "Planned",
  excluded: "Deliberately unsupported", difference: "Behavior differs",
  extension: "Sprig addition", reference: "Grammar reference"
};
/* Whether browsers ship it, from web-features' Baseline: in every major browser for 30 months (high), newly in
   every one (low), or not yet in all of them (limited). */
const SHIPS_LABELS = {high: "Widely available", low: "Newly available", limited: "Limited availability"};
const GAPS = ["missing", "planned", "excluded", "difference"];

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
      row.evidence = "crates/sprig-style/src/props/table.rs";
      if (data.audit.notes[row.name]) row.note += " " + data.audit.notes[row.name];
    } else if (row.kind === "selector" && pseudos.has(row.name)) {
      row.status = "subset";
      row.note = "Implemented for Sprig's element and host interaction model; see behavior differences.";
      row.evidence = "crates/sprig-style/src/selector.rs";
    } else if (row.kind === "grammar") {
      row.status = "reference";
      row.note = "Reference production, not a support claim. Read it with the accepted syntax of the property/function that uses it.";
    } else if (row.kind === "descriptor" && row.context === "@media") {
      // Webref lists media features as @media's descriptors: the audit rates them as media features.
      const feature = groups.find(g => g.kind === "media-feature" && g.names.includes(row.name));
      if (feature) Object.assign(row, {status: feature.status, note: feature.note, evidence: feature.evidence});
      else row.note = "Not a media feature Sprig recognizes; a query that uses it is reported and doesn't match.";
    } else if (row.kind === "descriptor") {
      row.note = `${row.context} descriptors are not implemented; property support does not imply descriptor support.`;
      row.evidence = "crates/sprig-style/src/sheet.rs";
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
      evidence: "crates/sprig-style/src/selector.rs", definitions: []});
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
    rows.push({...addition, status: "extension", accepted: prop?.values || "", definitions: []});
  }
  rows.push({kind: "property", name: "--* (custom properties)", status: "subset", accepted: spec.custom_properties,
    note: "Unregistered inherited token values; @property registration is missing.",
    evidence: "crates/sprig-style/src/sheet.rs", definitions: [{href: "https://drafts.csswg.org/css-variables-1/#defining-variables"}]});
  rows.push({kind: "syntax", name: "!important", status: "subset", note: "Per-longhand priority, including custom properties and reversed author/user/user-agent origins; overrides keyframes but not transitions. Invalid inside keyframes.",
    evidence: "crates/sprig-style/src/sheet.rs", definitions: []});
  rows.push({kind: "syntax", name: "inherit / initial / unset / revert", status: "subset",
    note: "CSS-wide keywords work on supported properties; revert rolls back the current origin, including author and user sheets.",
    evidence: "crates/sprig-style/src/cascade/rollback.rs", definitions: []});
  rows.push({kind: "syntax", name: "revert-layer", status: "subset", note: "Layer rollback on supported properties, including custom properties, shorthands, variables, inline importance and keyframes.",
    evidence: "crates/sprig-style/src/props/decl.rs", definitions: []});
  rows.push({kind: "syntax", name: "CSS escapes", status: "subset",
    note: "Simple/hex escapes in supported selectors, names, keywords, functions, units, strings and URLs. Unicode replacement and string continuations; source spans are preserved. This does not imply all CSS Syntax recovery rules are implemented.",
    evidence: "crates/sprig-style/src/token/escape.rs", definitions: [{href: "https://www.w3.org/TR/css-syntax-3/#escaping"}]});
  for (const row of rows) {
    row.baseline = ships(row.kind, row.name, row.context) ||
      (row.kind === "media-feature" ? ships("descriptor", row.name, "@media") : undefined);
    row.ships = row.baseline ? row.baseline.baseline || "limited" : "";
  }
  return rows.sort((a,b) => a.name.localeCompare(b.name) || a.kind.localeCompare(b.kind));
}

function filterCompatibility(rows, {query = "", kind = "", status = "", ships = ""} = {}) {
  const q = query.trim().toLowerCase();
  return rows.filter(row => (!kind || row.kind === kind) && (!status || row.status === status ||
    (status === "gaps" && GAPS.includes(row.status))) &&
    (!ships || row.ships === ships || (ships === "everywhere" && ["high", "low"].includes(row.ships)) ||
      (ships === "unknown" && !row.ships)) &&
    (!q || JSON.stringify(row).toLowerCase().includes(q)));
}

/* What browsers ship of a row: its Baseline, since when, and each browser's first version. */
function shipsText(row) {
  const b = row.baseline;
  if (!b) return "";
  const since = b.low ? ` since ${b.low.slice(0, 4)}` : "";
  const versions = Object.entries(b.support).map(([k, v]) => `${k[0].toUpperCase()}${k.slice(1)} ${v || "—"}`).join(" · ");
  return {label: row.ships === "limited" ? "Not in every browser" : `In every browser${since}`, versions};
}

function renderCompatibility(spec, data) {
  const rows = compatibilityRows(spec, data);
  const source = path => `https://github.com/azazel-labs/Sprig/blob/main/${path}`;
  const link = (href, label) => /^https:\/\//.test(href || "") ? `<a href="${esc(href)}">${esc(label)}</a>` : esc(label);
  const counts = Object.entries(COMPAT_LABELS).map(([key,label]) => `${rows.filter(r => r.status === key).length} ${label.toLowerCase()}`);
  const modern = rows.filter(r => GAPS.includes(r.status) && ["high", "low"].includes(r.ships)).length;
  $("compat-summary").textContent = `${rows.length.toLocaleString()} entries: ` + counts.join(" · ") +
    `. ${modern} of the gaps ship in every major browser.`;
  $("compat-source").innerHTML = `${link("https://github.com/w3c/webref", data.catalog.source)} ${esc(data.catalog.version)}: ` +
    `${data.catalog.upstreamCounts.properties} properties, ${data.catalog.upstreamCounts.selectors} selectors, ` +
    `${data.catalog.upstreamCounts.atrules} at-rules, ${data.catalog.upstreamCounts.functions} functions, ` +
    `${data.catalog.upstreamCounts.types} grammar definitions, plus every extracted descriptor. ` +
    `Pinned data includes published specifications, editor drafts and legacy aliases; inclusion is not a claim of standard maturity. ` +
    `CSS has modular levels, not a single exhaustive “CSS3” checklist. Each definition links to its specification. ` +
    `Browser availability is ${link("https://github.com/web-platform-dx/web-features", "web-features")} ${esc(data.baseline?.version || "")} Baseline. ` +
    `${link("https://github.com/azazel-labs/Sprig/blob/main/conform/compatibility/README.md", "Scope, updates and license")}.`;
  $("compat-status").insertAdjacentHTML("beforeend", Object.entries(COMPAT_LABELS).map(([value,label]) =>
    `<option value="${value}">${label}</option>`).join(""));
  $("compat-kind").insertAdjacentHTML("beforeend", [...new Set(rows.map(r => r.kind))].sort().map(k =>
    `<option value="${k}"${k === "property" ? " selected" : ""}>${k}</option>`).join(""));
  function draw() {
    const shown = filterCompatibility(rows, {query: $("compat-query").value, kind: $("compat-kind").value,
      status: $("compat-status").value, ships: $("compat-ships").value});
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
  for (const id of ["compat-query", "compat-kind", "compat-status", "compat-ships"]) $(id).addEventListener("input", draw);
  $("compat-reset").addEventListener("click", () => {
    $("compat-query").value = ""; $("compat-kind").value = ""; $("compat-status").value = ""; $("compat-ships").value = ""; draw();
  });
  $("compat-modern").addEventListener("click", () => {
    $("compat-query").value = ""; $("compat-kind").value = ""; $("compat-status").value = "gaps"; $("compat-ships").value = "everywhere"; draw();
  });
  for (const [id, entries] of [["compat-additions", data.audit.additions], ["compat-differences", data.audit.differences]]) {
    $(id).innerHTML = entries.map(entry => `<article class="panel"><h3>${esc(entry.name)}</h3><p>${esc(entry.note)}</p>` +
      `<p class="muted">${link(source(entry.evidence), "Implementation / documentation")}</p></article>`).join("");
  }
  draw();
}

if (typeof module !== "undefined") module.exports = {compatibilityRows, filterCompatibility, renderCompatibility, shipsText};

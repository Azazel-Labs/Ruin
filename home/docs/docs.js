// The docs' Copy buttons, the search, and which part of a page is on screen. The pages read and link without any of it.
const { up, root } = document.currentScript.dataset;

// A section link follows the reader between matching pages. The generated links also work without JavaScript.
const versions = document.querySelector(".versions");
if (versions) {
  const section = () => {
    for (const link of versions.querySelectorAll("a[data-section]")) link.hash = location.hash;
  };
  section();
  addEventListener("hashchange", section);
  document.addEventListener("click", (event) => {
    if (!versions.contains(event.target) || event.target.closest("a")) versions.open = false;
  });
  versions.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      versions.open = false;
      versions.querySelector("summary").focus();
    }
  });
  versions.addEventListener("focusout", (event) => {
    if (event.relatedTarget && !versions.contains(event.relatedTarget)) versions.open = false;
  });
}

for (const block of document.querySelectorAll(".code")) {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = "Copy";
  button.onclick = async () => {
    let said = "Copied";
    try { await navigator.clipboard.writeText(block.querySelector("code").textContent); } catch { said = "Can't copy"; }
    button.textContent = said;
    setTimeout(() => (button.textContent = "Copy"), 1500);
  };
  block.append(button);
}

// The list at the side starts at this page's place in it.
const side = document.getElementById("side");
const place = side?.querySelector("[aria-current]");
function toPlace() {
  if (place) side.scrollTop += place.getBoundingClientRect().top - side.getBoundingClientRect().top - side.clientHeight / 3;
}
toPlace();
side?.addEventListener("toggle", (event) => event.newState === "open" && toPlace());

// What's on the page: the last heading that's gone past the top of the window is where someone is.
const contents = document.querySelector("aside nav");
if (contents) {
  const links = [...contents.querySelectorAll("a")];
  const heads = links.map((link) => document.getElementById(decodeURIComponent(link.hash.slice(1))));
  let here, waits;
  const look = () => {
    waits = false;
    let at = heads.findLastIndex((head) => head && head.getBoundingClientRect().top < 120);
    if (innerHeight + scrollY > document.documentElement.scrollHeight - 4) at = links.length - 1;
    if (links[at] === here) return;
    here?.classList.remove("here");
    here = links[at];
    here?.classList.add("here");
    // Not scrollIntoView, which would move the page too.
    if (here) contents.scrollTop = here.offsetTop - contents.clientHeight / 2;
  };
  addEventListener("scroll", () => waits || ((waits = true), requestAnimationFrame(look)), { passive: true });
  look();
}

// The search. Its index comes when it's first opened: for each page its folder, title and what it's a chapter of, and its
// sections as [id, title, text] (scripts/site_docs.py). Every word has to be in a section or the titles over it.
const dialog = document.createElement("dialog");
dialog.id = "search";
dialog.setAttribute("aria-label", "Search the docs");
dialog.innerHTML = `<input type="search" placeholder="Search the docs" aria-label="Search the docs" autocomplete="off" spellcheck="false" role="combobox"
  aria-expanded="true" aria-controls="found" enterkeyhint="go"><p role="status"></p><ul id="found" role="listbox" aria-label="Found"></ul>`;
document.body.append(dialog);
const [input, status, list] = dialog.children;
const stamp = new URL(document.currentScript.src).search;
let index, chosen;

async function open() {
  if (dialog.open) return;
  if (side?.matches(":popover-open")) side.hidePopover();
  dialog.showModal();
  input.select();
  find();
  if (index) return;
  try {
    const pages = await (await fetch(`${up}${root}/search.json${stamp}`)).json();
    index = pages.flatMap(([folder, title, over, sections]) => sections.map(([id, head, text]) => ({
      to: `${up}${folder}/${id && "#" + id}`, head: head || title, over: head ? (over ? `${over} / ${title}` : title) : over, text,
      heads: (head || title).toLowerCase(), overs: `${over} ${title}`.toLowerCase(), texts: text.toLowerCase(), page: !head,
    })));
  } catch {
    status.textContent = "The search didn't load. Try again in a while.";
    return;
  }
  find();
}

function score(section, words, whole) {
  let sum = 0;
  for (const word of words) {
    const at = section.heads.indexOf(word);
    if (at >= 0) sum += at === 0 || /\W/.test(section.heads[at - 1]) ? 60 : 30;
    else if (section.overs.includes(word)) sum += 12;
    else if (section.texts.includes(word)) sum += 5;
    else return 0;
  }
  if (section.heads === whole) sum += 100;
  else if (section.heads.startsWith(whole)) sum += 40;
  else if (/\s/.test(whole) && section.texts.includes(whole)) sum += 20;
  return sum + (section.page ? 15 : 0) - section.heads.length / 20;
}

// Some text with the words marked in it, as nodes, so that nothing in it is taken for HTML.
function marked(text, words) {
  const any = new RegExp(`(${words.map((word) => word.replace(/[^\w\s]/g, "\\$&")).join("|")})`, "gi");
  return text.split(any).map((part, i) => (i % 2 ? Object.assign(document.createElement("mark"), { textContent: part }) : part));
}

function find() {
  const whole = input.value.trim().toLowerCase();
  const all = whole.split(/\s+/).filter(Boolean);
  // Words that every section has say nothing about which one is meant, unless there are no others.
  const telling = all.filter((word) => !/^(an?|and|are|can|do|does|for|how|i|in|is|it|my|of|on|or|the|to|with)$/.test(word));
  const words = telling.length ? telling : all;
  list.replaceChildren();
  chosen = undefined;
  input.removeAttribute("aria-activedescendant");
  status.hidden = false;
  if (!index) return (status.textContent = "Loading…");
  if (!all.length) return (status.textContent = "A CSS property, a method, or what you want to do.");
  const found = index.map((section) => [score(section, words, whole), section]).filter(([sum]) => sum > 0).sort((a, b) => b[0] - a[0]).slice(0, 30);
  status.textContent = found.length ? "" : `Nothing has “${input.value.trim()}” in it.`;
  status.hidden = found.length > 0;
  list.append(...found.map(([, section], i) => {
    const item = document.createElement("li");
    const link = document.createElement("a");
    const first = Math.min(...words.map((word) => section.texts.indexOf(word)).map((at) => (at < 0 ? Infinity : at)));
    const from = first > 40 && first < Infinity ? section.text.lastIndexOf(" ", first - 30) + 1 : 0;
    const title = document.createElement("b");
    const line = document.createElement("span");
    title.append(...marked(section.head, words));
    line.append(from ? "… " : "", ...marked(section.text.slice(from, from + 160), words));
    item.role = "presentation";
    link.role = "option";
    link.id = `found-${i}`;
    link.href = section.to;
    link.append(title);
    if (section.over) link.append(Object.assign(document.createElement("small"), { textContent: section.over }));
    link.append(line);
    item.append(link);
    return item;
  }));
  list.scrollTop = 0;
  choose(0);
}

function choose(at) {
  const links = list.querySelectorAll("a");
  if (!links.length) return;
  links[chosen]?.setAttribute("aria-selected", "false");
  chosen = (at + links.length) % links.length;
  links[chosen].setAttribute("aria-selected", "true");
  links[chosen].scrollIntoView({ block: "nearest" });
  input.setAttribute("aria-activedescendant", links[chosen].id);
}

input.addEventListener("input", find);
input.addEventListener("keydown", (event) => {
  if (event.isComposing) return;
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    if (chosen !== undefined) choose(chosen + (event.key === "ArrowDown" ? 1 : -1));
  } else if (event.key === "Enter") {
    event.preventDefault();
    list.querySelectorAll("a")[chosen]?.click();
  }
});
dialog.addEventListener("click", (event) => {
  // The dialog itself is only hit outside of what's in it. A link to a heading here doesn't leave the page, so it closes too.
  if (event.target === dialog || event.target.closest("a")) dialog.close();
});
for (const button of document.querySelectorAll(".find")) button.onclick = open;
addEventListener("keydown", (event) => {
  const typing = event.target.closest?.("input, textarea, select, [contenteditable]");
  if ((event.key === "/" && !typing && !event.ctrlKey && !event.metaKey && !event.altKey) || (event.key.toLowerCase() === "k" && (event.ctrlKey || event.metaKey))) {
    event.preventDefault();
    open();
  }
});

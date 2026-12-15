// Gameplay on the page's own thread, as a game's would be: it keeps the score and the health and tells Sprig what
// changed with edits (each a small message), never touching the drawing, which Sprig makes in its own worker.
// `ui` sends the edits: setText, setClass, toggleClass, setStyle, insert (a promise of a handle for what it made)
// and remove, each for `#id` or a handle; every(ms, f) runs f while the sample's shown; onActivate(id, f) runs f
// when the element with that id is clicked.
const FOES = ["Ember imp", "Ash wraith", "Cinder hound", "Rift moth"];
let score = 0, health = 100, paused = false;
const log = [];

function showHealth() {
  ui.setStyle("#health-fill", "width", health + "%");
  ui.setClass("#health", "low", health < 30);
  ui.setText("#health-text", `${health} / 100`);
}

ui.every(700, async () => {
  if (paused) return;
  const foe = FOES[Math.floor(Math.random() * FOES.length)];
  const hit = 5 + Math.floor(Math.random() * 20);
  score += hit;
  health = Math.max(0, health - Math.floor(Math.random() * 9));
  ui.setText("#score", String(score));
  ui.toggleClass("#score", "flash");
  showHealth();
  // The same markup each time: Sprig parses it once and copies it after that. The handle names the copy.
  const entry = await ui.insert("#log", "<li>…</li>");
  ui.setText(entry, `${foe} takes ${hit}`);
  log.push(entry);
  if (log.length > 6) ui.remove(log.shift());
});

ui.onActivate("pause", () => {
  paused = !paused;
  ui.setText("#pause", paused ? "Resume" : "Pause");
  ui.setClass("#arena", "paused", paused);
});

ui.onActivate("heal", () => {
  health = 100;
  showHealth();
});

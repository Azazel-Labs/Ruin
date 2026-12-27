// Between the phone and the app: keys go to Ruin, and what Ruin changed on its page goes to this one.
import start, { Phone } from "./market_stall.js";

await start();
const phone = new Phone();
const player = new RuinPlayer(document);

const show = () => {
  const step = phone.step();
  if (step) player.play(JSON.parse(step));
  // Ruin moves the focus, and the browser's follows it, so that `:focus` is the same here.
  const focused = player.nodes.get(phone.focused());
  if (focused) focused.focus({ preventScroll: true });
  else document.activeElement?.blur();
};

const resize = () => {
  phone.resize(innerWidth, innerHeight);
  show();
};
addEventListener("resize", resize);

addEventListener("keydown", (event) => {
  if (!phone.key(event.key)) return;
  // The browser would click what has the focus, or scroll.
  event.preventDefault();
  show();
});

// Cloud Phone's right key under the screen. Not prevented, it leaves the app.
addEventListener("back", (event) => {
  if (!phone.back()) return;
  event.preventDefault();
  show();
});

player.onask = (ask) => {
  phone.ask(JSON.stringify(ask));
  show();
};

resize();

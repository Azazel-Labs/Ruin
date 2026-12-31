// Shows the guide on Meta Ray-Ban Display, whose apps are web pages. Swipes come as arrow keys and a pinch as Enter.
import init, { Guide } from "./stargazer.js";

const canvas = document.getElementById("screen");
const says = document.getElementById("says");
const context = canvas.getContext("2d");

await init();
const guide = new Guide();
let waiting = false;

function draw(now) {
  waiting = false;
  if (guide.frame(now)) {
    context.putImageData(new ImageData(new Uint8ClampedArray(guide.pixels()), canvas.width, canvas.height), 0, 0);
  }
  // Frames are asked for only while something moves.
  if (guide.moving()) wake();
}

function wake() {
  if (!waiting) requestAnimationFrame(draw);
  waiting = true;
}

function hand(does) {
  if (guide.hand(does)) {
    says.textContent = guide.says();
    wake();
  }
}

addEventListener("keydown", (e) => {
  const does = { ArrowRight: "next", ArrowDown: "next", ArrowLeft: "before", ArrowUp: "before", Enter: "look" }[e.key];
  if (!does || e.repeat) return;
  // Else the browser would look for something else to focus.
  e.preventDefault();
  // The glasses' Back goes back in the page's history, so looking at a star is a step in it.
  if (does === "look" && guide.looking()) history.back();
  else if (does === "look") {
    history.pushState("star", "");
    hand(does);
  } else if (guide.looking()) {
    // To the next one from a star: the step is taken back first.
    addEventListener("popstate", () => hand(does), { once: true });
    history.back();
  } else hand(does);
});
addEventListener("popstate", () => {
  if (history.state !== "star") hand("back");
});
// It was reloaded while looking at a star.
if (history.state === "star") hand("look");

canvas.focus();
says.textContent = guide.says();
wake();

// The next time, it opens with no network.
if ("serviceWorker" in navigator) navigator.serviceWorker.register("worker.js");

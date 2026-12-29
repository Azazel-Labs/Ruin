// Shows the guide on the Even Realities G2. This page runs on the phone, in Even's app, and the glasses show what it sends:
// here four pictures that fill the screen. A picture takes a while to go over Bluetooth, so only those that changed are
// sent, one at a time, and what's drawn next is how things are once it has arrived.
import { OsEventTypeList, waitForEvenAppBridge } from "@evenrealities/even_hub_sdk";
import init, { Guide } from "./stargazer.js";

const state = document.getElementById("state");
const [bridge] = await Promise.all([waitForEvenAppBridge(), init()]);
const guide = new Guide();

const [WIDTH, HEIGHT] = [288, 144];
const pictures = [0, 1, 2, 3].map((i) => ({
  containerID: i + 2,
  containerName: `picture-${i}`,
  xPosition: (i % 2) * WIDTH,
  yPosition: Math.floor(i / 2) * HEIGHT,
  width: WIDTH,
  height: HEIGHT,
  zOrderIndex: i + 2,
}));
// Pictures take no input. A text with nothing in it, behind them, does.
const touch = { containerID: 1, containerName: "touch", xPosition: 0, yPosition: 0, width: WIDTH * 2, height: HEIGHT * 2,
  content: " ", isEventCapture: 1, zOrderIndex: 1 };
const made = await bridge.createStartUpPageContainer({ containerTotalNum: 5, textObject: [touch], imageObject: pictures });
state.textContent = made === 0 || made === "success" ? "It's on your glasses." : `The glasses didn't take it: ${made}`;

let sending = false;

async function send() {
  if (sending) return;
  sending = true;
  for (let failed = 0; failed < 5; ) {
    guide.frame(performance.now());
    const picture = guide.picture();
    if (picture) {
      const { containerID, containerName } = pictures[picture[0]];
      const result = await bridge.updateImageRawData({ containerID, containerName, imageData: picture.subarray(1) });
      if (result === "success") failed = 0;
      else {
        guide.lost(picture[0]);
        failed++;
        await new Promise((r) => setTimeout(r, 200));
      }
    } else if (guide.moving()) await new Promise((r) => setTimeout(r, 30));
    else break;
  }
  sending = false;
}

bridge.onEvenHubEvent((event) => {
  const from = event.sysEvent ?? event.textEvent;
  if (!from) return;
  let does;
  switch (from.eventType ?? OsEventTypeList.CLICK_EVENT) {
    case OsEventTypeList.CLICK_EVENT:
      does = guide.looking() ? "back" : "look";
      break;
    case OsEventTypeList.SCROLL_BOTTOM_EVENT:
      does = "next";
      break;
    case OsEventTypeList.SCROLL_TOP_EVENT:
      does = "before";
      break;
    case OsEventTypeList.DOUBLE_CLICK_EVENT:
      // Asks whether to leave, as every app there does.
      bridge.shutDownPageContainer(1);
      return;
  }
  if (does && guide.hand(does)) send();
});

send();

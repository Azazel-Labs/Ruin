**Ruin draws on electronic paper.** `ruin::epaper` turns a page's picture into a panel's few inks (black and white, grays,
or with red and yellow, or Spectra 6's six), with text that stays sharp, and says how to refresh the panel: only the part
that changed, or all of it once its ghosts need clearing. The new sample `examples/epaper` is a home dashboard for a 7.5
inch panel on a battery-powered ESP32-C3. It has run in simulators, but not on a real panel yet. The guide's "Electronic
paper" says how.

`ruin render page.html --paper bw` shows a page as an e-paper panel would, and a page can style itself for one with
`@media (monochrome)`, which a program that draws Ruin itself sets with `MediaScreen`.

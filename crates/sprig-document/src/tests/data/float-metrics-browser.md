# Mixed line metrics beside floats

Captured using Chrome 158.0.8127.108 on Windows, 12 December 2026, device scale 1.
The capture embeds the checked-in Ahem font and waits for document.fonts.ready.
Each case has two stacked floats: an 80x20 box and a 180x60 box starting 20px down.
The first run has a 20px strut, so a later tall or raised run reaches a float that
the initial line does not intersect.

The TSV stores paragraph heights and non-space glyph baseline origins, relative
to each section. Per-character Range bounds give x; y is the bounds' top plus
0.8 times font size, the known Ahem ascent. Inline-object text is captured the
same way. Browser positions are not rounded or normalized to Sprig's output.

Cases cover left/right floats, a tall first run, a tall later run, raised text,
short line-height, top-aligned text and an inline-block. All captured glyph
origins and heights are asserted. The inline-block placeholder is mapped back
to its separate paragraph; no geometry is skipped.

Chrome retains narrower float exclusions when rebreaking pushes the tall run
to the next line. For example, the base case's first short line starts at x=180,
although its final 20px height ends at the lower float's top. Sprig now matches
that behavior with monotone candidate height refinement. Candidate and final
line extents share the same half-leading, baseline, strut and vertical-alignment
calculation. The final glyphs are shaped once after fitting the line.

Standards context: [CSS 2.1 inline formatting](https://www.w3.org/TR/CSS2/visuren.html#inline-formatting)
and [float interaction](https://www.w3.org/TR/CSS2/visuren.html#floats).
The browser capture resolves the line-construction detail not prescribed there.

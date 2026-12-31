`Document::render_svg` and `ruin render page.html -o page.svg` export a frame as scalable SVG. Text keeps
its shape without installed fonts, and bitmap images travel with the drawing. Unsupported drawing commands
report where export stopped.

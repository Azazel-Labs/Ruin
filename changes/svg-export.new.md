`Document::render_svg` and `ruin render page.html -o page.svg` export a frame as scalable SVG, and it looks
like what Ruin draws. Text keeps its shape without installed fonts. Gradients of every kind, color emoji, masks,
filters, and plain shapes and text in perspective are vectors. Bitmap images travel with the drawing, and so do
pictures of the few things SVG has no way to say: backdrop blurs, custom effects, and the gradients, images and
shadows of a box in perspective. `ruin::svg::render_with` asks for what each `<canvas>` shows. An image that is only on
the GPU can't be exported, and the error names it. A program that exports SVG is about 330 KB bigger for it, and one
that doesn't is no bigger. It adds no dependency.

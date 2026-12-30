A map or a drawing with many vector shapes no longer stutters as it starts to zoom: each shape is prepared once for the
zoom rather than up to four times in three frames, and on several threads. The world map sample's slowest frame takes
about a third as long, and opening a zone in it less than a third of the renderer's time.

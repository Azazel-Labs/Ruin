An SVG `clip-path` longer than 2048 pixels clips to its whole shape, and a very wide stroke on a long path is drawn to its
end. Both were cut off after 2048 pixels, as a clip still is with more than about 130 edges side by side.

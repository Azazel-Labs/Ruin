The overdraw heat map, in the inspector, `ruin render --overdraw` and `Overdraw::heat_map`, has the colors of metal getting
hotter: black, deep red, orange, yellow, then white where a pixel is shaded 32 times or more. Each doubling is evenly
brighter, so more always looks like more. The inspector's track of steps is colored by cost the same way, and both have a
scale with numbers.

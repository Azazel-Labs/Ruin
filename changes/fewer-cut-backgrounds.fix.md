A page whose background shows between many small panels takes fewer draw calls: the background is cut into pieces only
where each piece leaves out at least 4,096 pixels. The dashboard example takes 23 in place of 54, for 1% more pixels.

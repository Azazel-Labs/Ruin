A list inside another list no longer has empty space over and under it, as HTML says and browsers have it: `ul`, `ol`,
`menu` and `dl` have their margins of 1em only when they aren't in one of those. If a page counted on the space, give the
inner lists `margin-block: 1em`.

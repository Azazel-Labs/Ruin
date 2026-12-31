Filters, masks and blend modes on something far larger than the page, or a `drop-shadow()` a long way from its
element, take only the memory that what shows needs. A `filter` draws 16 drop shadows, and filters, masks and blend
modes go 32 deep in each other. Color filters with enormous amounts, such as `brightness(1e38) contrast(1e38)`, are
drawn on the CPU too.

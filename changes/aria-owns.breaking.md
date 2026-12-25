Breaking: `Live` gains `Off`, for `aria-live="off"` and timers in a live region, and `AccessNode` gains `atomic` and
`relevant`. A `match` on `Live` needs an arm for `Off`, which announces nothing, and code that makes an `AccessNode`
needs the two fields (`None`).

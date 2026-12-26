A keyframe that sets `scale` and leaves out `translate` no longer moves the element back to where it would be without
one: `translate`, `rotate`, `scale` and `transform` each go by the keyframes that set them, with their own easing. With
`animation-composition: add` or `accumulate`, each is added to the element's own value of that property alone.

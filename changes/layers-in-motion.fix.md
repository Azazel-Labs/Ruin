**The GPU draws what moves in a layer wherever it goes.** An element that an animation moves inside an isolated, faded
one was cut off where it was when the frame was built. And a blended element (`mix-blend-mode`) whose opacity animates
fades on the GPU as it does on the CPU: it kept the opacity it began with.

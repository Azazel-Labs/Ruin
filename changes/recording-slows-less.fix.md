Recording frames in the inspector no longer counts what each one's drawing cost as it happens, which could itself make a
page slow. A frame's costs are counted when you go to it. `FrameReport::of_capture` counts them from a capture in code.

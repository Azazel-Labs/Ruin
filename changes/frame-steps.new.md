`FrameCapture::steps` lists a captured frame in the order it paints, a step for each thing drawn, with its element, where it
draws and what it costs, and `FrameCapture::replay_step` draws the page as it stood after any of them. Captures saved
before have them too.

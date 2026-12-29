Any frame of a recording opens as a capture does: `FrameRecorder::capture` gives what it drew, step by step, and for which
elements, after the page has moved on. The recorder keeps the drawings in at most 32 MB (`FrameRecorder::set_drawing_limit`),
the slowest frames' longest, and `FrameRecorder::has_drawing` says which it has. A saved recording doesn't hold them yet.

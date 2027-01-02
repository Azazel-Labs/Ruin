A picture or Lottie file that a page names by a value, as in `<img src="{{item.icon}}">`, isn't reported missing before the
value is there. `run_game` reads it from disk once it is, and says when it can't. A picture missing from a component's
file is reported in that file.

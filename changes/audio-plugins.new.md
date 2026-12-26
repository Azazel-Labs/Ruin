**Ruin in audio plugins.** A page can be the window of a VST3 or CLAP plugin, inside the music app that opens it: knobs
tied to the plugin's parameters, which follow the song's automation, values you can type, and the keyboard left to the
music app. [The example](https://github.com/Azazel-Labs/Ruin/blob/main/examples/audio-plugin/README.md) is a synthesizer
that plays, with a scope and a meter, and an editor for nice-plug to take for a plugin of yours.

`ruin::surface`, with the feature `surface`, draws a page into a window something else made, from its
`raw-window-handle`: an audio plugin's, or one of SDL's, GLFW's or your own.

**A page on another device can be inspected from your computer.** With the feature `remote`, an app keeps a
`ruin::remote::Device` that answers over TCP or a link of its own, such as a serial port, and a `ruin::remote::Viewer` on
the computer hears what the app is, which pages it shows, and any page's next frame, captured. It's off by default, is
heard on the device alone unless you say otherwise, and then takes a code the device shows.

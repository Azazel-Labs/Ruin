**A page on another device can be inspected from your computer.** With the feature `remote`, `ruin view --remote` and an
app of your own (`window::Options::remote`, or a `ruin::remote::Device` beside pages you draw yourself) answer
`ruin inspect ADDRESS`, a window with the inspector in it: any frame captured, to point at and take apart; the elements
and what there is to say of the one picked, as they change, with styles and classes to try on it there;
what happens in the page; and what each frame took and cost, recorded as it runs.
`ruin capture --from ADDRESS` prints or saves one frame. It goes over TCP, or a link of your own such as a serial port.
It's off by default, is heard on the device alone unless you say otherwise, and then takes a code the device shows. A page compiled ahead for a small device has a
[module of its own](examples/small/README.md#looking-into-it).

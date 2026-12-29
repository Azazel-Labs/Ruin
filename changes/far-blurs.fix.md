Blurs draw in a fraction of the time on the CPU: empty pixels and those that don't show cost nothing, and one that reaches
far takes the same work however far. A small box with `filter: blur(200px)` took seconds, and a shadow blurred by a million
pixels could hang a program.

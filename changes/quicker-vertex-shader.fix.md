Ruin's vertex shader compiles in 30 to 50% less time with Windows' older Direct3D compiler (FXC), which Unity uses on
Direct3D 11: Unity's took 38 seconds rather than 54 in that compiler by itself, and 62 rather than 89 for a page in the
world. It works out transitions, animated corners and fades in one place rather than six.

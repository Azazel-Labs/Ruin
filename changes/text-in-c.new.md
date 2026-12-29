**The C API takes text one way: a `RuinStr`, a pointer and a length.** `RUIN_STR("health")` makes one of a literal
without measuring it, and `ruin_str(s)` one of any C string. C++ needs neither: a literal, a `std::string` or a
`std::string_view` goes in as it is. `examples/c/strings.c` and `examples/c/strings.cpp` show each.

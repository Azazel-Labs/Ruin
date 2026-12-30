/*
 * The check a program makes before it makes anything of Ruin's: that the library it was linked to is the one this kit
 * goes with. The build has compared the package's manifest already; this asks the library itself, which a manifest
 * copied beside another library can't fool.
 */
#ifndef RUIN_KIT_H
#define RUIN_KIT_H

#include "ruin.h"

/* FNV-1a. */
static inline uint64_t ruin_kit_hash(RuinStr text) {
    uint64_t h = 0xcbf29ce484222325u;
    for (size_t i = 0; i < text.len; i++) {
        h = (h ^ (unsigned char)text.ptr[i]) * 0x100000001b3u;
    }
    return h;
}

/* Null when the library is this kit's, or what's wrong with it. Make nothing of Ruin's then. */
static inline const char *ruin_kit_check(void) {
    if (ruin_abi_version() != RUIN_ABI_VERSION) {
        return "the library's C API isn't of this kit's ruin.h: their RUIN_ABI_VERSION differ";
    }
    /* the shaders */
    return NULL;
}

#endif

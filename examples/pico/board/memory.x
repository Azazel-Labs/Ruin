/* The Pico's memory, 264 KB, and the first 64 KB of its 2 MB of flash: the program is to fit chips that have no more, so
   linking one that's larger fails. Its first part is what starts the chip reading the rest. */
MEMORY {
    BOOT2 : ORIGIN = 0x10000000, LENGTH = 0x100
    FLASH : ORIGIN = 0x10000100, LENGTH = 64K - 0x100
    RAM   : ORIGIN = 0x20000000, LENGTH = 264K
}

/* The cartridge at 0x08000000, and the console's memory: 256 KB that's slow, and 32 KB that's quick. The names with two
   underscores are the ones agb's startup and memory use. */
ENTRY(__start)
MEMORY
{
  slow : ORIGIN = 0x02000000, LENGTH = 256K
  /* The console's own program keeps the last 256 bytes. */
  quick : ORIGIN = 0x03000000, LENGTH = 32K - 256
  cartridge (rx) : ORIGIN = 0x08000000, LENGTH = 32M
}
SECTIONS
{
  .start : { KEEP(*(.entrypoint.regular .entrypoint.common)) } > cartridge
  /* Drawing, floating point and copying, which run quicker from here. */
  .iwram :
  {
    *(.iwram .iwram.* .text_iwram .text_iwram.*)
    *(.text.*4menu5paint*)
    *(.text.*4menu5tiles*)
    *(.text.*11lantern_bay*)
    *(.text.*compiler_builtins*float*)
    . = ALIGN(4);
  } > quick AT > cartridge
  /* The stack is in the rest of it, and tests/play.c says how much it takes. */
  ASSERT(SIZEOF(.iwram) <= 18K, "there may be no room for the stack")
  __iwram_data_start = ADDR(.iwram);
  __iwram_rom_start = LOADADDR(.iwram);
  __iwram_rom_length_halfwords = (SIZEOF(.iwram) + 1) / 2;
  __iwram_end = ADDR(.iwram) + SIZEOF(.iwram);
  .text : { *(.text .text.*) *(.rodata .rodata.*) . = ALIGN(4); } > cartridge
  .ewram : { *(.ewram .ewram.* .data .data.*) . = ALIGN(4); } > slow AT > cartridge
  __ewram_data_start = ADDR(.ewram);
  __ewram_rom_start = LOADADDR(.ewram);
  __ewram_rom_length_halfwords = (SIZEOF(.ewram) + 1) / 2;
  .bss (NOLOAD) : { . = ALIGN(4); __bss_start = .; *(.bss .bss.* COMMON) . = ALIGN(4); __bss_end = .; __ewram_data_end = .; } > slow
  /DISCARD/ : { *(.ARM.exidx* .ARM.extab* .eh_frame*) }
}

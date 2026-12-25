/* The menu as the Playdate loads it: code, tables and data in one piece from 0, then what starts as zeros. */
ENTRY(eventHandler)
SECTIONS
{
  .text 0 : { KEEP(*(.text.eventHandler)) *(.text*) *(.rodata*) *(.data*) . = ALIGN(8); }
  .bss : { *(.bss*) *(COMMON) . = ALIGN(8); }
  /DISCARD/ : { *(.ARM.exidx*) *(.ARM.extab*) *(.eh_frame*) }
}

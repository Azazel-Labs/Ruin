/* The program in pieces of under 64 KB, as the calculator gives no more memory than that at once. `launch.s` puts each
   where there's room, and tells by these addresses which one another points into. */
ENTRY(start)
SECTIONS
{
  .one 0x100000 : { KEEP(*(.start)) *(.text.*flexbox* .text.*flow*) }
  .two 0x200000 : { *(.text .text.*) *(.rodata .rodata.*) *(.data .data.*) }
  .room 0x300000 (NOLOAD) : { *(.bss .bss.* COMMON) . = ALIGN(4); }
  /DISCARD/ : { *(.eh_frame*) *(.comment) *(.note*) }
}

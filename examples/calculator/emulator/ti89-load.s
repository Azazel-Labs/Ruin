| Puts files on the emulated TI-89 as its cable would: MAME has no cable for it. `check.py` puts this in memory that a
| real one doesn't have, with the files after it, and calls it while the calculator waits for a key. Each file is the
| length of its name, its name with a zero on each side, its length and what's in it, all from even places.
    .text
    movem.l %d0-%d7/%a0-%a6, -(%sp)
    move.l  0xC8, %a5
    lea     files(%pc), %a4
1:  move.w  (%a4)+, %d3
    beq     3f
    lea     (%a4, %d3.w), %a3
    | SymAdd, DerefSym
    pea     (-1, %a3)
    move.l  (0x5C * 4, %a5), %a0
    jsr     (%a0)
    move.l  %d0, (%sp)
    move.l  (0x79 * 4, %a5), %a0
    jsr     (%a0)
    addq.l  #4, %sp
    move.l  %a0, %a2
    | HeapAlloc
    move.l  (%a3)+, %d3
    move.l  %d3, -(%sp)
    move.l  (0x90 * 4, %a5), %a0
    jsr     (%a0)
    addq.l  #4, %sp
    move.w  %d0, (12, %a2)
    | HeapDeref
    move.w  %d0, -(%sp)
    move.l  (0x96 * 4, %a5), %a0
    jsr     (%a0)
    addq.l  #2, %sp
2:  move.b  (%a3)+, (%a0)+
    subq.l  #1, %d3
    bne     2b
    move.l  %a3, %d0
    addq.l  #1, %d0
    andi.w  #0xFFFE, %d0
    move.l  %d0, %a4
    bra     1b
3:  movem.l (%sp)+, %d0-%d7/%a0-%a6
    rts
    .even
files:

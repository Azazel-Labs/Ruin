| The program that's started by name. The page's is too big for how the TI-89 starts programs, which some versions of its
| software limit to 24 KB, and for one piece of memory, of which it gives no more than 64 KB. So that's in a file beside
| this one, packed and in two pieces (`pack` says how), and this unpacks it where there's room, runs it, and gives the
| memory back.
|
| Getting past the check on where a program may run is as pstarter does it, of GCC4TI, by Kevin Kofler and Lionel Debroux.

    | In the table of calls.
    .set HEAP_ALLOC, 0x90 * 4
    .set HEAP_FREE, 0x97 * 4
    .set HLOCK, 0x99 * 4
    .set HEAP_UNLOCK, 0x9F * 4
    .set HEAP_GET_LOCK, 0x9B * 4
    .set SYM_FIND_PTR, 0x283 * 4
    .set ST_HELP_MSG, 0xE6 * 4
    | On the calculators before the Titanium, the memory is there again this much higher, where programs may run.
    .set GHOST, 0x40000

    | Where things are from %a6.
    .set FILE, -2
    .set HANDLES, -8
    .set BASES, -20

    .text
    movem.l %d3-%d7/%a2-%a6, -(%sp)
    link    %a6, #-20
    clr.l   (HANDLES, %a6)
    clr.l   (HANDLES + 2, %a6)
    clr.w   (FILE, %a6)
    move.l  0xC8, %a5

    | The file.
    clr.w   -(%sp)
    pea     name_end(%pc)
    move.l  (SYM_FIND_PTR, %a5), %a0
    jsr     (%a0)
    addq.l  #6, %sp
    lea     no_file(%pc), %a3
    move.l  %a0, %d0
    beq     sorry
    move.w  (12, %a0), %d3
    beq     sorry
    move.w  %d3, -(%sp)
    move.l  (HEAP_GET_LOCK, %a5), %a0
    jsr     (%a0)
    tst.w   %d0
    bne     1f
    move.w  %d3, (FILE, %a6)
1:  move.l  (HLOCK, %a5), %a0
    jsr     (%a0)
    addq.l  #2, %sp
    | After its length: the sizes of the three pieces, and then the packed ones.
    lea     (2, %a0), %a4

    | Memory for each. The higher address is for those that run.
    moveq   #0, %d3
1:  move.l  %d3, %d4
    lsl.w   #2, %d4
    move.l  (%a4, %d4.w), -(%sp)
    move.l  (HEAP_ALLOC, %a5), %a0
    jsr     (%a0)
    addq.l  #4, %sp
    lea     no_memory(%pc), %a3
    tst.w   %d0
    beq     sorry
    move.w  %d4, %d5
    lsr.w   #1, %d5
    lea     (HANDLES, %a6), %a0
    move.w  %d0, (%a0, %d5.w)
    move.w  %d0, -(%sp)
    move.l  (HLOCK, %a5), %a0
    jsr     (%a0)
    addq.l  #2, %sp
    lea     (BASES, %a6), %a1
    move.l  %a0, (%a1, %d4.w)
    addq.w  #1, %d3
    cmpi.w  #3, %d3
    bne     1b

    | Whether the memory is there again higher up.
    move.l  (BASES + 8, %a6), %a0
    move.l  %a0, %a1
    adda.l  #GHOST, %a1
    moveq   #0, %d7
    move.l  #0x5275696E, (%a0)
    cmpi.l  #0x5275696E, (%a1)
    bne     1f
    clr.l   (%a0)
    tst.l   (%a1)
    bne     1f
    move.l  #GHOST, %d7
1:
    | The third piece starts as zeros.
    move.l  (8, %a4), %d0
    lsr.l   #2, %d0
1:  clr.l   (%a0)+
    subq.l  #1, %d0
    bne     1b

    lea     (12, %a4), %a0
    move.l  (BASES, %a6), %a1
    move.l  (%a4), %d0
    bsr     unpack
    move.l  (BASES + 4, %a6), %a1
    move.l  (4, %a4), %d0
    bsr     unpack
    | Then the places in each that have an address.
    move.l  (BASES, %a6), %a1
    add.l   %d7, (BASES, %a6)
    move.l  (BASES + 4, %a6), %a2
    add.l   %d7, (BASES + 4, %a6)
    bsr     settle
    move.l  %a2, %a1
    bsr     settle

    tst.l   %d7
    beq     run
    bsr     climb
run:
    move.l  (BASES, %a6), %a0
    jsr     (%a0)
    bra     tidy

    | Says what's wrong, which is at %a3.
sorry:
    move.l  %a3, -(%sp)
    move.l  (ST_HELP_MSG, %a5), %a0
    jsr     (%a0)
    addq.l  #4, %sp

tidy:
    moveq   #2, %d3
1:  lea     (HANDLES, %a6), %a0
    move.w  %d3, %d4
    add.w   %d4, %d4
    move.w  (%a0, %d4.w), %d0
    beq     2f
    move.w  %d0, -(%sp)
    move.l  (HEAP_FREE, %a5), %a0
    jsr     (%a0)
    addq.l  #2, %sp
2:  dbra    %d3, 1b
    move.w  (FILE, %a6), %d0
    beq     3f
    move.w  %d0, -(%sp)
    move.l  (HEAP_UNLOCK, %a5), %a0
    jsr     (%a0)
    addq.l  #2, %sp
3:  unlk    %a6
    movem.l (%sp)+, %d3-%d7/%a2-%a6
    rts

    | Unpacks from %a0 to %a1 until it has %d0 bytes, and leaves %a0 after it. A 0 bit is followed by a byte, and a 1 by
    | how many bytes to copy, less one, and from how far back: a 0 bit for as far as the last time, or a 1 and the distance.
unpack:
    movem.l %d3-%d4/%a2-%a3, -(%sp)
    lea     (%a1, %d0.l), %a2
    move.b  #0x80, %d0
    moveq   #0, %d4
1:  cmpa.l  %a2, %a1
    bcc     4f
    bsr     bit
    bcs     2f
    move.b  (%a0)+, (%a1)+
    bra     1b
2:  bsr     number
    move.w  %d1, %d3
    bsr     bit
    bcc     3f
    bsr     number
    move.l  %d1, %d4
    subq.l  #1, %d4
    lsl.l   #8, %d4
    move.b  (%a0)+, %d4
    addq.l  #1, %d4
3:  move.l  %a1, %a3
    suba.l  %d4, %a3
5:  move.b  (%a3)+, (%a1)+
    dbra    %d3, 5b
    bra     1b
4:  movem.l (%sp)+, %d3-%d4/%a2-%a3
    rts

    | A number from 1: its bits after the first, each after a 1, and then a 0.
number:
    moveq   #1, %d1
1:  bsr     bit
    bcc     2f
    bsr     bit
    addx.l  %d1, %d1
    bra     1b
2:  rts

    | The next bit, as the carry. %d0 has those that are left of a byte, and a 1 after them.
bit:
    add.b   %d0, %d0
    bne     1f
    move.b  (%a0)+, %d0
    addx.b  %d0, %d0
1:  rts

    | Puts where the pieces really are into the piece at %a1. %a0 has how far it is from each address to the next, in
    | words, until a 0. 255 is 254 further with no address there.
settle:
    subq.l  #2, %a1
1:  moveq   #0, %d0
    move.b  (%a0)+, %d0
    beq     3f
    cmpi.b  #255, %d0
    bne     2f
    adda.w  #508, %a1
    bra     1b
2:  add.w   %d0, %d0
    adda.w  %d0, %a1
    | The program was linked with its pieces at 0x100000, 0x200000 and 0x300000.
    move.l  (%a1), %d1
    move.l  %d1, %d2
    andi.l  #0xFFFFF, %d1
    swap    %d2
    lsr.w   #2, %d2
    andi.w  #0x3C, %d2
    lea     (BASES - 4, %a6), %a3
    add.l   (%a3, %d2.w), %d1
    move.l  %d1, (%a1)
    bra     1b
3:  rts

    | Goes on from here in the higher copy of memory. From version 2.04 of the calculator's software, that takes asking it
    | to let programs run there, as it does for its own.
climb:
    cmpi.l  #1000, (-4, %a5)
    bcs     2f
    movem.l %d3-%d7/%a2-%a6, -(%sp)
    lea     0x3E000, %a3
    lea     1f(%pc), %a4
    adda.l  %d7, %a4
    lea     (-20, %sp), %sp
    | It checks that the caller is in its own part of memory.
    move.l  %a5, %d0
    andi.l  #0xE00000, %d0
    addi.l  #0x20000, %d0
    move.l  %d0, (12, %sp)
    move.l  %d0, (16, %sp)
    trap    #12
    move.w  #0x2700, %sr
    moveq   #15, %d3
    move.l  %a4, -(%sp)
    clr.w   -(%sp)
    move.l  0xAC, %a0
    jmp     (%a0)
1:  lea     (20, %sp), %sp
    movem.l (%sp)+, %d3-%d7/%a2-%a6
2:  move.l  (%sp)+, %a0
    adda.l  %d7, %a0
    jmp     (%a0)

no_file:
    .asciz  "Send elemdata too"
no_memory:
    .asciz  "Not enough memory"
    .byte   0
    .ascii  "elemdata"
name_end:
    .byte   0
    .even

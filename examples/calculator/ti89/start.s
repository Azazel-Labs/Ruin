| What runs first in the program: `launch.s` jumps to `start`, with the address of the calculator's table of calls in
| %a5. It shows the page and passes the keys on, until ESC.

    .set SCREEN, 0x4C00
    .set SCREEN_BYTES, 240 / 8 * 128
    | The program's part of the screen, at 30 bytes a row.
    .set PAGE_BYTES, 240 / 8 * 100
    .set STACK_BYTES, 16 * 1024
    | In the table of calls.
    .set NGETCHX, 0x51 * 4
    .set KEY_ESC, 264

    .section .start, "ax"
    .globl start
start:
    movem.l %d3-%d7/%a2-%a6, -(%sp)
    | What was on the screen, for afterwards.
    lea     SCREEN, %a0
    lea     behind, %a1
    move.w  #SCREEN_BYTES / 4 - 1, %d0
1:  move.l  (%a0), (%a1)+
    clr.l   (%a0)+
    dbra    %d0, 1b
    | The layout goes deeper than what's left of the calculator's own 16 KB.
    move.l  %sp, old_stack
    lea     stack_end, %sp
    jsr     table_new
    move.l  %a0, %a4

draw:
    move.l  #PAGE_BYTES, -(%sp)
    move.l  #SCREEN, -(%sp)
    move.l  %a4, -(%sp)
    jsr     table_draw
    lea     (12, %sp), %sp

key:
    move.l  (NGETCHX, %a5), %a0
    jsr     (%a0)
    | The same whether it's held or was just pressed.
    andi.w  #0xF7FF, %d0
    cmpi.w  #KEY_ESC, %d0
    beq     leave
    moveq   #0, %d1
    lea     arrows(%pc), %a0
    moveq   #10, %d1
1:  cmp.w   (%a0)+, %d0
    beq     press
    addq.w  #1, %d1
    cmpi.w  #14, %d1
    bne     1b
    subi.w  #'0', %d0
    cmpi.w  #9, %d0
    bhi     key
    moveq   #0, %d1
    move.w  %d0, %d1
press:
    move.l  %d1, -(%sp)
    move.l  %a4, -(%sp)
    jsr     table_press
    addq.l  #8, %sp
    bra     draw

leave:
    move.l  old_stack, %sp
    lea     SCREEN, %a0
    lea     behind, %a1
    move.w  #SCREEN_BYTES / 4 - 1, %d0
1:  move.l  (%a1)+, (%a0)+
    dbra    %d0, 1b
    movem.l (%sp)+, %d3-%d7/%a2-%a6
    rts

    | Up, down, left and right, as `table_press` numbers them from 10.
arrows:
    .word   337, 340, 338, 344

    .text
    | The chip has no instruction for this that the compiler would use, and nothing else runs meanwhile that would look:
    | puts a new value where there's the old one, and gives what was there.
    .globl __sync_val_compare_and_swap_1
__sync_val_compare_and_swap_1:
    move.l  (4, %sp), %a0
    moveq   #0, %d0
    move.b  (%a0), %d0
    cmp.b   (11, %sp), %d0
    bne     1f
    move.b  (15, %sp), (%a0)
1:  rts

    | `mulu.l %dy, %dl`, which only later chips have: `pack` makes those calls to this, with 4 * y and 4 * l in the two
    | bytes after.
    .globl multiply
multiply:
    movem.l %d0-%d7/%a0-%a1, -(%sp)
    move.l  (40, %sp), %a1
    addq.l  #2, (40, %sp)
    moveq   #0, %d0
    move.b  (%a1)+, %d0
    move.l  (%sp, %d0.w), %d2
    move.b  (%a1), %d0
    lea     (%sp, %d0.w), %a0
    move.l  (%a0), %d3
    | Only one of the two may be over 16 bits, or the product is over 32.
    move.l  %d2, %d4
    swap    %d4
    move.l  %d3, %d5
    swap    %d5
    moveq   #0, %d6
    tst.w   %d4
    beq     1f
    tst.w   %d5
    sne     %d6
1:  mulu.w  %d3, %d4
    mulu.w  %d2, %d5
    add.l   %d5, %d4
    swap    %d4
    tst.w   %d4
    beq     2f
    moveq   #1, %d6
    clr.w   %d4
2:  mulu.w  %d2, %d3
    add.l   %d4, %d3
    bcc     3f
    moveq   #1, %d6
3:  move.l  %d3, (%a0)
    | What it says of the product: V is that it was too big.
    moveq   #0, %d0
    tst.l   %d3
    beq     4f
    bpl     5f
    moveq   #8, %d0
    bra     5f
4:  moveq   #4, %d0
5:  tst.b   %d6
    beq     6f
    ori.w   #2, %d0
6:  move.w  %d0, %ccr
    movem.l (%sp)+, %d0-%d7/%a0-%a1
    rts

    | Where a panic would end. The page's tests are there so that none does.
    .globl abort
abort:
    bra     abort

    .bss
    .even
old_stack:
    .space  4
behind:
    .space  SCREEN_BYTES
    .globl stack, stack_end
stack:
    .space  STACK_BYTES
stack_end:

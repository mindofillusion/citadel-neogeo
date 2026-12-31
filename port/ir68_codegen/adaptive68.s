    org 0
    movem.l d2-d7/a2-a6,-(sp)
    movea.l 48(sp),a0
    movea.l 52(sp),a1
    movea.l 56(sp),a2
    move.w 64(sp),d4
    lsr.w #2,d4
    add.w 64(sp),d4
    swap d4
    move.w 60(sp),d4
    andi.w #$fff9,d4
    movea.l 68(sp),a5
    move.w 62(sp),d5
    move.w d5,d6
    ori.w #$8000,d5
    lsl.w #6,d6
    movea.l #$3c0002,a3
    movea.w 66(sp),a4
    moveq #63,d7
column:
    move.w (a0),d0
    moveq #0,d1
    move.b (a2,d0.w),d1
    bne.s visible
    clr.w (a1)+
    bra.w next
visible:
    move.w d5,-2(a3)
    move.w d1,d2
    addi.w #$03ff,d2
    move.w d2,(a3)
    move.w 64(sp),d2
    cmp.w d2,d0
    bhi.s faraway
    move.w #$c020,(a1)+
    move.w d2,d3
    move.w d4,d2
    lsr.w #1,d3
    cmp.w d3,d0
    bhi.s half
    moveq #2,d3
    ori.w #1,d2
    bra.s shaded
half:
    moveq #1,d3
    bra.s shaded
faraway:
    lsl.w #6,d1
    andi.w #$3f80,d1
    ori.w #$c010,d1
    move.w d1,(a1)+
    move.w 6(a0),d2
    andi.w #1,d2
    or.w d4,d2
    move.l d4,d3
    swap d3
    cmp.w d3,d0
    bhs.s clearflag
    move.w 4(a0),d3
    andi.w #1,d3
    addq.w #1,d3
    btst d3,61(sp)
    beq.s clearflag
    ori.w #1,d2
clearflag:
    moveq #0,d3
shaded:
    move.w d6,-2(a3)
    move.w 6(a0),d1
    andi.w #62,d1
    subq.w #2,d1
    cmp.w a4,d0
    bhs.s dark
    btst #0,5(a0)
    bne.s dark
    ori.w #$1000,d2
    bra.s palette
dark:
    ori.w #$3000,d2
palette:
    lsl.w #7,d1
    add.w d1,d2
    add.w d1,d1
    add.w d1,d1
    moveq #0,d0
    move.w 2(a0),d0
    lsl.w #4,d0
    or.w d1,d0
    add.w d0,d0
    movea.l a5,a6
    adda.l d0,a6
    tst.w d3
    bne.w centered
    rept 16
    move.w (a6)+,(a3)
    nop     ; 12 cycles entre deux mots de donnees VRAM
    move.w d2,(a3)
    endr
    bra.w next
centered:
    ; L0, moitié basse puis moitié haute. Deux ou quatre sous-tuiles.
    adda.w #16,a6
    movea.l 72(sp),a5
    cmpi.w #2,d3
    beq.w quarter
    moveq #1,d0
pairhalf:
    rept 8
    move.w (a6)+,d3
    add.l d3,d3
    moveq #0,d1
    move.b (a5,d3.l),d1
    move.w d1,(a3)
    move.b 1(a5,d3.l),d1
    move.w d2,(a3)
    nop
    move.w d1,(a3)
    nop
    move.w d2,(a3)
    moveq #0,d3
    endr
    suba.w #32,a6
    dbra d0,pairhalf
    bra.w restore
quarter:
    moveq #1,d0
quadhalf:
    rept 4
    move.w (a6)+,d3
    add.l d3,d3
    moveq #0,d1
    move.b (a5,d3.l),d1
    lsr.w #4,d1
    move.w d1,(a3)
    move.b (a5,d3.l),d1
    move.w d2,(a3)
    andi.w #15,d1
    move.w d1,(a3)
    move.b 1(a5,d3.l),d1
    move.w d2,(a3)
    lsr.w #4,d1
    move.w d1,(a3)
    move.b 1(a5,d3.l),d1
    move.w d2,(a3)
    andi.w #15,d1
    move.w d1,(a3)
    nop
    move.w d2,(a3)
    moveq #0,d3
    endr
    suba.w #16,a6
    dbra d0,quadhalf
restore:
    movea.l 68(sp),a5
next:
    addq.l #8,a0
    addq.w #1,d5
    addi.w #64,d6
    dbra d7,column
    movem.l (sp)+,d2-d7/a2-a6
    rts

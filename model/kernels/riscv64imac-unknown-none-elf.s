	.attribute	4, 16
	.attribute	5, "rv64i2p1_m2p0_a2p1_c2p0_zmmul1p0_zaamo1p0_zalrsc1p0_zca1p0"
	.file	"mac_kernels.474b000648fff37-cgu.0"
	.section	.text.dot_i8,"ax",@progbits
	.globl	dot_i8
	.p2align	1
	.type	dot_i8,@function
dot_i8:
	bltu	a3, a1, .LBB0_2
	mv	a3, a1
.LBB0_2:
	li	a1, 0
	beqz	a3, .LBB0_5
	add	a3, a3, a2
.LBB0_4:
	lb	a4, 0(a0)
	lb	a5, 0(a2)
	mul	a4, a5, a4
	addi	a2, a2, 1
	addw	a1, a1, a4
	addi	a0, a0, 1
	bne	a2, a3, .LBB0_4
.LBB0_5:
	mv	a0, a1
	ret
.Lfunc_end0:
	.size	dot_i8, .Lfunc_end0-dot_i8

	.section	.text.dot_i8_unrolled8,"ax",@progbits
	.globl	dot_i8_unrolled8
	.p2align	1
	.type	dot_i8_unrolled8,@function
dot_i8_unrolled8:
	addi	sp, sp, -96
	sd	s0, 88(sp)
	sd	s1, 80(sp)
	sd	s2, 72(sp)
	sd	s3, 64(sp)
	sd	s4, 56(sp)
	sd	s5, 48(sp)
	sd	s6, 40(sp)
	sd	s7, 32(sp)
	sd	s8, 24(sp)
	sd	s9, 16(sp)
	sd	s10, 8(sp)
	mv	a4, a0
	li	a0, -15
	srli	a0, a0, 1
	and	a6, a1, a0
	and	a5, a3, a0
	seqz	a0, a6
	seqz	a7, a5
	or	a0, a0, a7
	andi	a1, a1, 7
	andi	a3, a3, 7
	beqz	a0, .LBB1_2
	li	a0, 0
	j	.LBB1_5
.LBB1_2:
	li	a7, 8
	sub	t0, a7, a5
	sub	a7, a7, a6
	mv	t1, a2
	mv	t2, a4
.LBB1_3:
	lb	t3, 0(t1)
	lb	t4, 0(t2)
	lb	t5, 1(t2)
	lb	t6, 2(t2)
	lb	s0, 3(t2)
	lb	s1, 1(t1)
	lb	s2, 2(t1)
	lb	s3, 3(t1)
	lb	s4, 4(t1)
	mul	t3, t3, t4
	lb	t4, 4(t2)
	lb	s5, 5(t2)
	lb	s6, 6(t2)
	lb	s7, 7(t2)
	lb	s8, 5(t1)
	lb	s9, 6(t1)
	lb	s10, 7(t1)
	mul	t5, s1, t5
	mul	t6, s2, t6
	mul	s0, s3, s0
	mul	t4, s4, t4
	mul	s1, s8, s5
	mul	s2, s9, s6
	mul	s3, s10, s7
	add	a0, a0, t3
	add	t5, t5, t6
	add	t4, t4, s0
	add	a0, a0, t5
	add	t4, t4, s1
	add	a0, a0, t4
	add	s2, s2, s3
	addw	a0, a0, s2
	beqz	a7, .LBB1_5
	mv	t3, t0
	addi	t0, t0, 8
	addi	a7, a7, 8
	addi	t2, t2, 8
	addi	t1, t1, 8
	bnez	t3, .LBB1_3
.LBB1_5:
	bltu	a3, a1, .LBB1_7
	mv	a3, a1
.LBB1_7:
	beqz	a3, .LBB1_10
	add	a4, a4, a6
	add	a3, a3, a5
	add	a5, a5, a2
	add	a2, a2, a3
.LBB1_9:
	lb	a1, 0(a4)
	lb	a3, 0(a5)
	mul	a1, a3, a1
	addi	a5, a5, 1
	addw	a0, a0, a1
	addi	a4, a4, 1
	bne	a5, a2, .LBB1_9
.LBB1_10:
	ld	s0, 88(sp)
	ld	s1, 80(sp)
	ld	s2, 72(sp)
	ld	s3, 64(sp)
	ld	s4, 56(sp)
	ld	s5, 48(sp)
	ld	s6, 40(sp)
	ld	s7, 32(sp)
	ld	s8, 24(sp)
	ld	s9, 16(sp)
	ld	s10, 8(sp)
	addi	sp, sp, 96
	ret
.Lfunc_end1:
	.size	dot_i8_unrolled8, .Lfunc_end1-dot_i8_unrolled8

	.section	.text.dot_packed3_u64,"ax",@progbits
	.globl	dot_packed3_u64
	.p2align	1
	.type	dot_packed3_u64,@function
dot_packed3_u64:
	addi	sp, sp, -80
	sd	s0, 72(sp)
	sd	s1, 64(sp)
	sd	s2, 56(sp)
	sd	s3, 48(sp)
	sd	s4, 40(sp)
	sd	s5, 32(sp)
	sd	s6, 24(sp)
	sd	s7, 16(sp)
	sd	s8, 8(sp)
	mv	a4, a0
	li	a0, -113
	srli	a6, a0, 4
	lui	a5, 512
	and	a7, a1, a6
	addi	a5, a5, -1
	beqz	a7, .LBB2_12
	addi	a0, a7, -8
	srli	t1, a3, 3
	srli	a0, a0, 3
	andi	t0, a3, -8
	bltu	t1, a0, .LBB2_3
	mv	t1, a0
.LBB2_3:
	li	a0, 0
	slli	t1, t1, 6
	add	t1, t1, a4
	neg	t0, t0
	addi	t1, t1, 64
	mv	t2, a2
	mv	t3, a4
.LBB2_4:
	beqz	t0, .LBB2_6
	ld	t4, 0(t2)
	ld	t5, 8(t2)
	ld	t6, 0(t3)
	ld	s0, 8(t3)
	ld	s1, 16(t3)
	ld	s2, 24(t3)
	ld	s3, 16(t2)
	ld	s4, 24(t2)
	mul	t4, t4, t6
	mul	t5, t5, s0
	ld	t6, 32(t2)
	ld	s0, 40(t2)
	ld	s5, 32(t3)
	ld	s6, 40(t3)
	ld	s7, 48(t3)
	ld	s8, 48(t2)
	mul	s1, s3, s1
	mul	s2, s4, s2
	ld	s3, 56(t3)
	ld	s4, 56(t2)
	mul	t6, t6, s5
	mul	s0, s0, s6
	mul	s5, s8, s7
	mul	s3, s4, s3
	add	t4, t4, t5
	add	s1, s1, s2
	add	t6, t6, s0
	add	t4, t4, s1
	add	t6, t6, s5
	add	t4, t4, t6
	add	t4, t4, s3
	srli	t4, t4, 42
	and	t4, t4, a5
	add	a0, a0, t4
	addi	t3, t3, 64
	addi	t0, t0, 8
	addi	t2, t2, 64
	bne	t3, t1, .LBB2_4
.LBB2_6:
	andi	t0, a1, 7
	andi	a1, a3, 7
	bltu	a1, t0, .LBB2_8
.LBB2_7:
	mv	a1, t0
.LBB2_8:
	beqz	a1, .LBB2_11
	and	a6, a3, a6
	slli	a7, a7, 3
	srli	a3, a3, 3
	slli	a6, a6, 3
	slli	a3, a3, 6
	slli	a1, a1, 3
	add	a4, a4, a7
	or	a3, a3, a1
	add	a1, a2, a6
	add	a2, a2, a3
.LBB2_10:
	ld	a3, 0(a4)
	ld	a6, 0(a1)
	mul	a3, a6, a3
	srli	a3, a3, 42
	and	a3, a3, a5
	addi	a1, a1, 8
	add	a0, a0, a3
	addi	a4, a4, 8
	bne	a1, a2, .LBB2_10
.LBB2_11:
	ld	s0, 72(sp)
	ld	s1, 64(sp)
	ld	s2, 56(sp)
	ld	s3, 48(sp)
	ld	s4, 40(sp)
	ld	s5, 32(sp)
	ld	s6, 24(sp)
	ld	s7, 16(sp)
	ld	s8, 8(sp)
	addi	sp, sp, 80
	ret
.LBB2_12:
	li	a0, 0
	andi	t0, a1, 7
	andi	a1, a3, 7
	bgeu	a1, t0, .LBB2_7
	j	.LBB2_8
.Lfunc_end2:
	.size	dot_packed3_u64, .Lfunc_end2-dot_packed3_u64

	.section	.text.matvec_i8,"ax",@progbits
	.globl	matvec_i8
	.p2align	1
	.type	matvec_i8,@function
matvec_i8:
	beqz	a3, .LBB3_9
	divu	a1, a1, a3
	bltu	a5, a1, .LBB3_3
	mv	a5, a1
.LBB3_3:
	beqz	a5, .LBB3_8
	li	a6, 0
	add	a1, a2, a3
.LBB3_5:
	li	a7, 0
	mv	t0, a0
	mv	t1, a2
.LBB3_6:
	lb	t2, 0(t0)
	lb	t3, 0(t1)
	mul	t2, t3, t2
	addi	t1, t1, 1
	add	a7, a7, t2
	addi	t0, t0, 1
	bne	t1, a1, .LBB3_6
	slli	t0, a6, 2
	add	t0, t0, a4
	addi	t1, a6, 1
	sw	a7, 0(t0)
	add	a0, a0, a3
	mv	a6, t1
	bltu	t1, a5, .LBB3_5
.LBB3_8:
	ret
.LBB3_9:
.Lpcrel_hi0:
	auipc	a0, %pcrel_hi(.Lanon.216be376fdabe883ddb334ef0969900c.0)
.Lpcrel_hi1:
	auipc	a1, %pcrel_hi(.Lanon.216be376fdabe883ddb334ef0969900c.2)
	addi	a0, a0, %pcrel_lo(.Lpcrel_hi0)
	addi	a2, a1, %pcrel_lo(.Lpcrel_hi1)
	li	a1, 55
	call	_RNvNtCs1lmNQFicPMN_4core9panicking9panic_fmt
.Lfunc_end3:
	.size	matvec_i8, .Lfunc_end3-matvec_i8

	.type	.Lanon.216be376fdabe883ddb334ef0969900c.0,@object
	.section	.rodata..Lanon.216be376fdabe883ddb334ef0969900c.0,"a",@progbits
.Lanon.216be376fdabe883ddb334ef0969900c.0:
	.ascii	"chunk size must be non-zero"
	.size	.Lanon.216be376fdabe883ddb334ef0969900c.0, 27

	.type	.Lanon.216be376fdabe883ddb334ef0969900c.1,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.216be376fdabe883ddb334ef0969900c.1:
	.asciz	"src/lib.rs"
	.size	.Lanon.216be376fdabe883ddb334ef0969900c.1, 11

	.type	.Lanon.216be376fdabe883ddb334ef0969900c.2,@object
	.section	.rodata..Lanon.216be376fdabe883ddb334ef0969900c.2,"a",@progbits
	.p2align	3, 0x0
.Lanon.216be376fdabe883ddb334ef0969900c.2:
	.quad	.Lanon.216be376fdabe883ddb334ef0969900c.1
	.asciz	"\n\000\000\000\000\000\000\000\025\000\000\000\031\000\000"
	.size	.Lanon.216be376fdabe883ddb334ef0969900c.2, 24

	.ident	"rustc version 1.99.0 (b940084d7 2026-09-28)"
	.section	".note.GNU-stack","",@progbits

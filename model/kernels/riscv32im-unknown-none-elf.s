	.attribute	4, 16
	.attribute	5, "rv32i2p1_m2p0_zmmul1p0"
	.file	"mac_kernels.2ce66a92338b749a-cgu.0"
	.section	.text.dot_i8,"ax",@progbits
	.globl	dot_i8
	.p2align	2
	.type	dot_i8,@function
dot_i8:
	bltu	a3, a1, .LBB0_2
	mv	a3, a1
.LBB0_2:
	li	a1, 0
	beqz	a3, .LBB0_5
	add	a3, a2, a3
.LBB0_4:
	lb	a4, 0(a0)
	lb	a5, 0(a2)
	mul	a4, a5, a4
	addi	a2, a2, 1
	add	a1, a4, a1
	addi	a0, a0, 1
	bne	a2, a3, .LBB0_4
.LBB0_5:
	mv	a0, a1
	ret
.Lfunc_end0:
	.size	dot_i8, .Lfunc_end0-dot_i8

	.section	.text.dot_i8_unrolled8,"ax",@progbits
	.globl	dot_i8_unrolled8
	.p2align	2
	.type	dot_i8_unrolled8,@function
dot_i8_unrolled8:
	addi	sp, sp, -48
	sw	s0, 44(sp)
	sw	s1, 40(sp)
	sw	s2, 36(sp)
	sw	s3, 32(sp)
	sw	s4, 28(sp)
	sw	s5, 24(sp)
	sw	s6, 20(sp)
	sw	s7, 16(sp)
	sw	s8, 12(sp)
	sw	s9, 8(sp)
	sw	s10, 4(sp)
	mv	a4, a0
	lui	a0, 524288
	addi	a0, a0, -8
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
	add	a0, t3, a0
	add	t5, t5, t6
	add	t4, s0, t4
	add	a0, a0, t5
	add	t4, t4, s1
	add	a0, a0, t4
	add	s2, s2, s3
	add	a0, a0, s2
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
	add	a5, a2, a5
	add	a2, a2, a3
.LBB1_9:
	lb	a1, 0(a4)
	lb	a3, 0(a5)
	mul	a1, a3, a1
	addi	a5, a5, 1
	add	a0, a1, a0
	addi	a4, a4, 1
	bne	a5, a2, .LBB1_9
.LBB1_10:
	lw	s0, 44(sp)
	lw	s1, 40(sp)
	lw	s2, 36(sp)
	lw	s3, 32(sp)
	lw	s4, 28(sp)
	lw	s5, 24(sp)
	lw	s6, 20(sp)
	lw	s7, 16(sp)
	lw	s8, 12(sp)
	lw	s9, 8(sp)
	lw	s10, 4(sp)
	addi	sp, sp, 48
	ret
.Lfunc_end1:
	.size	dot_i8_unrolled8, .Lfunc_end1-dot_i8_unrolled8

	.section	.text.dot_packed3_u64,"ax",@progbits
	.globl	dot_packed3_u64
	.p2align	2
	.type	dot_packed3_u64,@function
dot_packed3_u64:
	addi	sp, sp, -64
	sw	ra, 60(sp)
	sw	s0, 56(sp)
	sw	s1, 52(sp)
	sw	s2, 48(sp)
	sw	s3, 44(sp)
	sw	s4, 40(sp)
	sw	s5, 36(sp)
	sw	s6, 32(sp)
	sw	s7, 28(sp)
	sw	s8, 24(sp)
	sw	s9, 20(sp)
	sw	s10, 16(sp)
	sw	s11, 12(sp)
	mv	a5, a1
	lui	a7, 65536
	addi	a7, a7, -8
	lui	a6, 512
	sw	a7, 0(sp)
	and	t0, a1, a7
	addi	a6, a6, -1
	sw	a2, 8(sp)
	sw	a0, 4(sp)
	beqz	t0, .LBB2_12
	mv	a4, a0
	addi	a0, t0, -8
	srli	t2, a3, 3
	srli	a0, a0, 3
	andi	t1, a3, -8
	bltu	t2, a0, .LBB2_3
	mv	t2, a0
.LBB2_3:
	li	a0, 0
	li	a1, 0
	slli	t2, t2, 6
	add	t2, t2, a4
	neg	t1, t1
	addi	t2, t2, 64
	mv	t3, a2
	mv	t4, a4
.LBB2_4:
	beqz	t1, .LBB2_6
	lw	t5, 0(t4)
	lw	t6, 4(t4)
	lw	s0, 0(t3)
	lw	s1, 4(t3)
	lw	s2, 8(t4)
	lw	s3, 12(t4)
	lw	s4, 8(t3)
	lw	s5, 12(t3)
	mul	t6, s0, t6
	mulhu	s6, s0, t5
	mul	s1, s1, t5
	mul	t5, s0, t5
	mul	s0, s4, s3
	mulhu	s3, s4, s2
	mul	s5, s5, s2
	lw	s7, 16(t4)
	lw	s8, 20(t4)
	lw	s9, 16(t3)
	mul	s2, s4, s2
	lw	s4, 20(t3)
	lw	s10, 24(t4)
	lw	s11, 28(t4)
	lw	ra, 24(t3)
	lw	a7, 28(t3)
	mul	s8, s9, s8
	mulhu	a4, s9, s7
	mul	s4, s4, s7
	mul	s7, s9, s7
	add	t6, s6, t6
	add	t6, t6, s1
	add	s0, s3, s0
	add	s0, s0, s5
	add	t5, s2, t5
	add	t6, s0, t6
	sltu	s0, t5, s2
	add	t6, t6, s0
	add	a4, a4, s8
	add	a4, a4, s4
	add	t5, s7, t5
	sltu	s0, t5, s7
	mul	s1, ra, s11
	mulhu	s2, ra, s10
	lw	s3, 32(t4)
	lw	s4, 36(t4)
	lw	s5, 32(t3)
	mul	a7, a7, s10
	mul	s6, ra, s10
	lw	s7, 36(t3)
	lw	s8, 40(t4)
	lw	s9, 44(t4)
	lw	s10, 40(t3)
	lw	s11, 44(t3)
	mul	s4, s5, s4
	mulhu	ra, s5, s3
	mul	s5, s5, s3
	add	a4, a4, s0
	mul	s0, s7, s3
	add	s1, s2, s1
	add	t5, s6, t5
	add	a7, s1, a7
	sltu	s1, t5, s6
	add	a4, a4, t6
	add	a7, a7, s1
	mul	t6, s10, s9
	mulhu	s1, s10, s8
	add	s4, ra, s4
	add	t5, s5, t5
	add	s0, s4, s0
	sltu	s2, t5, s5
	add	a4, a7, a4
	add	s0, s0, s2
	mul	a7, s11, s8
	lw	s2, 48(t4)
	lw	s3, 52(t4)
	lw	s4, 48(t3)
	add	t6, s1, t6
	mul	s1, s10, s8
	lw	s5, 52(t3)
	lw	s6, 56(t4)
	lw	s7, 60(t4)
	lw	s8, 56(t3)
	lw	s9, 60(t3)
	mul	s3, s4, s3
	mulhu	s10, s4, s2
	mul	s4, s4, s2
	add	a7, t6, a7
	mul	t6, s5, s2
	add	t5, s1, t5
	mul	s2, s8, s7
	mulhu	s5, s8, s6
	mul	s7, s8, s6
	mul	s6, s9, s6
	sltu	s1, t5, s1
	add	a4, s0, a4
	add	a7, a7, s1
	add	s3, s10, s3
	add	t5, s4, t5
	add	t6, s3, t6
	sltu	s0, t5, s4
	add	a4, a7, a4
	add	t6, t6, s0
	add	s2, s5, s2
	add	t5, s7, t5
	add	s2, s2, s6
	sltu	a7, t5, s7
	add	a4, t6, a4
	add	a7, s2, a7
	add	a4, a7, a4
	srli	a4, a4, 10
	and	a4, a4, a6
	add	a0, a4, a0
	sltu	a4, a0, a4
	add	a1, a1, a4
	addi	t4, t4, 64
	addi	t1, t1, 8
	addi	t3, t3, 64
	bne	t4, t2, .LBB2_4
.LBB2_6:
	andi	t1, a5, 7
	andi	a5, a3, 7
	bltu	a5, t1, .LBB2_8
.LBB2_7:
	mv	a5, t1
.LBB2_8:
	lw	t1, 8(sp)
	lw	a2, 4(sp)
	beqz	a5, .LBB2_11
	lw	a4, 0(sp)
	and	a4, a3, a4
	slli	t0, t0, 3
	srli	a3, a3, 3
	slli	a7, a4, 3
	slli	a3, a3, 6
	slli	a5, a5, 3
	add	a4, a2, t0
	or	a2, a3, a5
	add	a3, t1, a7
	add	a2, t1, a2
.LBB2_10:
	lw	a5, 0(a4)
	lw	a7, 4(a4)
	lw	t0, 0(a3)
	lw	t1, 4(a3)
	mul	a7, t0, a7
	mulhu	t0, t0, a5
	mul	a5, t1, a5
	add	a7, t0, a7
	add	a5, a7, a5
	srli	a5, a5, 10
	and	a5, a5, a6
	add	a0, a5, a0
	sltu	a5, a0, a5
	addi	a3, a3, 8
	add	a1, a1, a5
	addi	a4, a4, 8
	bne	a3, a2, .LBB2_10
.LBB2_11:
	lw	ra, 60(sp)
	lw	s0, 56(sp)
	lw	s1, 52(sp)
	lw	s2, 48(sp)
	lw	s3, 44(sp)
	lw	s4, 40(sp)
	lw	s5, 36(sp)
	lw	s6, 32(sp)
	lw	s7, 28(sp)
	lw	s8, 24(sp)
	lw	s9, 20(sp)
	lw	s10, 16(sp)
	lw	s11, 12(sp)
	addi	sp, sp, 64
	ret
.LBB2_12:
	li	a0, 0
	li	a1, 0
	andi	t1, a5, 7
	andi	a5, a3, 7
	bgeu	a5, t1, .LBB2_7
	j	.LBB2_8
.Lfunc_end2:
	.size	dot_packed3_u64, .Lfunc_end2-dot_packed3_u64

	.section	.text.matvec_i8,"ax",@progbits
	.globl	matvec_i8
	.p2align	2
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
	add	a7, t2, a7
	addi	t0, t0, 1
	bne	t1, a1, .LBB3_6
	slli	t0, a6, 2
	add	t0, a4, t0
	addi	t1, a6, 1
	sw	a7, 0(t0)
	add	a0, a0, a3
	mv	a6, t1
	bltu	t1, a5, .LBB3_5
.LBB3_8:
	ret
.LBB3_9:
	lui	a0, %hi(.Lanon.216be376fdabe883ddb334ef0969900c.0)
	addi	a0, a0, %lo(.Lanon.216be376fdabe883ddb334ef0969900c.0)
	lui	a2, %hi(.Lanon.216be376fdabe883ddb334ef0969900c.2)
	addi	a2, a2, %lo(.Lanon.216be376fdabe883ddb334ef0969900c.2)
	li	a1, 55
	call	_RNvNtCscweipViBem9_4core9panicking9panic_fmt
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
	.p2align	2, 0x0
.Lanon.216be376fdabe883ddb334ef0969900c.2:
	.word	.Lanon.216be376fdabe883ddb334ef0969900c.1
	.asciz	"\n\000\000\000\025\000\000\000\031\000\000"
	.size	.Lanon.216be376fdabe883ddb334ef0969900c.2, 16

	.ident	"rustc version 1.99.0 (b940084d7 2026-09-28)"
	.section	".note.GNU-stack","",@progbits

MADE UP for tests/m13/test_m13_precompile.py: no run, program or loop below is real.

## Mode checked, gpt2-recorded-16x16: tests/requests/gpt2-16x16.txt
CHECKED hints=10 challenges=5 weight_pass=100 linear_rows=40 attention=20
REGION weight-pass-1-attn cycles=300 calls=1
REGION product-1-attn cycles=700 calls=3
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=1 hints_bytes=40 cycles=1000 gas=2000 wall_s=1.000 checks_passed=5 requests=1

## Mode checked, gpt2-uint256-16x16: tests/requests/gpt2-16x16.txt
CHECKED hints=10 challenges=5 weight_pass=100 linear_rows=40 attention=20
REGION weight-pass-1-attn cycles=200 calls=1
REGION product-1-attn cycles=500 calls=3
SYSCALL UINT256_MUL_CARRY 160
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=1 hints_bytes=40 cycles=800 gas=2100 wall_s=1.000 checks_passed=5 requests=1

### The loops

$ python3 -I model/guest_loops.py
== innermost loops that multiply, in the guest program (static counts read from its disassembly)
   mode plain: products 1, 4, 5, 6, 7 (intgpt2_model::Direct::linear): 1 such loop
       5 instructions at 10 to 20: lb, mul, add, addi, bne
   mode checked: the check of products 1, 4, 5, 6, 7 (intgpt2_check::Checked::linear): 2 such loops
      10 instructions at 30 to 40: lb, lb, mul, mulh, mul, mulh, mul, mulh, mul, mulh
       6 instructions at 50 to 60: lw, ld, mul, mulhsu, mul, mulhsu
   mode checked: the mix check, per value (intgpt2_check::checks::Mix::value): no function of that name in this program (inlined elsewhere, or not built)
   mode checked: the scores check (intgpt2_check::checks::Scores::row): 1 such loop
       8 instructions at 70 to 80: lw, mul, mulh, mul, mulh, srai, neg, bne
$ python3 -I model/guest_loops.py --m13 out/m13/variant/intgpt2-guest-sums-uint256
== innermost loops that call SP1's 256-bit multiply-add or multiply, in the variant of M13 (static counts read from its disassembly)
   the variant of M13: the check of products 1, 4, 5, 6, 7 (intgpt2_check::wide::Checked::linear): 2 such loops
       5 instructions at 90 to a0: lwu, xor, sd, ecall, bne
       5 instructions at b0 to c0: lbu, xori, sd, ecall, bltu
   the variant of M13: the scores check (intgpt2_check::wide::Scores::row): 1 such loop
       7 instructions at d0 to e0: lwu, xor, sd, ecall, srai, neg, bne

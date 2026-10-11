# Independent SysV observer. Save the C caller's preserved registers, give each
# a distinct full-width sentinel, call the actual leaf, observe, then restore.
.text
.globl anvl_test_copy
.hidden anvl_test_copy
.type anvl_test_copy,@function
anvl_test_copy:
    push %rbx
    push %rbp
    push %r12
    push %r13
    push %r14
    push %r15
    sub $24, %rsp
    mov %rcx, (%rsp)
    mov %rsp, 8(%rsp)
    movabs $0x8123456789abcdef, %rbx
    movabs $0x923456789abcdef0, %rbp
    movabs $0xa3456789abcdef01, %r12
    movabs $0xb456789abcdef012, %r13
    movabs $0xc56789abcdef0123, %r14
    movabs $0xd6789abcdef01234, %r15
    cld
    call memcpy
    xor %r11d, %r11d
    movabs $0x8123456789abcdef, %r10
    cmp %r10, %rbx
    je 1f
    or $1, %r11d
1:  movabs $0x923456789abcdef0, %r10
    cmp %r10, %rbp
    je 2f
    or $2, %r11d
2:  movabs $0xa3456789abcdef01, %r10
    cmp %r10, %r12
    je 3f
    or $4, %r11d
3:  movabs $0xb456789abcdef012, %r10
    cmp %r10, %r13
    je 4f
    or $8, %r11d
4:  movabs $0xc56789abcdef0123, %r10
    cmp %r10, %r14
    je 5f
    or $16, %r11d
5:  movabs $0xd6789abcdef01234, %r10
    cmp %r10, %r15
    je 6f
    or $32, %r11d
6:  cmp %rsp, 8(%rsp)
    je 7f
    or $64, %r11d
7:  pushfq
    pop %r10
    and $1024, %r10
    or %r10, %r11
    cld
    mov (%rsp), %r10
    mov %r11, (%r10)
    add $24, %rsp
    pop %r15
    pop %r14
    pop %r13
    pop %r12
    pop %rbp
    pop %rbx
    ret
.size anvl_test_copy, .-anvl_test_copy
.section .note.GNU-stack,"",@progbits

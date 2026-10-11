# Private SysV fill leaf. VARIANT is fixed by the qualification build, not runtime.
.text
.globl memset
.hidden memset
.type memset,@function
memset:
    mov %rdi, %r8
    # fill-body
    cld
.if VARIANT == 1
    movzbl %sil, %eax
    movabs $0x0101010101010101, %r9
    imul %r9, %rax
    mov %rdx, %rcx
    shr $3, %rcx
    rep stosq
    mov %rdx, %rcx
    and $7, %rcx
    rep stosb
.elseif VARIANT == 2
    cmp $32, %rdx
    ja .Lbulk
    test %rdx, %rdx
    jz .Ldone
    movzbl %sil, %eax
    movabs $0x0101010101010101, %r9
    imul %r9, %rax
    cmp $16, %rdx
    jb .Lless16
    mov %rax, (%rdi)
    mov %rax, 8(%rdi)
    mov %rax, -16(%rdi,%rdx)
    mov %rax, -8(%rdi,%rdx)
    jmp .Ldone
.Lless16:
    cmp $8, %rdx
    jb .Lless8
    mov %rax, (%rdi)
    mov %rax, -8(%rdi,%rdx)
    jmp .Ldone
.Lless8:
    cmp $4, %rdx
    jb .Lless4
    mov %eax, (%rdi)
    mov %eax, -4(%rdi,%rdx)
    jmp .Ldone
.Lless4:
    cmp $2, %rdx
    jb .Lone
    mov %ax, (%rdi)
    mov %ax, -2(%rdi,%rdx)
    jmp .Ldone
.Lone:
    mov %al, (%rdi)
    jmp .Ldone
.Lbulk:
    mov %esi, %eax
    mov %rdx, %rcx
    rep stosb
.else
    mov %esi, %eax
    mov %rdx, %rcx
    rep stosb
.endif
.Ldone:
    # return
    mov %r8, %rax
    ret
.size memset, .-memset
.section .note.GNU-stack,"",@progbits

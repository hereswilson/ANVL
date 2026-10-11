# Compiler-private x86-64 SysV copy leaf; no ambient library.
# No host authority or general pointer API; valid admitted extents required.
.text
.globl memcpy
.hidden memcpy
.type memcpy,@function
memcpy:
    mov %rdi, %rax
    mov %rdx, %rcx
    cld
    rep movsb
    ret
.size memcpy, .-memcpy
.section .note.GNU-stack,"",@progbits

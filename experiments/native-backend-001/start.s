.text
.global _start
.type _start,@function
_start:
    mov (%rsp), %rdi
    lea 8(%rsp), %rsi
    and $-16, %rsp
    call anvl_run
    mov %rax, %rdi
    mov $60, %eax
    syscall
    ud2
.section .note.GNU-stack,"",@progbits

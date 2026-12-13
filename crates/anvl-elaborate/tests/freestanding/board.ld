/* The emulator has more RAM. Bound the image here and reserve 1 KiB
   for the stack. There is no CRT to initialize writable static data. */
ENTRY(reset)
MEMORY {
    image (rx) : ORIGIN = base, LENGTH = 16K
}
stack_top = stack_bottom + 1024;
SECTIONS {
    .data : { INPUT_SECTION_FLAGS(SHF_ALLOC & SHF_WRITE) *(*) } > image
    ASSERT(SIZEOF(.data) == 0, "test firmware requires zero writable static data")
    .text : { reset = .; KEEP(*(.start)) *(.text .text.*) } > image
    .rodata : { *(.rodata .rodata.* .srodata .srodata.*) } > image
    .ARM.exidx : { *(.ARM.exidx*) } > image
}

/* AET-WO-5103: the F405's flash at 0x08000000 and SRAM1 at 0x20000000 (RM0090 Table 1). */
MEMORY { FLASH : ORIGIN = 0x08000000, LENGTH = 1024K RAM : ORIGIN = 0x20000000, LENGTH = 128K }
ENTRY(reset);
SECTIONS {
  .vectors ORIGIN(FLASH) : { LONG(ORIGIN(RAM) + LENGTH(RAM)); KEEP(*(.vectors)) } > FLASH
  .text : { *(.text .text.*) *(.rodata .rodata.*) } > FLASH
  /DISCARD/ : { *(.ARM.exidx .ARM.exidx.*) }
}

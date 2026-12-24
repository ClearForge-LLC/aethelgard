# AET-WO-3310 bench run, 20261224T221456Z

- probe-rs: probe-rs 0.32.0 (the twin's stand-in, bench/aet/twin) (<repo>/bench/aet/twin/probe-rs); chip STM32H753ZITx; flash: download --verify
- DBGMCU_IDC: 0x00000000; FLASH_OPTSR_CUR: 0x0406aaf0; bor.sh: unprogrammed
- kit: no KIT-COMMIT; rows: bf3f802ba9c72088…; settle 0 s

| Row | Register | Address | Mask | Expected | Bench (raw) | Bench & mask | Verdict | Note |
|---|---|---|---|---|---|---|---|---|
| 3304-B2-01 | boot word | `0x20000000` | `0xffffffff` | `0x2100b007` | `0x2100b007` | `0x2100b007` | agree |  |
| 3304-B2-02 | brown-out word (`FLASH_OPTSR_CUR` as read) | `0x20000004` | `0x0000000c` | `0x00000000` | `0x0406aaf0` | `0x00000000` | agree |  |
| 3304-B2-03 | GPIOA.MODER | `0x58020000` | `0x00003c00` | `0x00002800` | `0x00002800` | `0x00002800` | agree |  |
| 3304-B2-04 | GPIOA.AFRL | `0x58020020` | `0x0ff00000` | `0x05500000` | `0x05500000` | `0x05500000` | agree |  |
| 3304-B2-05 | GPIOB.MODER | `0x58020400` | `0x0000fc00` | `0x0000a800` | `0x0000a800` | `0x0000a800` | agree |  |
| 3304-B2-06 | GPIOB.AFRL | `0x58020420` | `0xfff00000` | `0x44500000` | `0x44500000` | `0x44500000` | agree |  |
| 3304-B2-07 | GPIOD.MODER | `0x58020c00` | `0x30000000` | `0x10000000` | `0x10000000` | `0x10000000` | agree |  |
| 3304-B2-08 | RCC.AHB3ENR | `0x580244d4` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-09 | RCC.AHB1ENR | `0x580244d8` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-10 | RCC.AHB2ENR | `0x580244dc` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-11 | RCC.AHB4ENR | `0x580244e0` | `0xffffffff` | `0x0000000b` | `0x0000000b` | `0x0000000b` | agree |  |
| 3304-B2-12 | RCC.APB3ENR | `0x580244e4` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-13 | RCC.APB1LENR | `0x580244e8` | `0xffffffff` | `0x00200000` | `0x00200000` | `0x00200000` | agree |  |
| 3304-B2-14 | RCC.APB1HENR | `0x580244ec` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-15 | RCC.APB2ENR | `0x580244f0` | `0xffffffff` | `0x00001000` | `0x00001000` | `0x00001000` | agree |  |
| 3304-B2-16 | RCC.APB4ENR | `0x580244f4` | `0xffffffff` | `0x00010000` | `0x00010000` | `0x00010000` | agree |  |
| 3304-B2-17 | SysTick.CSR | `0xe000e010` | `0x00010003` | `0x00000000` | `0x00000004` | `0x00000000` | agree |  |
| 3304-B2-18 | NVIC.ISER0 | `0xe000e100` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-19 | NVIC.ISER1 | `0xe000e104` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-20 | NVIC.ISER2 | `0xe000e108` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-21 | NVIC.ISER3 | `0xe000e10c` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-22 | NVIC.ISER4 | `0xe000e110` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-23 | RCC.D1CCIPR (`CKPERSEL` = HSI, left at reset) | `0x5802444c` | `0x30000000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-24 | RCC.D2CCIP1R (`SPI123SEL` = per_ck) | `0x58024450` | `0x00007000` | `0x00004000` | `0x00000000` | `0x00000000` | disagree | differs in 0x00004000 |
| 3304-B2-25 | SPI1.CR1 (idle after the last transfer: `SSI`, `SPE` 0) | `0x40013000` | `0x00001201` | `0x00001000` | `0x00000000` | `0x00000000` | disagree | differs in 0x00001000 |
| 3304-B2-26 | SPI1.CFG1 (`MBR` 4, i.e. /32; `DSIZE` 7, i.e. 8 bits) | `0x40013008` | `0x7000001f` | `0x40000007` | `0x00000007` | `0x00000007` | disagree | differs in 0x40000000 |
| 3304-B2-27 | SPI1.CFG2 (`AFCNTR`, `SSM`, `MASTER`; `CPOL` 0, `CPHA` 0) | `0x4001300c` | `0x87400000` | `0x84400000` | `0x00400000` | `0x00400000` | disagree | differs in 0x84000000 |
| 3304-B2-28 | SPI1.SR (`MODF`, bit 9) | `0x40013014` | `0x00000200` | `0x00000000` | `0x00001002` | `0x00000000` | agree |  |
| 3304-B2-OT | GPIOB.OTYPER (PB6, PB7 open-drain; PB5 push-pull) | `0x58020404` | `0x000000e0` | `0x000000c0` | `0x00000000` | `0x00000000` | disagree | differs in 0x000000c0 |
| 3304-B2-TI | I2C1.TIMINGR (the solved Fast400k word) | `0x40005410` | `0xffffffff` | `0x10c7123c` | `0x00000000` | `0x00000000` | disagree | differs in 0x10c7123c |
| 3304-B2-U7I.S | U7 BMP581 identity: status | `0x20000008` | `0xffffffff` | `0x22020001` | `0x22020000` | `0x22020000` | disagree | differs in 0x00000001 |
| 3304-B2-U7I.V | U7 BMP581 identity: value | `0x2000000c` | `0xffffffff` | `0x00000000` | `0x00000050` | `0x00000050` | disagree | differs in 0x00000050 |
| 3304-B2-U7C.S | U7 configure: status | `0x20000010` | `0xffffffff` | `0x22020001` | `0x22020000` | `0x22020000` | disagree | differs in 0x00000001 |
| 3304-B2-U7C.V | U7 configure: value | `0x20000014` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-U5I.S | U5 ICM identity: status | `0x20000018` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3304-B2-U5I.V | U5 ICM identity: value (silicon not predicted) | `0x2000001c` | `-` | `-` | `0x00000047` | `-` | record | not predicted on silicon; recorded |
| 3304-B2-U5C1.S | U5 configure 1, 2, 3: status, configure 1 | `0x20000020` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3304-B2-U5C1.V | U5 configure 1, 2, 3: value, configure 1 | `0x20000024` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-U5C2.S | U5 configure 1, 2, 3: status, configure 2 | `0x20000028` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3304-B2-U5C2.V | U5 configure 1, 2, 3: value, configure 2 | `0x2000002c` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-U5C3.S | U5 configure 1, 2, 3: status, configure 3 | `0x20000030` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3304-B2-U5C3.V | U5 configure 1, 2, 3: value, configure 3 | `0x20000034` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-U7D.S | U7 data: status | `0x20000038` | `0xffffffff` | `0x22020001` | `0x22020000` | `0x22020000` | disagree | differs in 0x00000001 |
| 3304-B2-U7D.V1 | U7 data: value, word 1 | `0x2000003c` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3304-B2-U7D.V2 | U7 data: value, word 2 | `0x20000040` | `0xffffffff` | `0x00000000` | `0x1940f362` | `0x1940f362` | disagree | differs in 0x1940f362 |
| 3304-B2-U5D.S | U5 data: status | `0x20000044` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3304-B2-U5D.V1 | U5 data: value, word 1 (silicon not predicted) | `0x20000048` | `-` | `-` | `0x00000000` | `-` | record | not predicted on silicon; recorded |
| 3304-B2-U5D.V2 | U5 data: value, word 2 (silicon not predicted) | `0x2000004c` | `-` | `-` | `0x00000000` | `-` | record | not predicted on silicon; recorded |
| 3304-B1-IDC | DBGMCU_IDC (3302 read 0x20036450, rev V) | `0x5c001000` | `-` | `-` | `0x00000000` | `-` | record | not predicted on silicon; recorded |
| REF-001 | SCB.CPACR (CP10) | `0xe000ed88` | `0x00300000` | `0x00300000` | `0x00f00000` | `0x00300000` | agree |  |
| REF-002 | SCB.CPACR (CP11) | `0xe000ed88` | `0x00c00000` | `0x00c00000` | `0x00f00000` | `0x00c00000` | agree |  |
| REF-003 | RCC.CR (HSIKERON) | `0x58024400` | `0x00000002` | `0x00000000` | `0x00000025` | `0x00000000` | agree |  |
| REF-004 | RCC.CR (CSIKERON) | `0x58024400` | `0x00000200` | `0x00000000` | `0x00000025` | `0x00000000` | agree |  |
| REF-005 | RCC.CR (HSEBYP) | `0x58024400` | `0x00040000` | `0x00000000` | `0x00000025` | `0x00000000` | agree |  |
| REF-006 | RCC.CR (CSSHSEON) | `0x58024400` | `0x00080000` | `0x00000000` | `0x00000025` | `0x00000000` | agree |  |
| REF-007 | GPIOA.OTYPER (OT0) | `0x58020004` | `0x00000001` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-008 | GPIOA.OTYPER (OT1) | `0x58020004` | `0x00000002` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-009 | GPIOA.OTYPER (OT2) | `0x58020004` | `0x00000004` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-010 | GPIOA.OTYPER (OT3) | `0x58020004` | `0x00000008` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-011 | GPIOA.OTYPER (OT4) | `0x58020004` | `0x00000010` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-012 | GPIOA.OTYPER (OT5) | `0x58020004` | `0x00000020` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-013 | GPIOA.OTYPER (OT6) | `0x58020004` | `0x00000040` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-014 | GPIOA.OTYPER (OT7) | `0x58020004` | `0x00000080` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-015 | GPIOA.OTYPER (OT8) | `0x58020004` | `0x00000100` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-016 | GPIOA.OTYPER (OT9) | `0x58020004` | `0x00000200` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-017 | GPIOA.OTYPER (OT10) | `0x58020004` | `0x00000400` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-018 | GPIOA.OTYPER (OT11) | `0x58020004` | `0x00000800` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-019 | GPIOA.OTYPER (OT12) | `0x58020004` | `0x00001000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-020 | GPIOA.OTYPER (OT13) | `0x58020004` | `0x00002000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-021 | GPIOA.OTYPER (OT14) | `0x58020004` | `0x00004000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-022 | GPIOA.OTYPER (OT15) | `0x58020004` | `0x00008000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-023 | GPIOA.PUPDR (PUPD0) | `0x5802000c` | `0x00000003` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-024 | GPIOA.PUPDR (PUPD1) | `0x5802000c` | `0x0000000c` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-025 | GPIOA.PUPDR (PUPD2) | `0x5802000c` | `0x00000030` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-026 | GPIOA.PUPDR (PUPD3) | `0x5802000c` | `0x000000c0` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-027 | GPIOA.PUPDR (PUPD4) | `0x5802000c` | `0x00000300` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-028 | GPIOA.PUPDR (PUPD5) | `0x5802000c` | `0x00000c00` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-029 | GPIOA.PUPDR (PUPD6) | `0x5802000c` | `0x00003000` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-030 | GPIOA.PUPDR (PUPD7) | `0x5802000c` | `0x0000c000` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-031 | GPIOA.PUPDR (PUPD8) | `0x5802000c` | `0x00030000` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-032 | GPIOA.PUPDR (PUPD9) | `0x5802000c` | `0x000c0000` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-033 | GPIOA.PUPDR (PUPD10) | `0x5802000c` | `0x00300000` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-034 | GPIOA.PUPDR (PUPD11) | `0x5802000c` | `0x00c00000` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-035 | GPIOA.PUPDR (PUPD12) | `0x5802000c` | `0x03000000` | `0x00000000` | `0x64000000` | `0x00000000` | agree |  |
| REF-036 | GPIOA.PUPDR (PUPD13) | `0x5802000c` | `0x0c000000` | `0x04000000` | `0x64000000` | `0x04000000` | agree |  |
| REF-037 | GPIOA.PUPDR (PUPD14) | `0x5802000c` | `0x30000000` | `0x20000000` | `0x64000000` | `0x20000000` | agree |  |
| REF-038 | GPIOA.PUPDR (PUPD15) | `0x5802000c` | `0xc0000000` | `0x40000000` | `0x64000000` | `0x40000000` | agree |  |
| REF-039 | GPIOB.OTYPER (OT0) | `0x58020404` | `0x00000001` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-040 | GPIOB.OTYPER (OT1) | `0x58020404` | `0x00000002` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-041 | GPIOB.OTYPER (OT2) | `0x58020404` | `0x00000004` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-042 | GPIOB.OTYPER (OT3) | `0x58020404` | `0x00000008` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-043 | GPIOB.OTYPER (OT4) | `0x58020404` | `0x00000010` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-044 | GPIOB.OTYPER (OT5) | `0x58020404` | `0x00000020` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-045 | GPIOB.OTYPER (OT6) | `0x58020404` | `0x00000040` | `0x00000040` | `0x00000000` | `0x00000000` | disagree | differs in 0x00000040 |
| REF-046 | GPIOB.OTYPER (OT7) | `0x58020404` | `0x00000080` | `0x00000080` | `0x00000000` | `0x00000000` | disagree | differs in 0x00000080 |
| REF-047 | GPIOB.OTYPER (OT8) | `0x58020404` | `0x00000100` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-048 | GPIOB.OTYPER (OT9) | `0x58020404` | `0x00000200` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-049 | GPIOB.OTYPER (OT10) | `0x58020404` | `0x00000400` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-050 | GPIOB.OTYPER (OT11) | `0x58020404` | `0x00000800` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-051 | GPIOB.OTYPER (OT12) | `0x58020404` | `0x00001000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-052 | GPIOB.OTYPER (OT13) | `0x58020404` | `0x00002000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-053 | GPIOB.OTYPER (OT14) | `0x58020404` | `0x00004000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-054 | GPIOB.OTYPER (OT15) | `0x58020404` | `0x00008000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-055 | GPIOB.PUPDR (PUPD0) | `0x5802040c` | `0x00000003` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-056 | GPIOB.PUPDR (PUPD1) | `0x5802040c` | `0x0000000c` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-057 | GPIOB.PUPDR (PUPD2) | `0x5802040c` | `0x00000030` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-058 | GPIOB.PUPDR (PUPD3) | `0x5802040c` | `0x000000c0` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-059 | GPIOB.PUPDR (PUPD4) | `0x5802040c` | `0x00000300` | `0x00000100` | `0x00000100` | `0x00000100` | agree |  |
| REF-060 | GPIOB.PUPDR (PUPD5) | `0x5802040c` | `0x00000c00` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-061 | GPIOB.PUPDR (PUPD6) | `0x5802040c` | `0x00003000` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-062 | GPIOB.PUPDR (PUPD7) | `0x5802040c` | `0x0000c000` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-063 | GPIOB.PUPDR (PUPD8) | `0x5802040c` | `0x00030000` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-064 | GPIOB.PUPDR (PUPD9) | `0x5802040c` | `0x000c0000` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-065 | GPIOB.PUPDR (PUPD10) | `0x5802040c` | `0x00300000` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-066 | GPIOB.PUPDR (PUPD11) | `0x5802040c` | `0x00c00000` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-067 | GPIOB.PUPDR (PUPD12) | `0x5802040c` | `0x03000000` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-068 | GPIOB.PUPDR (PUPD13) | `0x5802040c` | `0x0c000000` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-069 | GPIOB.PUPDR (PUPD14) | `0x5802040c` | `0x30000000` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-070 | GPIOB.PUPDR (PUPD15) | `0x5802040c` | `0xc0000000` | `0x00000000` | `0x00000100` | `0x00000000` | agree |  |
| REF-071 | GPIOA.OSPEEDR (OSPEED0) | `0x58020008` | `0x00000003` | `0x00000000` | `0x00004400` | `0x00000000` | agree |  |
| REF-072 | GPIOA.OSPEEDR (OSPEED5) | `0x58020008` | `0x00000c00` | `0x00000400` | `0x00004400` | `0x00000400` | agree |  |
| REF-073 | GPIOA.OSPEEDR (OSPEED6) | `0x58020008` | `0x00003000` | `0x00000000` | `0x00004400` | `0x00000000` | agree |  |
| REF-074 | GPIOA.OSPEEDR (OSPEED7) | `0x58020008` | `0x0000c000` | `0x00004000` | `0x00004400` | `0x00004000` | agree |  |
| REF-075 | GPIOA.OSPEEDR (OSPEED9) | `0x58020008` | `0x000c0000` | `0x00000000` | `0x00004400` | `0x00000000` | agree |  |
| REF-076 | GPIOA.OSPEEDR (OSPEED10) | `0x58020008` | `0x00300000` | `0x00000000` | `0x00004400` | `0x00000000` | agree |  |
| REF-077 | GPIOA.MODER (MODER0) | `0x58020000` | `0x00000003` | `0x00000001` | `0x0028a801` | `0x00000001` | agree |  |
| REF-078 | GPIOA.MODER (MODER5) | `0x58020000` | `0x00000c00` | `0x00000800` | `0x0028a801` | `0x00000800` | agree |  |
| REF-079 | GPIOA.MODER (MODER6) | `0x58020000` | `0x00003000` | `0x00002000` | `0x0028a801` | `0x00002000` | agree |  |
| REF-080 | GPIOA.MODER (MODER7) | `0x58020000` | `0x0000c000` | `0x00008000` | `0x0028a801` | `0x00008000` | agree |  |
| REF-081 | GPIOA.MODER (MODER9) | `0x58020000` | `0x000c0000` | `0x00080000` | `0x0028a801` | `0x00080000` | agree |  |
| REF-082 | GPIOA.MODER (MODER10) | `0x58020000` | `0x00300000` | `0x00200000` | `0x0028a801` | `0x00200000` | agree |  |
| REF-083 | GPIOA.AFRH (AFSEL9) | `0x58020024` | `0x000000f0` | `0x00000070` | `0x00000770` | `0x00000070` | agree |  |
| REF-084 | GPIOA.AFRH (AFSEL10) | `0x58020024` | `0x00000f00` | `0x00000700` | `0x00000770` | `0x00000700` | agree |  |
| REF-085 | GPIOA.AFRL (AFSEL5) | `0x58020020` | `0x00f00000` | `0x00500000` | `0x55500000` | `0x00500000` | agree |  |
| REF-086 | GPIOA.AFRL (AFSEL6) | `0x58020020` | `0x0f000000` | `0x05000000` | `0x55500000` | `0x05000000` | agree |  |
| REF-087 | GPIOA.AFRL (AFSEL7) | `0x58020020` | `0xf0000000` | `0x50000000` | `0x55500000` | `0x50000000` | agree |  |
| REF-088 | GPIOB.OSPEEDR (OSPEED6) | `0x58020408` | `0x00003000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-089 | GPIOB.OSPEEDR (OSPEED7) | `0x58020408` | `0x0000c000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-090 | GPIOB.AFRL (AFSEL6) | `0x58020420` | `0x0f000000` | `0x04000000` | `0x44000000` | `0x04000000` | agree |  |
| REF-091 | GPIOB.AFRL (AFSEL7) | `0x58020420` | `0xf0000000` | `0x40000000` | `0x44000000` | `0x40000000` | agree |  |
| REF-092 | GPIOB.MODER (MODER6) | `0x58020400` | `0x00003000` | `0x00002000` | `0x0000a000` | `0x00002000` | agree |  |
| REF-093 | GPIOB.MODER (MODER7) | `0x58020400` | `0x0000c000` | `0x00008000` | `0x0000a000` | `0x00008000` | agree |  |
| REF-094 | I2C1.CR1 (PE) | `0x40005400` | `0x00000001` | `0x00000001` | `0x00000001` | `0x00000001` | agree |  |
| REF-095 | I2C1.CR2 (ADD10) | `0x40005404` | `0x00000800` | `0x00000000` | `0x00010090` | `0x00000000` | agree |  |
| REF-096 | I2C1.CR2 (HEAD10R) | `0x40005404` | `0x00001000` | `0x00000000` | `0x00010090` | `0x00000000` | agree |  |
| REF-097 | I2C1.CR2 (STOP) | `0x40005404` | `0x00004000` | `0x00000000` | `0x00010090` | `0x00000000` | agree |  |
| REF-098 | I2C1.CR2 (NACK) | `0x40005404` | `0x00008000` | `0x00000000` | `0x00010090` | `0x00000000` | agree |  |
| REF-099 | I2C1.CR2 (RELOAD) | `0x40005404` | `0x01000000` | `0x00000000` | `0x00010090` | `0x00000000` | agree |  |
| REF-100 | I2C1.CR2 (PECBYTE) | `0x40005404` | `0x04000000` | `0x00000000` | `0x00010090` | `0x00000000` | agree |  |
| REF-101 | SPI1.CR2 (TSER) | `0x40013004` | `0xffff0000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-102 | USART1.CR2 (SLVEN) | `0x40011004` | `0x00000001` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-103 | USART1.CR2 (DIS_NSS) | `0x40011004` | `0x00000008` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-104 | USART1.CR2 (ADDM7) | `0x40011004` | `0x00000010` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-105 | USART1.CR2 (LBDL) | `0x40011004` | `0x00000020` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-106 | USART1.CR2 (LBDIE) | `0x40011004` | `0x00000040` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-107 | USART1.CR2 (LBCL) | `0x40011004` | `0x00000100` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-108 | USART1.CR2 (CPHA) | `0x40011004` | `0x00000200` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-109 | USART1.CR2 (CPOL) | `0x40011004` | `0x00000400` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-110 | USART1.CR2 (CLKEN) | `0x40011004` | `0x00000800` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-111 | USART1.CR2 (STOP) | `0x40011004` | `0x00003000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-112 | USART1.CR2 (LINEN) | `0x40011004` | `0x00004000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-113 | USART1.CR2 (SWAP) | `0x40011004` | `0x00008000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-114 | USART1.CR2 (RXINV) | `0x40011004` | `0x00010000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-115 | USART1.CR2 (TXINV) | `0x40011004` | `0x00020000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-116 | USART1.CR2 (DATAINV) | `0x40011004` | `0x00040000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-117 | USART1.CR2 (MSBFIRST) | `0x40011004` | `0x00080000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-118 | USART1.CR2 (ABREN) | `0x40011004` | `0x00100000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-119 | USART1.CR2 (ABRMODE) | `0x40011004` | `0x00600000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-120 | USART1.CR2 (RTOEN) | `0x40011004` | `0x00800000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-121 | USART1.CR2 (ADD) | `0x40011004` | `0xff000000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-122 | USART1.CR1 (UESM) | `0x40011000` | `0x00000002` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-123 | USART1.CR1 (IDLEIE) | `0x40011000` | `0x00000010` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-124 | USART1.CR1 (RXNEIE_RXFNEIE) | `0x40011000` | `0x00000020` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-125 | USART1.CR1 (TCIE) | `0x40011000` | `0x00000040` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-126 | USART1.CR1 (TXEIE_TXFNFIE) | `0x40011000` | `0x00000080` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-127 | USART1.CR1 (PEIE) | `0x40011000` | `0x00000100` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-128 | USART1.CR1 (PS) | `0x40011000` | `0x00000200` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-129 | USART1.CR1 (PCE) | `0x40011000` | `0x00000400` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-130 | USART1.CR1 (WAKE) | `0x40011000` | `0x00000800` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-131 | USART1.CR1 (M0) | `0x40011000` | `0x00001000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-132 | USART1.CR1 (MME) | `0x40011000` | `0x00002000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-133 | USART1.CR1 (CMIE) | `0x40011000` | `0x00004000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-134 | USART1.CR1 (OVER8) | `0x40011000` | `0x00008000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-135 | USART1.CR1 (DEDT) | `0x40011000` | `0x001f0000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-136 | USART1.CR1 (DEAT) | `0x40011000` | `0x03e00000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-137 | USART1.CR1 (RTOIE) | `0x40011000` | `0x04000000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-138 | USART1.CR1 (EOBIE) | `0x40011000` | `0x08000000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-139 | USART1.CR1 (M1) | `0x40011000` | `0x10000000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-140 | USART1.CR1 (FIFOEN) | `0x40011000` | `0x20000000` | `0x20000000` | `0x0000000d` | `0x00000000` | disagree | differs in 0x20000000 |
| REF-141 | USART1.CR1 (TXFEIE) | `0x40011000` | `0x40000000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-142 | USART1.CR1 (RXFFIE) | `0x40011000` | `0x80000000` | `0x00000000` | `0x0000000d` | `0x00000000` | agree |  |
| REF-143 | PWR.CSR1 (ACTVOSRDY) | `0x58024804` | `0x00002000` | `0x00002000` | `0x0000a000` | `0x00002000` | agree |  |
| REF-144 | RCC.CR (PLL1RDY) | `0x58024400` | `0x02000000` | `0x00000000` | `0x00000025` | `0x00000000` | agree |  |
| REF-145 | FLASH.ACR (LATENCY) | `0x52002000` | `0x0000000f` | `0x00000007` | `0x00000037` | `0x00000007` | agree |  |
| REF-146 | FLASH.ACR (WRHIGHFREQ) | `0x52002000` | `0x00000030` | `0x00000030` | `0x00000037` | `0x00000030` | agree |  |
| REF-147 | RCC.D1CCIPR (CKPERSEL) | `0x5802444c` | `0x30000000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-148 | RCC.D2CCIP2R (USART16SEL) | `0x58024454` | `0x00000038` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-149 | RCC.D2CCIP2R (USART28SEL) | `0x58024454` | `0x00000007` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-150 | RCC.D2CCIP2R (I2C123SEL) | `0x58024454` | `0x00003000` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| REF-151 | RCC.CR (D2CKRDY) | `0x58024400` | `0x00008000` | `0x00008000` | `0x00000025` | `0x00000000` | disagree | differs in 0x00008000 |
| REF-152 | FLASH.OPTSR_CUR (BOR_LEV) | `0x5200201c` | `0x0000000c` | `0x0000000c` | `0x0406aafc` | `0x0000000c` | unclear | not judged: needs BOR_LEV programmed by bor.sh first |
| REF-153 | SPI1.SR (MODF) | `0x40013014` | `0x00000200` | `0x00000000` | `0x00001002` | `0x00000000` | agree |  |
| 3310-T-U5I.S | U5 ICM identity: status | `0x20000018` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3310-T-U5I.V | U5 ICM identity: value (silicon not predicted) | `0x2000001c` | `-` | `-` | `0x00000047` | `-` | record | not predicted on silicon; recorded |
| 3310-T-U5C1.S | U5 configure 1: status | `0x20000020` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3310-T-U5C1.V | U5 configure 1: value | `0x20000024` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3310-T-U5C2.S | U5 configure 2: status | `0x20000028` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3310-T-U5C2.V | U5 configure 2: value | `0x2000002c` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3310-T-U5C3.S | U5 configure 3: status | `0x20000030` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3310-T-U5C3.V | U5 configure 3: value | `0x20000034` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3310-T-U5D.S | U5 data: status | `0x20000044` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3310-T-U5D.V1 | U5 data: value, word 1 (silicon not predicted) | `0x20000048` | `-` | `-` | `0x00000000` | `-` | record | not predicted on silicon; recorded |
| 3310-T-U5D.V2 | U5 data: value, word 2 (silicon not predicted) | `0x2000004c` | `-` | `-` | `0x00000000` | `-` | record | not predicted on silicon; recorded |
| 3310-T-SR | SPI1.SR (TXTF, bit 4) at halt | `0x40013014` | `0x00000010` | `0x00000000` | `0x00001002` | `0x00000000` | agree |  |
| 3310-C-U5I.S | U5 ICM identity: status | `0x20000018` | `0xffffffff` | `0x22020000` | `0x22020000` | `0x22020000` | agree |  |
| 3310-C-U5I.V | U5 ICM identity: value (silicon not predicted) | `0x2000001c` | `-` | `-` | `0x00000047` | `-` | record | not predicted on silicon; recorded |
| 3310-C-U5C1.S | U5 configure 1: status | `0x20000020` | `0xffffffff` | `0x22020005` | `0x22020000` | `0x22020000` | disagree | differs in 0x00000005 |
| 3310-C-U5C1.V | U5 configure 1: value | `0x20000024` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3310-C-U5C2.S | U5 configure 2: status | `0x20000028` | `0xffffffff` | `0x22020005` | `0x22020000` | `0x22020000` | disagree | differs in 0x00000005 |
| 3310-C-U5C2.V | U5 configure 2: value | `0x2000002c` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3310-C-U5C3.S | U5 configure 3: status | `0x20000030` | `0xffffffff` | `0x22020005` | `0x22020000` | `0x22020000` | disagree | differs in 0x00000005 |
| 3310-C-U5C3.V | U5 configure 3: value | `0x20000034` | `0xffffffff` | `0x00000000` | `0x00000000` | `0x00000000` | agree |  |
| 3310-C-U5D.S | U5 data: status | `0x20000044` | `0xffffffff` | `0x22020005` | `0x22020000` | `0x22020000` | disagree | differs in 0x00000005 |
| 3310-C-U5D.V1 | U5 data: value, word 1 (silicon not predicted) | `0x20000048` | `-` | `-` | `0x00000000` | `-` | record | not predicted on silicon; recorded |
| 3310-C-U5D.V2 | U5 data: value, word 2 (silicon not predicted) | `0x2000004c` | `-` | `-` | `0x00000000` | `-` | record | not predicted on silicon; recorded |
| 3310-C-SR | SPI1.SR (TXTF, bit 4) at halt | `0x40013014` | `0x00000010` | `0x00000010` | `0x00001002` | `0x00000000` | disagree | differs in 0x00000010 |

Results: <selftest>/all/kit/results-20261224T221456Z.md

| Register (`FIELD`) | Address | Mask | Expected | Read | Why the twin cannot tell | Bench (raw) | Bench & mask | Agree? |
|---|---|---|---|---|---|---|---|---|
| SCB.CPACR (`CP10`) | `0xe000ed88` | `0x00300000` | `0x00300000` | `probe-rs read --chip STM32H753ZITx b32 0xe000ed88 1` | no independent rule judges it, and the model does not react | | | |
| SCB.CPACR (`CP11`) | `0xe000ed88` | `0x00c00000` | `0x00c00000` | `probe-rs read --chip STM32H753ZITx b32 0xe000ed88 1` | no independent rule judges it, and the model does not react | | | |
| RCC.CR (`HSIKERON`) | `0x58024400` | `0x00000002` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58024400 1` | the model stores or acts on none of it | | | |
| RCC.CR (`CSIKERON`) | `0x58024400` | `0x00000200` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58024400 1` | the model stores or acts on none of it | | | |
| RCC.CR (`HSEBYP`) | `0x58024400` | `0x00040000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58024400 1` | the model stores or acts on none of it | | | |
| RCC.CR (`CSSHSEON`) | `0x58024400` | `0x00080000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58024400 1` | no model: the twin presents the declared value | | | |
| RCC.APB1LENR (`I2C2EN`) | `0x580244e8` | `0x00400000` | `0x00400000` | `probe-rs read --chip STM32H753ZITx b32 0x580244e8 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.OTYPER (`OT0`) | `0x58020004` | `0x00000001` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT1`) | `0x58020004` | `0x00000002` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT2`) | `0x58020004` | `0x00000004` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT3`) | `0x58020004` | `0x00000008` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT4`) | `0x58020004` | `0x00000010` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT5`) | `0x58020004` | `0x00000020` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT6`) | `0x58020004` | `0x00000040` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT7`) | `0x58020004` | `0x00000080` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT8`) | `0x58020004` | `0x00000100` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT9`) | `0x58020004` | `0x00000200` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT10`) | `0x58020004` | `0x00000400` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT11`) | `0x58020004` | `0x00000800` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT12`) | `0x58020004` | `0x00001000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT13`) | `0x58020004` | `0x00002000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT14`) | `0x58020004` | `0x00004000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.OTYPER (`OT15`) | `0x58020004` | `0x00008000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020004 1` | the model stores or acts on none of it | | | |
| GPIOA.PUPDR (`PUPD0`) | `0x5802000c` | `0x00000003` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD1`) | `0x5802000c` | `0x0000000c` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD2`) | `0x5802000c` | `0x00000030` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD3`) | `0x5802000c` | `0x000000c0` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD4`) | `0x5802000c` | `0x00000300` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD5`) | `0x5802000c` | `0x00000c00` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD6`) | `0x5802000c` | `0x00003000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD7`) | `0x5802000c` | `0x0000c000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD8`) | `0x5802000c` | `0x00030000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD9`) | `0x5802000c` | `0x000c0000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD10`) | `0x5802000c` | `0x00300000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD11`) | `0x5802000c` | `0x00c00000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD12`) | `0x5802000c` | `0x03000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD13`) | `0x5802000c` | `0x0c000000` | `0x04000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD14`) | `0x5802000c` | `0x30000000` | `0x20000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.PUPDR (`PUPD15`) | `0x5802000c` | `0xc0000000` | `0x40000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802000c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.OTYPER (`OT0`) | `0x58020404` | `0x00000001` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT1`) | `0x58020404` | `0x00000002` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT2`) | `0x58020404` | `0x00000004` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT3`) | `0x58020404` | `0x00000008` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT4`) | `0x58020404` | `0x00000010` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT5`) | `0x58020404` | `0x00000020` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT6`) | `0x58020404` | `0x00000040` | `0x00000040` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT7`) | `0x58020404` | `0x00000080` | `0x00000080` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT8`) | `0x58020404` | `0x00000100` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT9`) | `0x58020404` | `0x00000200` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT10`) | `0x58020404` | `0x00000400` | `0x00000400` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT11`) | `0x58020404` | `0x00000800` | `0x00000800` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT12`) | `0x58020404` | `0x00001000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT13`) | `0x58020404` | `0x00002000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT14`) | `0x58020404` | `0x00004000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.OTYPER (`OT15`) | `0x58020404` | `0x00008000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020404 1` | the model stores or acts on none of it | | | |
| GPIOB.PUPDR (`PUPD0`) | `0x5802040c` | `0x00000003` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD1`) | `0x5802040c` | `0x0000000c` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD2`) | `0x5802040c` | `0x00000030` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD3`) | `0x5802040c` | `0x000000c0` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD4`) | `0x5802040c` | `0x00000300` | `0x00000100` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD5`) | `0x5802040c` | `0x00000c00` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD6`) | `0x5802040c` | `0x00003000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD7`) | `0x5802040c` | `0x0000c000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD8`) | `0x5802040c` | `0x00030000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD9`) | `0x5802040c` | `0x000c0000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD10`) | `0x5802040c` | `0x00300000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD11`) | `0x5802040c` | `0x00c00000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD12`) | `0x5802040c` | `0x03000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD13`) | `0x5802040c` | `0x0c000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD14`) | `0x5802040c` | `0x30000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.PUPDR (`PUPD15`) | `0x5802040c` | `0xc0000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802040c 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.OSPEEDR (`OSPEED0`) | `0x58020008` | `0x00000003` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020008 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.OSPEEDR (`OSPEED5`) | `0x58020008` | `0x00000c00` | `0x00000400` | `probe-rs read --chip STM32H753ZITx b32 0x58020008 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.OSPEEDR (`OSPEED6`) | `0x58020008` | `0x00003000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020008 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.OSPEEDR (`OSPEED7`) | `0x58020008` | `0x0000c000` | `0x00004000` | `probe-rs read --chip STM32H753ZITx b32 0x58020008 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.OSPEEDR (`OSPEED9`) | `0x58020008` | `0x000c0000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020008 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.OSPEEDR (`OSPEED10`) | `0x58020008` | `0x00300000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020008 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.MODER (`MODER0`) | `0x58020000` | `0x00000003` | `0x00000001` | `probe-rs read --chip STM32H753ZITx b32 0x58020000 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.MODER (`MODER5`) | `0x58020000` | `0x00000c00` | `0x00000800` | `probe-rs read --chip STM32H753ZITx b32 0x58020000 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.MODER (`MODER6`) | `0x58020000` | `0x00003000` | `0x00002000` | `probe-rs read --chip STM32H753ZITx b32 0x58020000 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.MODER (`MODER7`) | `0x58020000` | `0x0000c000` | `0x00008000` | `probe-rs read --chip STM32H753ZITx b32 0x58020000 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.MODER (`MODER9`) | `0x58020000` | `0x000c0000` | `0x00080000` | `probe-rs read --chip STM32H753ZITx b32 0x58020000 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.MODER (`MODER10`) | `0x58020000` | `0x00300000` | `0x00200000` | `probe-rs read --chip STM32H753ZITx b32 0x58020000 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.AFRH (`AFSEL9`) | `0x58020024` | `0x000000f0` | `0x00000070` | `probe-rs read --chip STM32H753ZITx b32 0x58020024 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.AFRH (`AFSEL10`) | `0x58020024` | `0x00000f00` | `0x00000700` | `probe-rs read --chip STM32H753ZITx b32 0x58020024 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.AFRL (`AFSEL5`) | `0x58020020` | `0x00f00000` | `0x00500000` | `probe-rs read --chip STM32H753ZITx b32 0x58020020 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.AFRL (`AFSEL6`) | `0x58020020` | `0x0f000000` | `0x05000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020020 1` | no independent rule judges it, and the model does not react | | | |
| GPIOA.AFRL (`AFSEL7`) | `0x58020020` | `0xf0000000` | `0x50000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020020 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.OSPEEDR (`OSPEED6`) | `0x58020408` | `0x00003000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020408 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.OSPEEDR (`OSPEED7`) | `0x58020408` | `0x0000c000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020408 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.OSPEEDR (`OSPEED10`) | `0x58020408` | `0x00300000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020408 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.OSPEEDR (`OSPEED11`) | `0x58020408` | `0x00c00000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020408 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.AFRH (`AFSEL10`) | `0x58020424` | `0x00000f00` | `0x00000400` | `probe-rs read --chip STM32H753ZITx b32 0x58020424 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.AFRH (`AFSEL11`) | `0x58020424` | `0x0000f000` | `0x00004000` | `probe-rs read --chip STM32H753ZITx b32 0x58020424 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.MODER (`MODER6`) | `0x58020400` | `0x00003000` | `0x00002000` | `probe-rs read --chip STM32H753ZITx b32 0x58020400 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.MODER (`MODER7`) | `0x58020400` | `0x0000c000` | `0x00008000` | `probe-rs read --chip STM32H753ZITx b32 0x58020400 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.MODER (`MODER10`) | `0x58020400` | `0x00300000` | `0x00200000` | `probe-rs read --chip STM32H753ZITx b32 0x58020400 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.MODER (`MODER11`) | `0x58020400` | `0x00c00000` | `0x00800000` | `probe-rs read --chip STM32H753ZITx b32 0x58020400 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.AFRL (`AFSEL6`) | `0x58020420` | `0x0f000000` | `0x04000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020420 1` | no independent rule judges it, and the model does not react | | | |
| GPIOB.AFRL (`AFSEL7`) | `0x58020420` | `0xf0000000` | `0x40000000` | `probe-rs read --chip STM32H753ZITx b32 0x58020420 1` | no independent rule judges it, and the model does not react | | | |
| I2C1.CR1 (`PE`) | `0x40005400` | `0x00000001` | `0x00000001` | `probe-rs read --chip STM32H753ZITx b32 0x40005400 1` | no independent rule judges it, and the model does not react | | | |
| I2C1.CR2 (`ADD10`) | `0x40005404` | `0x00000800` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005404 1` | no independent rule judges it, and the model does not react | | | |
| I2C1.CR2 (`HEAD10R`) | `0x40005404` | `0x00001000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005404 1` | no independent rule judges it, and the model does not react | | | |
| I2C1.CR2 (`STOP`) | `0x40005404` | `0x00004000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005404 1` | no independent rule judges it, and the model does not react | | | |
| I2C1.CR2 (`NACK`) | `0x40005404` | `0x00008000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005404 1` | no independent rule judges it, and the model does not react | | | |
| I2C1.CR2 (`RELOAD`) | `0x40005404` | `0x01000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005404 1` | no independent rule judges it, and the model does not react | | | |
| I2C1.CR2 (`PECBYTE`) | `0x40005404` | `0x04000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005404 1` | no independent rule judges it, and the model does not react | | | |
| I2C2.CR1 (`PE`) | `0x40005800` | `0x00000001` | `0x00000001` | `probe-rs read --chip STM32H753ZITx b32 0x40005800 1` | no independent rule judges it, and the model does not react | | | |
| I2C2.CR2 (`ADD10`) | `0x40005804` | `0x00000800` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005804 1` | no independent rule judges it, and the model does not react | | | |
| I2C2.CR2 (`HEAD10R`) | `0x40005804` | `0x00001000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005804 1` | no independent rule judges it, and the model does not react | | | |
| I2C2.CR2 (`STOP`) | `0x40005804` | `0x00004000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005804 1` | no independent rule judges it, and the model does not react | | | |
| I2C2.CR2 (`NACK`) | `0x40005804` | `0x00008000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005804 1` | no independent rule judges it, and the model does not react | | | |
| I2C2.CR2 (`RELOAD`) | `0x40005804` | `0x01000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005804 1` | no independent rule judges it, and the model does not react | | | |
| I2C2.CR2 (`PECBYTE`) | `0x40005804` | `0x04000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40005804 1` | no independent rule judges it, and the model does not react | | | |
| SPI1.CR2 (`TSER`) | `0x40013004` | `0xffff0000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40013004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`SLVEN`) | `0x40011004` | `0x00000001` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`DIS_NSS`) | `0x40011004` | `0x00000008` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`ADDM7`) | `0x40011004` | `0x00000010` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`LBDL`) | `0x40011004` | `0x00000020` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`LBDIE`) | `0x40011004` | `0x00000040` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`LBCL`) | `0x40011004` | `0x00000100` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`CPHA`) | `0x40011004` | `0x00000200` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`CPOL`) | `0x40011004` | `0x00000400` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`CLKEN`) | `0x40011004` | `0x00000800` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`STOP`) | `0x40011004` | `0x00003000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | no independent rule judges it, and the model does not react | | | |
| USART1.CR2 (`LINEN`) | `0x40011004` | `0x00004000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`SWAP`) | `0x40011004` | `0x00008000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`RXINV`) | `0x40011004` | `0x00010000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`TXINV`) | `0x40011004` | `0x00020000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`DATAINV`) | `0x40011004` | `0x00040000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`MSBFIRST`) | `0x40011004` | `0x00080000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`ABREN`) | `0x40011004` | `0x00100000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`ABRMODE`) | `0x40011004` | `0x00600000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`RTOEN`) | `0x40011004` | `0x00800000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR2 (`ADD`) | `0x40011004` | `0xff000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011004 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`UESM`) | `0x40011000` | `0x00000002` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`IDLEIE`) | `0x40011000` | `0x00000010` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`RXNEIE_RXFNEIE`) | `0x40011000` | `0x00000020` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | no independent rule judges it, and the model does not react | | | |
| USART1.CR1 (`TCIE`) | `0x40011000` | `0x00000040` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | no independent rule judges it, and the model does not react | | | |
| USART1.CR1 (`TXEIE_TXFNFIE`) | `0x40011000` | `0x00000080` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | no independent rule judges it, and the model does not react | | | |
| USART1.CR1 (`PEIE`) | `0x40011000` | `0x00000100` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | no independent rule judges it, and the model does not react | | | |
| USART1.CR1 (`PS`) | `0x40011000` | `0x00000200` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | no independent rule judges it, and the model does not react | | | |
| USART1.CR1 (`PCE`) | `0x40011000` | `0x00000400` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | no independent rule judges it, and the model does not react | | | |
| USART1.CR1 (`WAKE`) | `0x40011000` | `0x00000800` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`M0`) | `0x40011000` | `0x00001000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`MME`) | `0x40011000` | `0x00002000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`CMIE`) | `0x40011000` | `0x00004000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`OVER8`) | `0x40011000` | `0x00008000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | no independent rule judges it, and the model does not react | | | |
| USART1.CR1 (`DEDT`) | `0x40011000` | `0x001f0000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`DEAT`) | `0x40011000` | `0x03e00000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`RTOIE`) | `0x40011000` | `0x04000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | no independent rule judges it, and the model does not react | | | |
| USART1.CR1 (`EOBIE`) | `0x40011000` | `0x08000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`M1`) | `0x40011000` | `0x10000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`FIFOEN`) | `0x40011000` | `0x20000000` | `0x20000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`TXFEIE`) | `0x40011000` | `0x40000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| USART1.CR1 (`RXFFIE`) | `0x40011000` | `0x80000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40011000 1` | the model stores or acts on none of it | | | |
| PWR.CSR1 (`ACTVOSRDY`) | `0x58024804` | `0x00002000` | `0x00002000` | `probe-rs read --chip STM32H753ZITx b32 0x58024804 1` | no model: the twin presents the declared value | | | |
| RCC.CR (`PLL1RDY`) | `0x58024400` | `0x02000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58024400 1` | no model: the twin presents the declared value | | | |
| FLASH.ACR (`LATENCY`) | `0x52002000` | `0x0000000f` | `0x00000007` | `probe-rs read --chip STM32H753ZITx b32 0x52002000 1` | no model: the twin presents the declared value | | | |
| FLASH.ACR (`WRHIGHFREQ`) | `0x52002000` | `0x00000030` | `0x00000030` | `probe-rs read --chip STM32H753ZITx b32 0x52002000 1` | no model: the twin presents the declared value | | | |
| RCC.D1CCIPR (`CKPERSEL`) | `0x5802444c` | `0x30000000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x5802444c 1` | the model stores or acts on none of it | | | |
| RCC.D2CCIP2R (`USART16SEL`) | `0x58024454` | `0x00000038` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58024454 1` | the model stores or acts on none of it | | | |
| RCC.D2CCIP2R (`USART28SEL`) | `0x58024454` | `0x00000007` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58024454 1` | the model stores or acts on none of it | | | |
| RCC.D2CCIP2R (`I2C123SEL`) | `0x58024454` | `0x00003000` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x58024454 1` | the model stores or acts on none of it | | | |
| RCC.CR (`D2CKRDY`) | `0x58024400` | `0x00008000` | `0x00008000` | `probe-rs read --chip STM32H753ZITx b32 0x58024400 1` | the model stores or acts on none of it | | | |
| FLASH.OPTSR_CUR (`BOR_LEV`) | `0x5200201c` | `0x0000000c` | `0x0000000c` | `probe-rs read --chip STM32H753ZITx b32 0x5200201c 1` | no model: the twin presents the declared value | | | |
| SPI1.SR (`MODF`) | `0x40013014` | `0x00000200` | `0x00000000` | `probe-rs read --chip STM32H753ZITx b32 0x40013014 1` | the model stores or acts on none of it | | | |

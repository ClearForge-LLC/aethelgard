#!/bin/bash
# M1: the planted re-arm on main's model, from Renode's monitor, stdin a held pipe carrying quit.
set -u
cd /cache/m1; mkdir -p home
C="include @/cache/m1/AethelgardSTM32DMA.cs; mach create; machine LoadPlatformDescription @/cache/m1/p.repl"
w() { C="$C; sysbus WriteDoubleWord $1 $2"; }
r() { C="$C; sysbus ReadDoubleWord $1"; }
C="$C; sysbus WriteByte 0x30000000 0xA5"
w 0x40020014 64; w 0x40020018 0x30000000; w 0x4002001C 0x380019A0; w 0x40020010 0x411
C="$C; sysbus.dma1 OnGPIO 0 true; sysbus.dma1 OnGPIO 0 false"
w 0x40020010 0x410
r 0x40020014; r 0x40020000
w 0x40020008 0x20; w 0x4002001C 0x38001940; w 0x40020014 64
C="$C; sysbus WriteByte 0x30000000 0x5A"; w 0x40020010 0x411
C="$C; sysbus.dma1 OnGPIO 0 true; sysbus.dma1 OnGPIO 0 false"
C="$C; sysbus ReadByte 0x380019A0; sysbus ReadByte 0x38001940; sysbus ReadByte 0x38001941; quit"
exec 3< <(printf 'quit\n'; sleep 600)
HOME=/cache/m1/home DOTNET_EnableDiagnostics=0 timeout 300 renode --disable-gui --console --plain -e "$C" <&3

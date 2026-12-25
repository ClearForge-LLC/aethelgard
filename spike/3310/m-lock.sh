set -u; H=$(mktemp -d); cd $H
R() { echo "echo \"R $1\"; sysbus ReadDoubleWord $2;"; }
K="sysbus WriteDoubleWord 0x52002008 0x08192A3B; sysbus WriteDoubleWord 0x52002008 0x4C5D6E7F;"
S="logLevel 3; include @/repo/models/renode/BMP581.cs; include @/repo/models/renode/ICM42688P.cs; mach create; machine LoadPlatformDescription @/work/plat/sentinel-02-bench.repl; $(R optcr.init 0x52002018) $K $(R optcr.keys_after_init 0x52002018) machine Reset; $(R optcr.reset 0x52002018) $(R optsr.reset 0x5200201C) $K $(R optcr.keys_after_reset 0x52002018) quit"
HOME=$H timeout 300 renode --disable-gui --console --plain -e "$S" </dev/null 2>&1 | tr -d '\r' | grep -E "^R |^0x" | paste - -

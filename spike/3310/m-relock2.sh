set -u; H=$(mktemp -d); cd $H
R() { echo "echo \"R $1\"; sysbus ReadDoubleWord 0x52002018;"; }
W() { echo "sysbus WriteDoubleWord $1 $2;"; }
S="logLevel 3; include @/repo/models/renode/BMP581.cs; include @/repo/models/renode/ICM42688P.cs; mach create; machine LoadPlatformDescription @/work/plat/sentinel-02-bench.repl; machine Reset;
$(W 0x52002008 0x08192a3b) $(W 0x52002008 0x4c5d6e7f) $(R keys) $(W 0x52002020 0x0406aafc) $(R prg) $(W 0x52002018 0x00000002) $(R optstart) $(W 0x52002018 0x00000001) $(R lock) quit"
HOME=$H timeout 300 renode --disable-gui --console --plain -e "$S" </dev/null 2>&1 | tr -d '\r' | grep -E "^R |^0x" | paste - -
echo "--- one read only, as the shim does"
S="logLevel 3; include @/repo/models/renode/BMP581.cs; include @/repo/models/renode/ICM42688P.cs; mach create; machine LoadPlatformDescription @/work/plat/sentinel-02-bench.repl; machine Reset;
$(W 0x52002008 0x08192a3b) $(W 0x52002008 0x4c5d6e7f) $(W 0x52002020 0x0406aafc) $(W 0x52002018 0x00000002) $(W 0x52002018 0x00000001) $(R lock) quit"
HOME=$H timeout 300 renode --disable-gui --console --plain -e "$S" </dev/null 2>&1 | tr -d '\r' | grep -E "^R |^0x" | paste - -

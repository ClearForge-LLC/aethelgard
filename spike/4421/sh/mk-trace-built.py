# AET-WO-4421 (2): the logging copy of the BUILT model (scratch only, never committed as a model). M4's Trace4421 (trace.diff),
# called before OnEnableWrite(old, value), so a fall prints TCIF before the fix sets it and a rise prints the offset before
# the fix resets it: D1 and D2 count as in (1). Added: the first peripheral-to-memory item after each rise, its destination
# and M0AR, to $AET4421_TRACE.first. Under the live CLI (environment cleared, landlock: only the tool directory writable)
# $AET4421_TRACE is unset, and the trace goes to $HOME/aet4421-trace.txt, HOME being the tool directory, which the CLI
# leaves in its scratch (the 18:31Z ruling's live measurement). Usage: python3 -I mk-trace-built.py MODEL.cs OUT.cs
import sys
s = open(sys.argv[1]).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a
    s = s.replace(a, b)
rep("writeCallback: (o, v) => OnEnableWrite(o, v))", "writeCallback: (o, v) => { Trace4421(o, v); OnEnableWrite(o, v); })")
rep("            private void OnEnableWrite(bool old, bool value)\n", """            private bool first4421;

            private static string Trace4421Path()
            {
                var path = Environment.GetEnvironmentVariable("AET4421_TRACE");
                if(!string.IsNullOrEmpty(path))
                {
                    return path;
                }
                var home = Environment.GetEnvironmentVariable("HOME");
                return string.IsNullOrEmpty(home) ? null : System.IO.Path.Combine(home, "aet4421-trace.txt");
            }

            private void Trace4421(bool old, bool value)
            {
                var path = Trace4421Path();
                if(string.IsNullOrEmpty(path) || old == value)
                {
                    return;
                }
                first4421 = value;
                System.IO.File.AppendAllText(path, string.Format("{0} c{1} s{2} req {3} {4} dir {5} ndt {6} off {7} paced {8} level {9} m0a 0x{10:X} tcif {11}\\n",
                    parent.NowNs, parent.firstMuxChannel / 8 + 1, id, parent.MuxRequest(id), value ? "rise" : "fall", (int)dir.Value, ndt.Value, dataOffset, pacedActive, level, m0a.Value, parent.tcif[id].Value ? 1 : 0));
            }

            private void OnEnableWrite(bool old, bool value)
""")
rep("                parent.engine.IssueCopy(new Request(src, dst, size, srcType, dstType, srcInc, dstInc));\n", """                var path4421 = Trace4421Path();
                if(first4421 && dir.Value == Direction.PeripheralToMemory && !string.IsNullOrEmpty(path4421))
                {
                    first4421 = false;
                    System.IO.File.AppendAllText(path4421 + ".first", string.Format("c{0} s{1} req {2} dst 0x{3:X} m0a 0x{4:X}\\n",
                        parent.firstMuxChannel / 8 + 1, id, parent.MuxRequest(id), dst, m0a.Value));
                }
                parent.engine.IssueCopy(new Request(src, dst, size, srcType, dstType, srcInc, dstInc));
""")
open(sys.argv[2], "w").write(s)

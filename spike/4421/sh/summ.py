# AET-WO-4421 (1): one replay's counts. usart1 out = its TDR writes in the access log (calibrated on TVI-WO-1300d's
# consoles: 523 and 8,238); DShot transfers ended = the DMA model's req-15 lines; from the logging copy's trace, per
# controller, stream and DMAMUX request: EN rises, falls, D1 (a software fall with NDT > 0 on an unpaced stream) and
# D2 (a rise with the offset kept, not 0). Usage: python3 -I summ.py REPDIR...
import collections, re, sys
tdr = re.compile(r"usart1: (\[[^]]*\] )?Write\w* to 0x28 ")
for d in sys.argv[1:]:
    con = open(d + "/console.txt", errors="replace").read().splitlines()
    out = sum(1 for l in con if tdr.search(l))
    dshot = sum(1 for l in con if " req 15 NDTR " in l)
    per = collections.defaultdict(collections.Counter)
    try:
        trace = open(d + "/trace.txt").read().splitlines()
    except FileNotFoundError:
        trace = None
    for l in trace or []:
        f = l.split()
        k = (f[1], f[2], f[4])
        kv = dict(zip(f[6::2], f[7::2]))
        per[k][f[5]] += 1
        if f[5] == "fall" and kv["paced"] == "False" and int(kv["ndt"]) > 0:
            per[k]["D1"] += 1
        if f[5] == "rise" and int(kv["off"]) != 0:
            per[k]["D2"] += 1
    print(f"{d.rstrip('/').split('/')[-1]}: usart1_out={out} dshot_transfers={dshot} trace={'none' if trace is None else len(trace)}")
    for k in sorted(per):
        c = per[k]
        print(f"   {k[0]} {k[1]} req {k[2]}: rise {c['rise']} fall {c['fall']} D1 {c['D1']} D2 {c['D2']}")

"""AET-WO-2315: what ArduPilot sent on its console (the loop's usart1.bin), decoded by pymavlink 2.4.50 in the pinned
ArduPilot image. Analysis only: nothing here feeds the loop. Usage: python -I telemetry.py RUN_DIR
Writes RUN_DIR/telemetry.tsv (ATTITUDE, GLOBAL_POSITION_INT) and RUN_DIR/telemetry.txt (heartbeat changes,
COMMAND_ACK, STATUSTEXT), each with the autopilot's own time_boot_ms where the message has one."""
import sys, os
from pymavlink.dialects.v20 import ardupilotmega as mav
run = sys.argv[1]
data = open(os.path.join(run, "usart1.bin"), "rb").read()
m = mav.MAVLink(None)
m.robust_parsing = True
rows, text, last_hb, tb = [], [], None, 0
att, alt = {}, {}
for i in range(len(data)):
    try:
        msgs = m.parse_buffer(data[i:i + 1]) or []
    except Exception:
        continue
    for x in msgs:
        t = x.get_type()
        if hasattr(x, "time_boot_ms"):
            tb = x.time_boot_ms
        if t == "ATTITUDE":
            att[x.time_boot_ms] = (x.roll, x.pitch, x.yaw)
        elif t == "GLOBAL_POSITION_INT":
            alt[x.time_boot_ms] = (x.relative_alt / 1000.0, x.vz / 100.0)
        elif t == "HEARTBEAT" and x.autopilot != mav.MAV_AUTOPILOT_INVALID:
            hb = (x.base_mode, x.custom_mode, x.system_status)
            if hb != last_hb:
                text.append(f"{tb:>6} ms  HEARTBEAT base_mode {x.base_mode} custom_mode {x.custom_mode} status {x.system_status} armed {bool(x.base_mode & 128)}")
                last_hb = hb
        elif t == "COMMAND_ACK":
            text.append(f"{tb:>6} ms  COMMAND_ACK {x.command} result {x.result}")
        elif t == "STATUSTEXT":
            text.append(f"{tb:>6} ms  STATUSTEXT {x.severity} {x.text}")
with open(os.path.join(run, "telemetry.tsv"), "w") as f:
    f.write("time_boot_ms\troll_deg\tpitch_deg\tyaw_deg\trel_alt_m\tvz_down_ms\n")
    import math
    for k in sorted(set(att) | set(alt)):
        a = att.get(k); b = alt.get(k)
        f.write(f"{k}\t" + ("\t".join(f"{math.degrees(v):.3f}" for v in a) if a else "\t\t") + "\t"
                + ("\t".join(f"{v:.3f}" for v in b) if b else "\t") + "\n")
dedup = []
for l in text:
    if not dedup or dedup[-1][0].split("  ", 1)[1] != l.split("  ", 1)[1]:
        dedup.append([l, 1])
    else:
        dedup[-1][1] += 1
open(os.path.join(run, "telemetry.txt"), "w").write("\n".join(f"{l} (x{n})" if n > 1 else l for l, n in dedup) + "\n")
print(f"{len(att)} ATTITUDE, {len(alt)} GLOBAL_POSITION_INT, {len(text)} events")

"""AET-WO-2315: the flight's declared input, written by pymavlink 2.4.50 in the pinned ArduPilot image (as AET-WO-4412's
spike/4412/py/input.py, whose arm12 plan this extends unchanged to 9.4 s). Usage: python -I flight.py OUT.json [END_S]
A function of time alone: no byte depends on anything the firmware sent (the script flies, never judges; NG-04).
  0.5 s + 1 s  HEARTBEAT as a GCS, to the end
  arm12        the four parameters and the accel-cal accept every 500 ms to 6.3 s; 401 every 1 s; ARM every 250 ms
               from 3.15 s, the last at 9.15 s (arm12 sends them to 11.9 s; here they stop before the flight)
  2.00, 2.02 s MAV_CMD_SET_MESSAGE_INTERVAL (511): ATTITUDE (30) and GLOBAL_POSITION_INT (33) at 10 Hz (telemetry only)
  9.55 s       MAV_CMD_DO_SET_MODE (176): custom mode 20, GUIDED_NOGPS
  9.63 s + 0.1 SET_ATTITUDE_TARGET: level, body rates ignored, thrust 0.6 (a 0.5 m/s climb) to 13.5 s, then 0.5
               (hold) to 18.5 s
  18.55 s      MAV_CMD_DO_SET_MODE: custom mode 9, LAND
Revised after F1 (FEEDBACK F-MASK, F-DELAY): the first version sent type_mask 0b011, which ArduPilot rejects as "body
rates ill-defined" (GCS_MAVLink_Copter.cpp, handle_message_set_attitude_target: hold_position, return), and ended the
climb at 12.0 s, before ARMING_DELAY_SEC (2 s, ArduCopter/config.h:45) and the spool had let the motors leave idle.
Each frame filled with zero bytes to a whole multiple of 64 (4412 ruling D3). Frames are placed so none overlaps
another on the wire (a 64-byte frame takes 6.4 ms at the twin's 100 us character spacing)."""
import json, sys
from pymavlink.dialects.v20 import ardupilotmega as mav
out = sys.argv[1]
end_s = float(sys.argv[2]) if len(sys.argv) > 2 else 25.0
m = mav.MAVLink(None, srcSystem=255, srcComponent=190)
def ms(x): return int(round(x * 1_000_000))
END = ms(end_s * 1000)
PARAMS = [("COMPASS_USE", 0), ("FRAME_CLASS", 1), ("FS_THR_ENABLE", 0), ("INS_ACCOFFS_X", 0.001)]
s = []
for t in range(ms(500), END, ms(1000)):
    s.append((t, m.heartbeat_encode(mav.MAV_TYPE_GCS, mav.MAV_AUTOPILOT_INVALID, 0, 0, 0)))
for t in range(ms(750), ms(6300), ms(500)):
    for i, (p, v) in enumerate(PARAMS):
        s.append((t + i * ms(10), m.param_set_encode(1, 1, p.encode(), float(v), mav.MAV_PARAM_TYPE_REAL32)))
    s.append((t + ms(50), m.command_long_encode(1, 1, 241, 0, 0, 0, 0, 0, 76, 0, 0)))
for t in range(ms(1000), END, ms(1000)):
    s.append((t + ms(100), m.command_long_encode(1, 1, 401, 0, 0, 0, 0, 0, 0, 0, 0)))
for t in range(ms(3150), ms(9400), ms(250)):
    s.append((t, m.command_long_encode(1, 1, 400, 0, 1, 0, 0, 0, 0, 0, 0)))
for i, msg_id in enumerate((30, 33)):
    s.append((ms(2000) + i * ms(20), m.command_long_encode(1, 1, 511, 0, msg_id, 100000, 0, 0, 0, 0, 0)))
if END > ms(9550):
    s.append((ms(9550), m.command_long_encode(1, 1, 176, 0, 1, 20, 0, 0, 0, 0, 0)))
level = [1.0, 0.0, 0.0, 0.0]
for t in range(ms(9630), min(END, ms(18500)), ms(100)):
    thrust = 0.6 if t < ms(13500) else 0.5
    # type_mask 0b00000111: ignore all three body rates (ArduPilot takes all or none); the attitude is used
    s.append((t, m.set_attitude_target_encode(t // 1_000_000, 1, 1, 0b00000111, level, 0, 0, 0, thrust)))
if END > ms(18550):
    s.append((ms(18550), m.command_long_encode(1, 1, 176, 0, 1, 9, 0, 0, 0, 0, 0)))
s.sort(key=lambda x: x[0])
frames = []
for t, msg in s:
    b = msg.pack(m)
    frames.append({"at_ns": t, "mavlink": b.hex(), "fill": -len(b) % 64})
for a, b in zip(frames, frames[1:]):
    sent = (len(a["mavlink"]) // 2 + a["fill"]) * 100_000
    assert a["at_ns"] + sent <= b["at_ns"], (a["at_ns"], b["at_ns"])
json.dump({"input_version": 1, "port": "CONSOLE", "frames": frames}, open(out, "w"), indent=1)
print(f"flight: {len(frames)} frames to {end_s} s")

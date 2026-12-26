# AET-WO-5104 probe: derive the two RP2350 probe specifications from main's examples/sentinel-01-minimal.json.
# A: the part string changed, the SPI flash removed (one MCU, one UART, one I2C sensor, power), every other key kept.
# B: A, less the ST-only mcu keys (bor_level, core_supply) and the ST register acknowledgements.
import json, sys
src, out = sys.argv[1], sys.argv[2]
d = json.load(open(src))
d['project_name'] = 'rp2350-probe'
d['mcu']['part'] = 'RP2350A'
d['spi_buses'] = []
d['spi_devices'] = []
d['net_constraints'] = [c for c in d['net_constraints'] if not c['net_name'].startswith('SPI_')]
d['accept_lifecycle'] = [a for a in d['accept_lifecycle'] if a['part'] != 'W25Q64JVxIQ']
json.dump(d, open(f'{out}/spec-a.json', 'w'), indent=2)
for k in ('bor_level', 'core_supply'):
    d['mcu'].pop(k, None)
d['acknowledge_unwitnessed'] = []
json.dump(d, open(f'{out}/spec-b.json', 'w'), indent=2)
# C: A, less the ST register acknowledgements only (bor_level and core_supply kept, as the schema requires them).
d = json.load(open(f'{out}/spec-a.json'))
d['acknowledge_unwitnessed'] = []
json.dump(d, open(f'{out}/spec-c.json', 'w'), indent=2)
# D: C, less mcu.core_supply only (is it required, as bor_level is?).
d = json.load(open(f'{out}/spec-c.json'))
d['mcu'].pop('core_supply', None)
json.dump(d, open(f'{out}/spec-d.json', 'w'), indent=2)

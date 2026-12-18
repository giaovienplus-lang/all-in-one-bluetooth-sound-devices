"""Read-only probe: find SPP RFCOMM channel from Windows' cached SDP records, then send GET frames."""
import socket, sys, time, winreg

MAC = "2852e0xxxxxx"  # dia chi tai nghe (12 so hex)
ADDR = ":".join(MAC[i:i+2] for i in range(0, 12, 2)).upper()

def parse(b, i=0):
    h = b[i]; t, s = h >> 3, h & 7; i += 1
    if t == 0: return None, i
    if s < 5: n = [1, 2, 4, 8, 16][s]
    else:
        k = [1, 2, 4][s - 5]; n = int.from_bytes(b[i:i+k], "big"); i += k
    d = b[i:i+n]; j = i + n
    if t in (6, 7):
        out, p = [], 0
        while p < len(d):
            v, p = parse(d, p); out.append(v)
        return out, j
    if t == 3: return ("uuid", int.from_bytes(d, "big") if n <= 4 else d.hex()), j
    if t in (1, 2): return int.from_bytes(d, "big"), j
    if t in (4, 8): return d.decode("utf-8", "replace"), j
    if t == 5: return bool(d[0]), j
    return d, j

def find_spp_channel():
    key = winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE,
        rf"SYSTEM\CurrentControlSet\Services\BTHPORT\Parameters\Devices\{MAC}\CachedServices")
    found = None; i = 0
    while True:
        try: name, data, _ = winreg.EnumValue(key, i)
        except OSError: break
        i += 1
        rec, _ = parse(bytes(data))
        attrs = dict(zip(rec[0::2], rec[1::2]))
        classes = [u[1] for u in attrs.get(1, []) if isinstance(u, tuple)]
        chan = None
        for proto in attrs.get(4, []) or []:
            if isinstance(proto, list) and proto and proto[0] == ("uuid", 3) and len(proto) > 1:
                chan = proto[1]
        svc_name = attrs.get(0x100)
        print(f"  SDP {name}: classes={[hex(c) if isinstance(c,int) else c for c in classes]} rfcomm_ch={chan} name={svc_name!r}")
        if 0x1101 in classes and chan: found = chan
    return found

print("Cached SDP records:")
ch = find_spp_channel()
print(f"SPP channel = {ch}")
if not ch: sys.exit("no SPP channel")

s = socket.socket(socket.AF_BLUETOOTH, socket.SOCK_STREAM, socket.BTPROTO_RFCOMM)
s.settimeout(10); s.connect((ADDR, ch)); print("Connected.")

def drain(sec):
    s.settimeout(0.2); buf = b""; end = time.time() + sec
    while time.time() < end:
        try:
            d = s.recv(1024)
            if not d: print("  (closed by earbuds)"); break
            buf += d
        except socket.timeout: pass
    return buf

def show(b):
    if not b: print("  <no reply>"); return
    # split on FF 03 headers for readability
    parts, i = [], 0
    while i < len(b):
        if b[i] == 0xFF and i + 4 <= len(b):
            n = 8 + b[i+3]; parts.append(b[i:i+n]); i += n
        else: parts.append(b[i:]); break
    for p in parts:
        asc = "".join(chr(c) if 32 <= c < 127 else "." for c in p)
        print("  <=", p.hex(" ").upper(), "|", asc)

early = drain(1.5)
if early: print("Unsolicited:"); show(early)
GETS = {0x09: "firmware", 0x06: "battery L", 0x07: "battery R", 0x23: "battery case",
        0x0E: "game mode", 0x10: "ANC mode", 0x14: "multipoint", 0x38: "LDAC", 0x12: "touch lock",
        0x0C: "in-ear detect", 0x31: "dynamic EQ", 0x57: "spatial", 0x19: "prompt volume", 0xAA: "custom keys"}
try:
    for fid, label in GETS.items():
        frame = bytes([0xFF, 0x04, 0x00, 0x00, 0x00, 0x0A, 0x03, fid])
        s.sendall(frame); print(f"GET 03 {fid:02X} ({label})")
        show(drain(1.2))
    print("Late replies (3 s):"); show(drain(3))
finally:
    s.close(); print("Socket closed.")

"""Write test: game mode ON then back OFF over SPP (Air6 HS). Restores the original state in finally."""
import socket, time

ADDR, CH = "28:52:E0:xx:xx:xx", 1

def frame(fid, payload=b""):
    return bytes([0xFF, 0x04, 0x00, len(payload), 0x00, 0x0A, 0x03, fid]) + payload

def drain(s, sec):
    s.settimeout(0.2); buf = b""; end = time.time() + sec
    while time.time() < end:
        try:
            d = s.recv(1024)
            if not d: print("    (channel closed by earbuds)"); break
            buf += d
        except socket.timeout: pass
    return buf

def show(tag, b):
    print(f"  {tag}:", b.hex(" ").upper() if b else "<no reply>")

def get_game(s):
    s.sendall(frame(0x0E)); r = drain(s, 1.5); show("GET 03 0E", r)
    i = r.rfind(bytes([0x83, 0x0E]))
    return r[i + 3] if i >= 0 and len(r) > i + 3 else None

s = socket.socket(socket.AF_BLUETOOTH, socket.SOCK_STREAM, socket.BTPROTO_RFCOMM)
s.settimeout(10); s.connect((ADDR, CH)); print("Connected.")
original = None
try:
    drain(s, 1.0)
    original = get_game(s); print(f"Game mode before: {original}")

    print("SET game mode ON  =>", frame(0x0F, b"\x01").hex(" ").upper())
    s.sendall(frame(0x0F, b"\x01")); show("reply/unsolicited (3 s)", drain(s, 3.0))
    print(f"Game mode after ON: {get_game(s)}")

    print("SET game mode OFF =>", frame(0x0F, b"\x00").hex(" ").upper())
    s.sendall(frame(0x0F, b"\x00")); show("reply/unsolicited (3 s)", drain(s, 3.0))
    final = get_game(s); print(f"Game mode after OFF: {final}")
finally:
    try:
        if original is not None:
            s.sendall(frame(0x0F, bytes([original]))); drain(s, 1.0)
    except OSError as e:
        print("restore failed:", e)
    s.close(); print("Socket closed.")

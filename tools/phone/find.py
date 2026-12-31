"""Finds the phone with wireless debugging on, and connects adb to it. Nobody has to tell its address.
It asks each address of the own network, one by one, for the service that wireless debugging announces (mDNS, port 5353). Asking the
network as a whole does not do: the firewall of the PC drops answers to that. Then the phones in Tailscale. Prints the address adb knows it by.
Only a phone that is paired with this computer lets adb in."""
import ipaddress, json, os, re, select, socket, struct, subprocess, sys, time

ADB = os.environ.get("ADB", "/opt/android-sdk/platform-tools/adb")
SERVICE = "_adb-tls-connect._tcp.local"

def run(*a, wait=10):
    try: return subprocess.run(a, capture_output=True, text=True, timeout=wait).stdout
    except (OSError, subprocess.TimeoutExpired): return ""
def connected():
    return [l.split()[0] for l in run(ADB, "devices").splitlines()[1:] if l.endswith("\tdevice")]
def networks():
    for i in json.loads(run("ip", "-j", "-4", "addr") or "[]"):
        if i["ifname"].startswith(("lo", "tailscale", "docker", "virbr", "tun")): continue
        for a in i["addr_info"]:
            n = ipaddress.ip_network(f"{a['local']}/{max(a['prefixlen'], 22)}", strict=False)
            yield from (str(h) for h in n.hosts() if str(h) != a["local"])
def port_in(b):
    """The port in the SRV record of the answer. Names are passed over, not followed."""
    def name(i):
        while b[i]:
            if b[i] & 0xc0: return i + 2
            i += b[i] + 1
        return i + 1
    asked, *n = struct.unpack(">4H", b[4:12]); i = 12
    for _ in range(asked): i = name(i) + 4
    for _ in range(sum(n)):
        i = name(i); kind, _, _, size = struct.unpack(">HHIH", b[i:i + 10]); i += 10
        if kind == 33: return struct.unpack(">H", b[i + 4:i + 6])[0]
        i += size
def announced(hosts):
    q = struct.pack(">6H", 7, 0, 1, 0, 0, 0) + b"".join(bytes([len(p)]) + p.encode() for p in SERVICE.split(".")) + b"\0" + struct.pack(">2H", 12, 0x8001)
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.setblocking(False); found = {}
    for _ in range(3):  # a phone that sleeps misses the first
        for h in hosts:
            if h not in found:
                try: s.sendto(q, (h, 5353))
                except OSError: pass
        end = time.time() + 2
        while time.time() < end:
            if not select.select([s], [], [], 0.2)[0]: continue
            try: b, who = s.recvfrom(9000); p = port_in(b)
            except (OSError, struct.error, IndexError): continue
            if p: found[who[0]] = p
        if found: break
    return found
def main():
    for d in connected(): return print(d)
    away = [p["TailscaleIPs"][0] for p in (json.loads(run("tailscale", "status", "--json") or "{}").get("Peer") or {}).values() if p.get("OS") == "android" and p.get("Online")]
    for host, port in announced(list(networks()) + away).items():
        run(ADB, "connect", f"{host}:{port}")
        if f"{host}:{port}" in connected(): return print(f"{host}:{port}")
    sys.exit("no phone with wireless debugging on")
main()

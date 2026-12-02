# SPDX-License-Identifier: MIT
"""Real libnm/NetworkManager fixture; invoked only inside the private netns."""
import base64
import importlib.util
import os
from pathlib import Path
import subprocess
import uuid

assert os.environ.get("GITHUB_ACTIONS") == "true"
assert os.readlink("/proc/self/ns/net") != os.environ["NODEDESK_PARENT_NETNS"]
root = Path(os.environ["NODEDESK_NM_FIXTURE"])
spec = importlib.util.spec_from_file_location("vpn_import", Path(__file__).resolve().parents[1] / "src-tauri/src/vpn_import.py")
helper = importlib.util.module_from_spec(spec)
spec.loader.exec_module(helper)

def rejected(call):
    try:
        call()
    except Exception:
        return
    raise AssertionError("Unsafe operation was accepted")

def lookup(identifier):
    return helper.NM.Client.new(None).get_connection_by_uuid(identifier)

wg = root / "ndfixture0.conf"
wg.write_text("[Interface]\nPrivateKey = " + base64.b64encode(os.urandom(32)).decode()
              + "\nAddress = 10.203.0.1/32\nListenPort = 51820\n")
wg.chmod(0o600)
identifier = str(uuid.uuid4())
prepared = helper.prepare("WireGuard", str(wg), identifier)
setting = prepared.get_setting_connection()
assert not setting.get_autoconnect()
assert list(setting.get_property("permissions")) == ["user:root:"]
# The offline phase must not publish anything.
assert lookup(identifier) is None
assert helper.publish(prepared) == identifier
remote = lookup(identifier)
assert remote is not None
assert not remote.get_setting_connection().get_autoconnect()
assert not helper.NM.Client.new(None).get_active_connections()
assert subprocess.run(["ip", "link", "show", "ndfixture0"], capture_output=True).returncode != 0
# A duplicate UUID cannot replace an existing profile.
rejected(lambda: helper.publish(prepared))
assert lookup(identifier) is not None
wg.chmod(0o644)
rejected(lambda: helper.prepare("WireGuard", str(wg), str(uuid.uuid4())))
wg.chmod(0o600)
link = root / "link.conf"
link.symlink_to(wg)
rejected(lambda: helper.prepare("WireGuard", str(link), str(uuid.uuid4())))
rejected(lambda: helper.prepare("Unknown", str(wg), str(uuid.uuid4())))
bad = root / "bad.conf"
bad.write_text("[Interface]\nPrivateKey = not-a-key\n")
bad.chmod(0o600)
rejected(lambda: helper.prepare("WireGuard", str(bad), str(uuid.uuid4())))
# Rollback must not delete an unrelated NetworkManager profile.
other_id = str(uuid.uuid4())
other_file = root / "ndother0.conf"
other_file.write_text(wg.read_text())
other_file.chmod(0o600)
other = helper.prepare("WireGuard", str(other_file), other_id)
other.get_setting_connection().set_property("stable-id", "external-fixture")
helper.publish(other)
rejected(lambda: helper.rollback(other_id))
helper.rollback(identifier)
assert lookup(identifier) is None
assert lookup(other_id) is not None
# The fixture owns the entire isolated daemon; remove its unrelated test object.
cleanup_client = helper.NM.Client.new(None)
cleanup_client.get_connection_by_uuid(other_id).delete(None)
# Positive OpenVPN import with a disposable CA; no tunnel activation.
ca = root / "ca.pem"
subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                "-keyout", str(root / "ca.key"), "-out", str(ca), "-days", "1",
                "-subj", "/CN=NodeDesk disposable CA"], check=True, capture_output=True)
ovpn = root / "fixture.ovpn"
ovpn.write_text("client\ndev tun\nproto udp\nremote 192.0.2.254 1194\n"
                "nobind\nauth-user-pass\nremote-cert-tls server\nca " + str(ca) + "\n")
ovpn.chmod(0o600)
ovpn_id = str(uuid.uuid4())
helper.publish(helper.prepare("OpenVPN", str(ovpn), ovpn_id))
assert lookup(ovpn_id).get_setting_vpn().get_service_type() == "org.freedesktop.NetworkManager.openvpn"
assert not helper.NM.Client.new(None).get_active_connections()
helper.rollback(ovpn_id)
assert lookup(ovpn_id) is None
assert not helper.NM.Client.new(None).get_connections()
print("PASS: private inactive WireGuard/OpenVPN import, invalid files, collision, ownership and rollback")

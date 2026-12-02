# NodeDesk Linux VPN importer. Embedded in the native executable; no WebView code.
# SPDX-License-Identifier: MIT
import os
import pathlib
import pwd
import stat
import sys
import uuid

import gi
gi.require_version("NM", "1.0")
from gi.repository import Gio, GLib, NM


def prepare(kind, filename, identifier):
    if str(uuid.UUID(identifier)) != identifier:
        raise ValueError("Invalid import identity")
    path = pathlib.Path(filename)
    expected = {"WireGuard": ".conf", "OpenVPN": ".ovpn"}
    if kind not in expected or not path.is_absolute() or path.suffix != expected[kind]:
        raise ValueError("Invalid import file")
    before = path.lstat()
    if (not stat.S_ISREG(before.st_mode) or before.st_uid != os.geteuid()
            or before.st_mode & 0o077 or not 0 < before.st_size <= 262144):
        raise ValueError("Import file must be private and owned by the current user")
    if kind == "WireGuard":
        connection = NM.conn_wireguard_import(str(path))
    else:
        plugins = [p for p in NM.VpnPluginInfo.list_load()
                   if p.get_service() == "org.freedesktop.NetworkManager.openvpn"]
        if len(plugins) != 1:
            raise ValueError("OpenVPN import plugin unavailable")
        connection = plugins[0].load_editor_plugin().import_(str(path))
    after = path.lstat()
    if (before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns) != (
            after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns):
        raise ValueError("Import file changed")
    setting = connection.get_setting_connection()
    setting.set_property("uuid", identifier)
    setting.set_property("id", path.stem)
    setting.set_property("autoconnect", False)
    setting.set_property("permissions", [])
    if not setting.add_permission("user", pwd.getpwuid(os.geteuid()).pw_name, None):
        raise ValueError("Cannot restrict import")
    setting.set_property("stable-id", "nodedesk-import:" + identifier)
    connection.normalize()
    connection.verify()
    if setting.get_autoconnect() or setting.get_num_permissions() != 1:
        raise ValueError("Import restrictions failed")
    return connection


def publish(connection):
    client = NM.Client.new(None)
    identifier = connection.get_uuid()
    if any(c.get_uuid() == identifier or c.get_id() == connection.get_id()
           for c in client.get_connections()):
        raise ValueError("Import identity or name already exists")
    loop = GLib.MainLoop()
    operation = Gio.Cancellable()
    result = []
    errors = []
    def completed(source, pending, _):
        try:
            remote, _extra = source.add_connection2_finish(pending)
            result.append(remote)
        except Exception as error:
            errors.append(error)
        loop.quit()
    def expired():
        operation.cancel()
        loop.quit()
        return GLib.SOURCE_REMOVE
    timer = GLib.timeout_add_seconds(20, expired)
    # Restrictions are serialized BEFORE the single publishing RPC. The second
    # flag also blocks autoactivation independently of connection.autoconnect.
    client.add_connection2(
        connection.to_dbus(NM.ConnectionSerializationFlags.ALL),
        NM.SettingsAddConnection2Flags.TO_DISK
        | NM.SettingsAddConnection2Flags.BLOCK_AUTOCONNECT,
        None, False, operation, completed, None)
    loop.run()
    if not operation.is_cancelled():
        GLib.source_remove(timer)
    if len(result) != 1 or result[0].get_uuid() != identifier:
        raise RuntimeError("Import failed or timed out") from (errors[0] if errors else None)
    return identifier


def rollback(identifier):
    if str(uuid.UUID(identifier)) != identifier:
        raise ValueError("Invalid import identity")
    client = NM.Client.new(None)
    remote = client.get_connection_by_uuid(identifier)
    if remote is None:
        return
    setting = remote.get_setting_connection()
    if (setting.get_stable_id() != "nodedesk-import:" + identifier
            or setting.get_num_permissions() != 1
            or list(setting.get_property("permissions")) !=
                ["user:" + pwd.getpwuid(os.geteuid()).pw_name + ":"]):
        raise ValueError("Refusing to delete an unowned profile")
    # Delete the object we inspected, not a second lookup by reusable UUID.
    remote.delete(None)


def main():
    if len(sys.argv) == 5 and sys.argv[1] == "import":
        print(publish(prepare(sys.argv[2], sys.argv[3], sys.argv[4])), flush=True)
    elif len(sys.argv) == 3 and sys.argv[1] == "rollback":
        rollback(sys.argv[2])
        print("OK", flush=True)
    else:
        raise ValueError("Invalid invocation")


if __name__ == "__main__":
    try:
        main()
    except Exception:
        # Plugin/DBus exceptions may contain credentials or profile contents.
        print("VPN import operation failed; check dependencies and profile state", file=sys.stderr)
        sys.exit(1)

#!/usr/bin/env python3
"""Render and check the local VM configuration; never pull or start anything."""

import json
from pathlib import Path
import subprocess
import unittest


ROOT = Path(__file__).resolve().parent
IMAGE = "sickcodes/docker-osx@sha256:3a3c82c79bc4e73531f819ccdfa4053b3084efd7c1f645678dbf8b4b3a24369c"


class LocalMacOSCompose(unittest.TestCase):
    def test_password_template_is_blank(self):
        template = ROOT / ".env.example"
        entries = [
            line.strip() for line in template.read_text().splitlines()
            if line.strip() and not line.lstrip().startswith("#")
        ]
        self.assertEqual(
            [entry.partition("=") for entry in entries],
            [("VFA_MACOS_VNC_PASSWORD", "=", "")],
        )

    def test_local_sandbox_contract(self):
        compose = ROOT / "compose.yaml"
        self.assertTrue(compose.is_file(), "Local sandbox compose.yaml is missing")
        result = subprocess.run(
            [
                "docker", "compose", "--project-name", "vfa-macos-local",
                "--project-directory", str(ROOT), "--env-file", "/dev/null",
                "-f", str(compose), "config", "--format", "json",
            ],
            cwd="/tmp",
            capture_output=True,
            text=True,
            check=True,
        )
        config = json.loads(result.stdout)
        self.assertEqual(set(config["services"]), {"macos"})
        service = config["services"]["macos"]
        self.assertEqual(service["image"], IMAGE)
        self.assertEqual(service["platform"], "linux/amd64")
        self.assertIsNone(service.get("command"))
        self.assertIsNone(service.get("entrypoint"))
        self.assertEqual(service["environment"]["KVM"], "accel=kvm")
        self.assertEqual(service["environment"]["AUDIO_DRIVER"], "none")
        self.assertEqual(service["environment"]["GENERATE_UNIQUE"], "false")
        self.assertEqual(service["environment"]["GENERATE_SPECIFIC"], "false")
        self.assertNotIn("VFA_MACOS_VNC_PASSWORD", service["environment"])
        self.assertEqual(service["cpus"], 4)
        self.assertEqual(int(service["mem_limit"]), 12 * 1024 ** 3)
        self.assertEqual(
            service["environment"]["EXTRA"],
            "-display none -vnc 0.0.0.0:99,password=on",
        )
        self.assertEqual(
            {(port["host_ip"], port["published"], port["target"], port["protocol"])
             for port in service["ports"]},
            {("127.0.0.1", "50922", 10022, "tcp"),
             ("127.0.0.1", "5999", 5999, "tcp")},
        )
        self.assertEqual(
            service["devices"],
            [{"source": "/dev/kvm", "target": "/dev/kvm", "permissions": "rw"}],
        )
        self.assertFalse(service.get("privileged", False))
        self.assertFalse(service.get("cap_add"))
        self.assertFalse(service.get("gpus"))
        for namespace in ("network_mode", "pid", "ipc"):
            self.assertNotEqual(service.get(namespace), "host")
        self.assertEqual(len(service["volumes"]), 1)
        volume = service["volumes"][0]
        self.assertEqual(volume["type"], "volume")
        self.assertEqual(volume["source"], "vm-data")
        self.assertEqual(volume["target"], "/home/arch/OSX-KVM")
        self.assertFalse(volume.get("volume", {}).get("nocopy", False))
        self.assertEqual(set(config["volumes"]), {"vm-data"})
        storage = config["volumes"]["vm-data"]
        self.assertEqual(storage["name"], "vfa-macos-local_vm-data")
        self.assertIn(storage.get("driver"), (None, "local"))
        self.assertFalse(storage.get("driver_opts"))
        self.assertFalse(storage.get("external", False))
        self.assertEqual(service["restart"], "no")
        self.assertTrue(service["stdin_open"])
        self.assertFalse(service.get("tty", False))


if __name__ == "__main__":
    unittest.main()

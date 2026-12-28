#!/usr/bin/env python3
"""Check the A/B Rust and Zygisk profile wire order without device access."""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[4]

class ProfileContract(unittest.TestCase):
    def test_wire_schema_is_identical(self):
        a = (ROOT / "a-side/source/common/src/cpu_mask.rs").read_text(encoding="utf-8")
        b = (ROOT / "b-side/source/common/src/cpu_mask.rs").read_text(encoding="utf-8")
        self.assertEqual(a, b)
        header = (ROOT / "a-side/source/cpu-mask/src/profile_fields.h").read_text(encoding="utf-8")
        rust_keys = re.findall(r'"(ro\.[^"]+)"', a.split("pub const PROPERTIES:", 1)[1].split("];", 1)[0])
        cpp_keys = re.findall(r'"(ro\.[^"]+)"', header)
        self.assertEqual(rust_keys, cpp_keys)
        self.assertEqual(len(rust_keys), len(set(rust_keys)))
        mappings = (ROOT / "a-side/source/cpu-mask/src/identity_profile.h").read_text(encoding="utf-8")
        direct_keys = re.findall(r'\{"(ro\.[^"]+)", kHostValues', mappings)
        self.assertEqual(direct_keys, rust_keys[10:])
        self.assertEqual(len(rust_keys), 95)
        self.assertIn("PROFILE_VERSION: u32 = 2", a)

    def test_host_preserved_fields_project_captured_host_with_stable_indexes(self):
        header = (ROOT / "a-side/source/cpu-mask/src/profile_fields.h").read_text(encoding="utf-8")
        keys = re.findall(r'"(ro\.[^"]+)"', header)
        mappings = (ROOT / "a-side/source/cpu-mask/src/identity_profile.h").read_text(encoding="utf-8")
        fields = re.findall(
            r'\{"(ro\.[^"]+)", kHostValues\[(\d+)\], (kHostValues|kRuntimeProfile\.values)\[(\d+)\]\}',
            mappings,
        )
        self.assertEqual(len(fields), 85)
        for index, (key, host, source, target) in enumerate(fields):
            self.assertEqual(key, keys[index + 10])
            self.assertEqual(int(host), index + 5)
            if key == "ro.build.date.utc":
                self.assertEqual((index, int(host), source, int(target)), (11, 16, "kHostValues", 16))
            elif key == "ro.build.version.security_patch":
                self.assertEqual((index, int(host), source, int(target)), (23, 28, "kHostValues", 28))
            else:
                self.assertEqual((source, int(target)), ("kRuntimeProfile.values", index + 10))
        self.assertEqual(keys[21], "ro.build.date.utc")
        self.assertEqual(keys[33], "ro.build.version.security_patch")
        view = (ROOT / "a-side/source/cpu-mask/src/property_view.cpp").read_text(encoding="utf-8")
        self.assertIn("bool directFound[kDirectCount]", view)
        self.assertIn("kDirectProperties[i].property, kHostValues[5 + i]", view)
        self.assertIn("direct ? direct->value : identityPropertyOverride(name)", view)
        self.assertIn("verifyPolicy(field.value, actual, preserveHost)", view)
        self.assertIn("if (preserveHost) nativeOk &= verifyNativeKey(field.property, field.value)", view)
        self.assertIn("verifyPolicy(alias.value, value, alias.value == alias.hostValue)", view)
        self.assertIn("strcmp(value, direct->value)", view)
        storage = (ROOT / "a-side/source/cpu-mask/src/property_storage.cpp").read_text(encoding="utf-8")
        rules = (ROOT / "a-side/source/cpu-mask/src/property_rules.h").read_text(encoding="utf-8")
        self.assertNotIn("MS_PRIVATE", view)
        self.assertNotIn("MS_REC", view)
        self.assertNotIn("MS_PRIVATE", storage)
        self.assertNotIn("MS_REC", storage)
        self.assertIn("detachPropertyMountPropagation(reply.areas, plan.count)", view)
        self.assertIn("detachPropertyMountPropagation(reply.areas, reply.count)", view)
        detach_bp = "detachBuildPropMountPropagation(buildPropFiles, buildPropCount)"
        bind_bp = "bindReadOnlySnapshotSet(buildPropFiles, buildPropSnapshots, buildPropCount,"
        self.assertIn(detach_bp, view)
        self.assertIn(bind_bp, view)
        self.assertLess(view.index(detach_bp), view.index(bind_bp))
        self.assertIn("verifyBuildPropFiles()", view)
        self.assertRegex(view, r'"companion post-specialize shared status:[^"]* mode=%s"')
        self.assertNotIn("/proc/%d/ns/mnt", view)
        self.assertNotIn("/proc/%ld/ns/mnt", view)
        self.assertNotIn("/proc/self/ns/mnt", view)
        self.assertIn("supportsPidfdMountNamespace()", view)
        self.assertIn("setns(targetProcess.get(), CLONE_NEWNS)", view)
        self.assertIn("openTaskMountNamespace(", view)
        self.assertIn("statTaskMountNamespace(", view)
        for prop_file in (
            "/system/build.prop",
            "/system_ext/etc/build.prop",
            "/vendor/build.prop",
            "/vendor/odm/etc/build.prop",
            "/odm/etc/build.prop",
            "/product/etc/build.prop",
            "/vendor_dlkm/etc/build.prop",
            "/odm_dlkm/etc/build.prop",
        ):
            self.assertIn(f'"{prop_file}"', rules)
        java = (ROOT / "a-side/source/cpu-mask/src/main.cpp").read_text(encoding="utf-8")
        self.assertNotIn("property(21)", java)
        self.assertNotIn("property(33)", java)
        self.assertNotRegex(java, r'queueField\(fields, &count, build, "TIME"')
        self.assertNotRegex(java, r'queueField\(fields, &count, version, "SECURITY_PATCH"')
        self.assertIn("""queueField(&securityPatch, &hostCount, version, "SECURITY_PATCH", 'S', hostPatch->value)""", java)
        self.assertIn("""queueField(&buildTime, &hostTimeCount, build, "TIME", 'J', hostBuildDate->value)""", java)
        self.assertEqual(java.count("fieldMatches(securityPatch)"), 2)
        self.assertEqual(java.count("fieldMatches(buildTime)"), 2)
        self.assertNotRegex(java, r"writeField\(securityPatch")
        self.assertNotRegex(java, r"writeField\(buildTime")

    def test_java_cache_indexes_match_wire_properties(self):
        header = (ROOT / "a-side/source/cpu-mask/src/profile_fields.h").read_text(encoding="utf-8")
        keys = re.findall(r'"(ro\.[^"]+)"', header)
        java = (ROOT / "a-side/source/cpu-mask/src/main.cpp").read_text(encoding="utf-8")
        mappings = dict((name, keys[int(index)]) for name, index in
                        re.findall(r'\{"([A-Z0-9_]+)", (\d+)\}', java))
        expected = {
            "SOC_MODEL": "ro.soc.model", "SOC_MANUFACTURER": "ro.soc.manufacturer",
            "FINGERPRINT": "ro.build.fingerprint", "ID": "ro.build.id",
            "DISPLAY": "ro.build.display.id", "TYPE": "ro.build.type",
            "TAGS": "ro.build.tags", "USER": "ro.build.user", "HOST": "ro.build.host",
            "BOARD": "ro.product.board", "HARDWARE": "ro.hardware",
            "BOOTLOADER": "ro.bootloader", "INCREMENTAL": "ro.build.version.incremental",
            "RELEASE": "ro.build.version.release", "SDK": "ro.build.version.sdk",
            "CODENAME": "ro.build.version.codename", "SUPPORTED_ABIS": "ro.product.cpu.abilist",
            "SUPPORTED_32_BIT_ABIS": "ro.product.cpu.abilist32",
            "SUPPORTED_64_BIT_ABIS": "ro.product.cpu.abilist64",
        }
        self.assertEqual(mappings, expected)
        self.assertIn(""""SDK_INT", 'I', property(32)""", java)
        self.assertIn("parseSdkFull(property(52)", java)

if __name__ == "__main__":
    unittest.main()

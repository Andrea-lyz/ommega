// SPDX-License-Identifier: MIT
// Pure contract checks. No Binder, namespace, service, network or device calls.
#include "../src/property_rules.h"
#include "../src/runtime_profile.h"
#include <assert.h>
#include <initializer_list>
#include <stdio.h>
#include <string>

static std::string profileText(const char* overrideKey = nullptr, const char* overrideValue = nullptr) {
    std::string text = "version=2\n";
    for (size_t i = 0; i < maskcpu::kProfileCount; ++i) {
        const char* value = (i >= 5 && i < 10) ? "" : "B-value";
        if (i == 21) value = "1765979644";
        if (i == 32) value = "36";
        if (i == 52) value = "36.1";
        if (i == 36 || i == 37 || i == 38) value = "0";
        if (overrideKey && !strcmp(overrideKey, maskcpu::kProfileKeys[i])) value = overrideValue;
        text += maskcpu::kProfileKeys[i]; text += '='; text += value; text += '\n';
    }
    return text;
}
static bool parse(std::string text, maskcpu::RuntimeProfile* result) {
    return maskcpu::parseRuntimeProfile(text.data(), result);
}
int main() {
    assert(maskcpu::debugLoggingEnabled("log_level = \"debug\"\n"));
    assert(maskcpu::debugLoggingEnabled("log_level = \"trace\"\n"));
    assert(!maskcpu::debugLoggingEnabled("log_level = \"info\"\n"));
    assert(maskcpu::debugLoggingEnabled("[main]\n  log_level = \"debug\"\n"));
    assert(!maskcpu::debugLoggingEnabled("# log_level = \"debug\"\n"));
    assert(!maskcpu::debugLoggingEnabled("other = \"value\"\n"));
    assert(!maskcpu::debugLoggingEnabled(""));
    assert(!maskcpu::debugLoggingEnabled(nullptr));
    assert(!maskcpu::debugLoggingEnabled("log_level = \"info\"\nlog_level = \"debug\"\n"));
    char scope[] = "version=1\nenabled=true\npackage=com.first.app\npackage=com.second.app\n";
    assert(maskcpu::parseConfiguredScope(scope, "com.second.app"));
    char disabled[] = "version=1\nenabled=false\npackage=com.second.app\n";
    assert(!maskcpu::parseConfiguredScope(disabled, "com.second.app"));
    char other[] = "version=1\nenabled=true\npackage=com.first.app\n";
    assert(!maskcpu::parseConfiguredScope(other, "com.second.app"));
    char malformed[] = "version=1\nenabled=true\npackage=../data\n";
    assert(!maskcpu::parseConfiguredScope(malformed, "com.second.app"));
    maskcpu::RuntimeProfile parsed{};
    assert(parse(profileText(), &parsed));
    assert(!strcmp(parsed.values[4], "B-value"));
    assert(!strcmp(parsed.values[32], "36"));
    assert(!strcmp(parsed.values[maskcpu::kProfileCount - 1], "B-value"));
    // The complete B wire snapshot stays parseable, including its unused SPL.
    assert(maskcpu::kProfileCount == 95 && maskcpu::kDirectCount == 85);
    assert(parse(profileText("ro.build.version.security_patch", "2026-10-05"), &parsed));
    maskcpu::kRuntimeProfile = parsed;
    strcpy(maskcpu::kHostValues[16], "1796714940");
    strcpy(maskcpu::kHostValues[28], "2024-02-05");
    for (size_t i = 0; i < maskcpu::kDirectCount; ++i) {
        const auto& field = maskcpu::kDirectProperties[i];
        assert(!strcmp(field.property, maskcpu::kProfileKeys[i + 10]));
        assert(field.hostValue == maskcpu::kHostValues[i + 5]);
        assert(field.value == ((i == 11 || i == 23) ? field.hostValue : maskcpu::kRuntimeProfile.values[i + 10]));
    }
    const auto* hostBuildDate = maskcpu::directProperty("ro.build.date.utc");
    assert(hostBuildDate && !strcmp(hostBuildDate->value, "1796714940"));
    assert(!strcmp(maskcpu::kRuntimeProfile.values[21], "1765979644"));
    const auto* hostPatch = maskcpu::directProperty("ro.build.version.security_patch");
    assert(hostPatch && !strcmp(hostPatch->value, "2024-02-05"));
    assert(!strcmp(maskcpu::kRuntimeProfile.values[33], "2026-10-05"));
    assert(maskcpu::directProperty("ro.build.version.base_os")->value == maskcpu::kRuntimeProfile.values[34]);
    assert(maskcpu::directProperty("ro.build.version.sdk")->value == maskcpu::kRuntimeProfile.values[32]);
    int sdkFull = 0;
    assert(maskcpu::parseSdkFull("36.1", 36, &sdkFull) && sdkFull == 3600001);
    assert(maskcpu::parseSdkFull("", 31, &sdkFull) && sdkFull == 3100000);
    assert(!maskcpu::parseSdkFull("37.0", 36, &sdkFull));
    assert(!maskcpu::parseSdkFull("36.100000", 36, &sdkFull));
    const auto saved = parsed;
    assert(!parse("version=2\nro.soc.model=SOC-B\n", &parsed));
    assert(!memcmp(&saved, &parsed, sizeof(saved))); // Failed parse is atomic.
    auto stale = profileText(); stale.replace(0, 9, "version=1");
    assert(!parse(stale, &parsed));
    assert(!parse(profileText() + "ro.product.model=duplicate\n", &parsed));
    assert(!parse(profileText("ro.build.version.sdk", "-1"), &parsed));
    assert(!parse(profileText("ro.build.version.sdk", "0"), &parsed));
    assert(!parse(profileText("ro.build.version.sdk_full", "37.0"), &parsed));
    assert(!parse(profileText("ro.product.cpu.abilist", "arm64-v8a,"), &parsed));
    assert(!parse(profileText("ro.build.version.sdk", "2147483648"), &parsed));
    assert(!parse(profileText("ro.build.version.preview_sdk", "bad"), &parsed));
    assert(!parse(profileText("ro.build.date.utc", "99999999999999999999"), &parsed));
    assert(!parse(profileText("ro.build.fingerprint", ""), &parsed));
    assert(!parse(profileText("ro.product.model_for_attestation", "nonempty"), &parsed));
    const std::string limit(91, 'b'), oversized(92, 'b');
    assert(parse(profileText("ro.build.fingerprint", limit.c_str()), &parsed));
    assert(!parse(profileText("ro.build.fingerprint", oversized.c_str()), &parsed));
    for (const char* replacement : {"", "B", "a-much-longer-B-device-model"}) {
        char bytes[512]{};
        maskcpu::PropertyPatch patch{};
        patch.recordOffset = 128; patch.serial = 5u << 24;
        strcpy(patch.name, "ro.product.model"); strcpy(patch.expected, "hostA");
        strcpy(patch.replacement, replacement);
        memcpy(bytes + 128, &patch.serial, 4);
        strcpy(bytes + 132, patch.expected);
        strcpy(bytes + 128 + maskcpu::kPropertyNameOffset, patch.name);
        assert(maskcpu::patchProperties(bytes, sizeof(bytes), &patch, 1));
        assert(!strcmp(bytes + 132, replacement));
        uint32_t serial = 0; memcpy(&serial, bytes + 128, 4);
        assert(serial >> 24 == strlen(replacement));
        assert(!strcmp(bytes + 128 + maskcpu::kPropertyNameOffset, patch.name));
        const char first = bytes[132];
        assert(!maskcpu::patchProperties(bytes, sizeof(bytes), &patch, 1));
        assert(bytes[132] == first);
    }
    assert(maskcpu::parseViewMode("local") == maskcpu::ViewMode::LocalManufacturer);
    assert(maskcpu::parseViewMode("  local\r\n") == maskcpu::ViewMode::LocalManufacturer);
    assert(maskcpu::parseViewMode("remote") == maskcpu::ViewMode::RelayFull);
    assert(maskcpu::parseViewMode("\tremote\n") == maskcpu::ViewMode::RelayFull);
    assert(maskcpu::parseViewMode(nullptr) == maskcpu::ViewMode::None);
    assert(maskcpu::parseViewMode("") == maskcpu::ViewMode::None);
    assert(maskcpu::parseViewMode("loca") == maskcpu::ViewMode::None);
    assert(maskcpu::parseViewMode("localx") == maskcpu::ViewMode::None);
    assert(maskcpu::parseViewMode("unknown") == maskcpu::ViewMode::None);
    assert(maskcpu::parseViewMode("LOCAL") == maskcpu::ViewMode::None);
    assert(maskcpu::parseViewMode("Remote") == maskcpu::ViewMode::None);
    assert(maskcpu::parseViewMode("local\nremote") == maskcpu::ViewMode::None);
    auto localText = [](const char* manufacturer) {
        return std::string("version=1\nsource=keybox-strongbox.xml\nmanufacturer=") + manufacturer + "\n";
    };
    char manufacturer[92]{}, source[24]{};
    {
        auto text = localText("Google");
        assert(maskcpu::parseLocalProfile(text.data(), manufacturer, sizeof(manufacturer), source, sizeof(source)));
        assert(!strcmp(manufacturer, "Google") && !strcmp(source, "keybox-strongbox.xml"));
    }
    {
        auto text = localText(limit.c_str());
        assert(maskcpu::parseLocalProfile(text.data(), manufacturer, sizeof(manufacturer), source, sizeof(source)));
        text = localText(oversized.c_str());
        assert(!maskcpu::parseLocalProfile(text.data(), manufacturer, sizeof(manufacturer), source, sizeof(source)));
    }
    for (std::string bad : {
        std::string("version=1\nsource=keybox.xml\n"),
        std::string("version=2\nsource=keybox.xml\nmanufacturer=Google\n"),
        std::string("version=1\nsource=other.xml\nmanufacturer=Google\n"),
        std::string("version=1\nsource=keybox.xml\nmanufacturer=\n"),
        std::string("version=1\nsource=keybox.xml\nmanufacturer=Google\nunknown=x\n"),
        std::string("version=1\nsource=keybox.xml\nsource=keybox.xml\nmanufacturer=Google\n"),
    }) {
        assert(!maskcpu::parseLocalProfile(bad.data(), manufacturer, sizeof(manufacturer), source, sizeof(source)));
    }
    {
        std::string text = "version=1\nsource=keybox.xml\nmanufacturer=Google\n";
        assert(maskcpu::parseLocalProfile(text.data(), manufacturer, sizeof(manufacturer), source, sizeof(source)));
        assert(!strcmp(source, "keybox.xml"));
    }
    assert(maskcpu::isAllowedBuildPropPath("/system/build.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/product/etc/build.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/system_ext/etc/build.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/vendor/build.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/vendor/default.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/odm/etc/build.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/vendor_dlkm/etc/build.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/odm_dlkm/etc/build.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/mi_ext/etc/build.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/my_manifest/build.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/default.prop"));
    assert(maskcpu::isAllowedBuildPropPath("/prop.default"));
    assert(maskcpu::isAllowedBuildPropPath("/system/etc/prop.default"));
    assert(!maskcpu::isAllowedBuildPropPath(nullptr));
    assert(!maskcpu::isAllowedBuildPropPath(""));
    assert(!maskcpu::isAllowedBuildPropPath("system/build.prop"));
    assert(!maskcpu::isAllowedBuildPropPath("/data/local/tmp/build.prop"));
    assert(!maskcpu::isAllowedBuildPropPath("/dev/__properties__/build.prop"));
    assert(!maskcpu::isAllowedBuildPropPath("/system/../data/build.prop"));
    assert(!maskcpu::isAllowedBuildPropPath("/system/./build.prop"));
    assert(!maskcpu::isAllowedBuildPropPath("/system//build.prop"));
    assert(!maskcpu::isAllowedBuildPropPath("/system/build.prop/"));
    assert(!maskcpu::isAllowedBuildPropPath("/system/build.prop "));
    assert(!maskcpu::isAllowedBuildPropPath("/system/bin/sh"));
    assert(!maskcpu::isAllowedBuildPropPath("/product/etc/.prop"));
    assert(!maskcpu::isAllowedBuildPropPath("/product/etc/.default"));
    {
        std::string huge = "/product/";
        huge.append(380, 'a');
        huge += ".prop";
        assert(!maskcpu::isAllowedBuildPropPath(huge.c_str()));
    }
    {
        maskcpu::BuildPropAssignment a{};
        const char* line1 = "ro.build.version.incremental=OS3.0.303.0.WOATWXM";
        assert(maskcpu::parseBuildPropAssignment(line1, line1 + strlen(line1), &a));
        assert(a.keyLength == strlen("ro.build.version.incremental") &&
               memcmp(a.keyBegin, "ro.build.version.incremental", a.keyLength) == 0);
        assert(a.valueLength == strlen("OS3.0.303.0.WOATWXM") &&
               memcmp(a.valueBegin, "OS3.0.303.0.WOATWXM", a.valueLength) == 0);
        const char* line2 = "  ro.product.model ?= moto g06 power  ";
        assert(maskcpu::parseBuildPropAssignment(line2, line2 + strlen(line2), &a));
        assert(a.keyLength == strlen("ro.product.model") &&
               memcmp(a.keyBegin, "ro.product.model", a.keyLength) == 0);
        assert(a.valueLength == strlen("moto g06 power") &&
               memcmp(a.valueBegin, "moto g06 power", a.valueLength) == 0);
        const char* comment = "  # ro.build.version.incremental=foo";
        assert(!maskcpu::parseBuildPropAssignment(comment, comment + strlen(comment), &a));
        const char* imp = "import /vendor/etc/build.prop";
        assert(!maskcpu::parseBuildPropAssignment(imp, imp + strlen(imp), &a));
    }
    puts("B identity v2 scope/profile and readonly-record contract checks passed");
}

// SPDX-License-Identifier: MIT
#pragma once

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "scope.h"

namespace maskcpu {

inline constexpr size_t kMaxAreas = 16;
inline constexpr size_t kMaxBuildPropFiles = 16;
inline constexpr size_t kMaxBuildPropBytes = 1024 * 1024;
inline constexpr size_t kMaxPatches = 128;
inline constexpr size_t kMaxAreaBytes = 4 * 1024 * 1024;
inline constexpr size_t kPropertyValueBytes = 92;
inline constexpr size_t kPropertyNameOffset = 96;
inline constexpr uint32_t kLongPropertyFlag = 1u << 16;

// Candidate partition property files in init's load order plus common OEM paths.
// Symlinks are resolved and deduplicated by (device, inode) before inspection.
inline constexpr const char* kBuildPropPaths[] = {
    "/system/build.prop",
    "/system/etc/build.prop",
    "/system_ext/etc/build.prop",
    "/system_ext/build.prop",
    "/vendor/build.prop",
    "/vendor/etc/build.prop",
    "/vendor/default.prop",
    "/vendor/odm/etc/build.prop",
    "/vendor/odm/build.prop",
    "/odm/etc/build.prop",
    "/odm/build.prop",
    "/product/etc/build.prop",
    "/product/build.prop",
    "/system_dlkm/etc/build.prop",
    "/vendor_dlkm/etc/build.prop",
    "/odm_dlkm/etc/build.prop",
    "/mi_ext/etc/build.prop",
    "/my_product/build.prop",
    "/my_manifest/build.prop",
    "/default.prop",
    "/prop.default",
};

// The fixed short prop_info layout is checked against callback pointers at runtime.
// Names/trie offsets never move; only the 92-byte value union and serial change.
struct PropertyPatch {
    uint64_t recordOffset;
    uint32_t serial;
    char name[128];
    char expected[kPropertyValueBytes];
    char replacement[kPropertyValueBytes];
};

inline bool patchProperties(char* bytes, size_t size, const PropertyPatch* patches, size_t count) {
    if (!bytes || !patches || count == 0 || count > kMaxPatches) return false;
    for (size_t i = 0; i < count; ++i) {
        const auto& patch = patches[i];
        const size_t nameLength = strnlen(patch.name, sizeof(patch.name));
        const size_t oldLength = strnlen(patch.expected, sizeof(patch.expected));
        const size_t newLength = strnlen(patch.replacement, sizeof(patch.replacement));
        if (nameLength == sizeof(patch.name) || strncmp(patch.name, "ro.", 3) != 0 ||
            oldLength >= kPropertyValueBytes || newLength >= kPropertyValueBytes ||
            (patch.serial & (kLongPropertyFlag | 1u)) != 0 ||
            (patch.serial >> 24) != oldLength || patch.recordOffset % 4 != 0 ||
            patch.recordOffset > size || size - static_cast<size_t>(patch.recordOffset) <
                kPropertyNameOffset + nameLength + 1) return false;
        uint32_t actualSerial;
        memcpy(&actualSerial, bytes + patch.recordOffset, sizeof(actualSerial));
        if (actualSerial != patch.serial ||
            memcmp(bytes + patch.recordOffset + 4, patch.expected, oldLength + 1) != 0 ||
            memcmp(bytes + patch.recordOffset + kPropertyNameOffset, patch.name, nameLength + 1) != 0)
            return false;
        for (size_t j = 0; j < i; ++j) {
            const uint64_t start = patch.recordOffset;
            const uint64_t end = start + kPropertyNameOffset + nameLength + 1;
            const uint64_t otherStart = patches[j].recordOffset;
            const uint64_t otherEnd = otherStart + kPropertyNameOffset + strlen(patches[j].name) + 1;
            if (start < otherEnd && otherStart < end) return false;
        }
    }
    for (size_t i = 0; i < count; ++i) {
        const auto& patch = patches[i];
        const size_t length = strlen(patch.replacement);
        memset(bytes + patch.recordOffset + 4, 0, kPropertyValueBytes);
        memcpy(bytes + patch.recordOffset + 4, patch.replacement, length);
        const uint32_t serial = (patch.serial & 0x00ffffffu) | (static_cast<uint32_t>(length) << 24);
        memcpy(bytes + patch.recordOffset, &serial, sizeof(serial));
    }
    return true;
}

inline bool isPropertyAreaPath(const char* path) {
    constexpr char prefix[] = "/dev/__properties__/";
    if (path == nullptr || strncmp(path, prefix, sizeof(prefix) - 1) != 0) {
        return false;
    }
    const char* leaf = path + sizeof(prefix) - 1;
    return strncmp(leaf, "u:object_r:", 11) == 0 &&
           strchr(leaf, '/') == nullptr && strchr(leaf, ' ') == nullptr &&
           strchr(leaf, '\n') == nullptr && strchr(leaf, '\r') == nullptr;
}

inline bool isAllowedBuildPropPath(const char* path) {
    if (path == nullptr || path[0] != '/') return false;
    const size_t length = strnlen(path, 384);
    if (length == 0 || length >= 384 || path[length - 1] == '/') return false;
    for (size_t i = 0; i < length; ++i) {
        const char ch = path[i];
        if (ch == ' ' || ch == '\t' || ch == '\n' || ch == '\r') return false;
    }
    // Reject empty, ".", or ".." path segments: canonical paths never carry them.
    const char* cursor = path + 1;
    while (*cursor != '\0') {
        const char* slash = strchr(cursor, '/');
        const size_t segmentLength = slash ? static_cast<size_t>(slash - cursor) : strlen(cursor);
        if (segmentLength == 0 ||
            (segmentLength == 1 && cursor[0] == '.') ||
            (segmentLength == 2 && cursor[0] == '.' && cursor[1] == '.')) {
            return false;
        }
        cursor = slash ? slash + 1 : cursor + segmentLength;
    }
    if (strcmp(path, "/default.prop") == 0 || strcmp(path, "/prop.default") == 0 ||
        strcmp(path, "/build.prop") == 0) {
        return true;
    }
    constexpr const char* kPrefixes[] = {
        "/system/", "/system_ext/", "/vendor/", "/odm/", "/product/",
        "/system_dlkm/", "/vendor_dlkm/", "/odm_dlkm/",
        "/mi_ext/", "/my_product/", "/my_manifest/",
    };
    bool prefixMatched = false;
    for (const char* prefix : kPrefixes) {
        const size_t prefixLength = strlen(prefix);
        if (length > prefixLength && memcmp(path, prefix, prefixLength) == 0) {
            prefixMatched = true;
            break;
        }
    }
    if (!prefixMatched) return false;
    const char* leaf = strrchr(path, '/') + 1;
    const size_t leafLength = strlen(leaf);
    if (leafLength > 5 && memcmp(leaf + leafLength - 5, ".prop", 5) == 0) return true;
    if (leafLength > 8 && memcmp(leaf + leafLength - 8, ".default", 8) == 0) return true;
    return false;
}

struct BuildPropReplacement {
    const char* name;
    const char* value;
};

struct BuildPropAssignment {
    const char* keyBegin;
    size_t keyLength;
    const char* eqPos;
    const char* valueBegin;
    size_t valueLength;
};

inline bool buildPropLineIsCommentOrEmpty(const char* lineBegin, const char* contentEnd) {
    const char* p = lineBegin;
    while (p < contentEnd && (*p == ' ' || *p == '\t')) ++p;
    return p == contentEnd || *p == '#';
}

inline bool buildPropLineHasContinuation(const char* lineBegin, const char* contentEnd) {
    size_t backslashes = 0;
    while (contentEnd - backslashes > lineBegin &&
           contentEnd[-1 - static_cast<ptrdiff_t>(backslashes)] == '\\') {
        ++backslashes;
    }
    return (backslashes & 1u) != 0;
}

// Parses one logical build.prop line (without trailing \r/\n). Supports both "="
// and "?=" assignments while ignoring comments, empty lines and "import " rules.
inline bool parseBuildPropAssignment(const char* lineBegin, const char* contentEnd,
                                     BuildPropAssignment* out) {
    if (!lineBegin || !contentEnd || lineBegin >= contentEnd || !out) return false;
    const char* p = lineBegin;
    while (p < contentEnd && (*p == ' ' || *p == '\t')) ++p;
    if (p == contentEnd || *p == '#') return false;
    if (static_cast<size_t>(contentEnd - p) >= 7 && memcmp(p, "import", 6) == 0 &&
        (p[6] == ' ' || p[6] == '\t')) {
        return false;
    }
    const char* eq = static_cast<const char*>(memchr(p, '=', static_cast<size_t>(contentEnd - p)));
    if (!eq || eq == p) return false;
    const char* keyEnd = eq;
    while (keyEnd > p && (keyEnd[-1] == ' ' || keyEnd[-1] == '\t')) --keyEnd;
    if (keyEnd > p && keyEnd[-1] == '?') {
        --keyEnd;
        while (keyEnd > p && (keyEnd[-1] == ' ' || keyEnd[-1] == '\t')) --keyEnd;
    }
    if (keyEnd <= p) return false;
    const char* valBegin = eq + 1;
    const char* valEnd = contentEnd;
    while (valBegin < valEnd && (*valBegin == ' ' || *valBegin == '\t')) ++valBegin;
    while (valEnd > valBegin && (valEnd[-1] == ' ' || valEnd[-1] == '\t')) --valEnd;
    out->keyBegin = p;
    out->keyLength = static_cast<size_t>(keyEnd - p);
    out->eqPos = eq;
    out->valueBegin = valBegin;
    out->valueLength = static_cast<size_t>(valEnd - valBegin);
    return true;
}

}  // namespace maskcpu

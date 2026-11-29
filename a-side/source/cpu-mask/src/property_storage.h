// SPDX-License-Identifier: MIT
#pragma once

#include <stdint.h>
#include <stddef.h>

#include "property_rules.h"

namespace maskcpu {

struct AreaFile {
    uint64_t device;
    uint64_t inode;
    uint64_t size;
    char path[384];
};

struct Mapping {
    uintptr_t start;
    uintptr_t end;
    uint64_t offset;
    uint64_t inode;
    unsigned deviceMajor;
    unsigned deviceMinor;
    char permissions[5];
    char path[512];
};

bool parseMapping(const char* line, Mapping* mapping);
int copyPatchedSnapshot(int source, int destination, size_t size,
                        const PropertyPatch* properties, size_t propertyCount);
int bindReadOnlySnapshot(int snapshot, const char* source, const char* target);
int bindReadOnlySnapshotSet(const AreaFile* areas, const int* snapshots, size_t count,
                             size_t* failedArea = nullptr);
struct SharedViewStatus {
    uint32_t protocol;
    uint32_t appReady;
    uint32_t done;
    int32_t error;
};
bool waitForSharedFlag(const uint32_t* flag, unsigned timeoutMs);

struct SnapshotOpenStatus {
    size_t opened = 0;
    size_t skipped = 0;
    size_t failedArea = static_cast<size_t>(-1);
    const char* step = "none";
};

// Unmapped areas stay in the private filesystem view for future opens/exec.
// Only inherited mappings require a descriptor in the current security domain.
int openReadOnlySnapshots(const AreaFile* areas, size_t count, int* snapshots,
                          SnapshotOpenStatus* status = nullptr);
int remapSnapshots(const AreaFile* areas, const int* snapshots, size_t count);

enum class MountPropagationCheck {
    Isolated,
    Shared,
    MissingOrBad,
};

static_assert(kMaxBuildPropFiles <= kMaxAreas);

bool rewriteBuildPropContent(const char* input, size_t inputSize,
                             const BuildPropReplacement* replacements, size_t replacementCount,
                             char** output, size_t* outputSize, bool* changed);

MountPropagationCheck inspectCoveringMountPropagation(const char* mountInfoText,
                                                      const char* targetPath,
                                                      char* coveringMountPoint,
                                                      size_t capacity);
int detachPropertyMountPropagation(const AreaFile* areas, size_t count);

struct MountDetachPlan {
    char targets[kMaxBuildPropFiles + 1][512];
    size_t count;
};

int planBuildPropMountDetaches(const char* mountInfoText, const AreaFile* files, size_t count,
                               MountDetachPlan* plan);
bool verifyBuildPropMountIsolation(const char* mountInfoText, const AreaFile* files, size_t count);
int detachBuildPropMountPropagation(const AreaFile* files, size_t count);

}  // namespace maskcpu

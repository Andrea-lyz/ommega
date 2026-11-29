// SPDX-License-Identifier: MIT
#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif

#include "property_storage.h"

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/mount.h>
#include <sys/stat.h>
#include <sys/statvfs.h>
#include <sys/sysmacros.h>
#include <unistd.h>
#include <time.h>

namespace maskcpu {

bool parseMapping(const char* line, Mapping* mapping) {
    unsigned long start = 0, end = 0;
    unsigned long long offset = 0, inode = 0;
    int pathIndex = 0;
    *mapping = {};
    if (sscanf(line, "%lx-%lx %4s %llx %x:%x %llu %n", &start, &end,
               mapping->permissions, &offset, &mapping->deviceMajor,
               &mapping->deviceMinor, &inode, &pathIndex) != 7 || start >= end) {
        return false;
    }
    mapping->start = start;
    mapping->end = end;
    mapping->offset = offset;
    mapping->inode = inode;
    const size_t length = strcspn(line + pathIndex, "\r\n");
    if (length >= sizeof(mapping->path)) {
        return false;
    }
    memcpy(mapping->path, line + pathIndex, length);
    return true;
}

int copyPatchedSnapshot(int source, int destination, size_t size,
                        const PropertyPatch* properties, size_t propertyCount) {
    if (size == 0 || size > kMaxAreaBytes) {
        errno = EFBIG;
        return -1;
    }
    char* bytes = static_cast<char*>(malloc(size));
    char* comparison = static_cast<char*>(malloc(size));
    if (bytes == nullptr || comparison == nullptr) {
        free(bytes);
        free(comparison);
        errno = ENOMEM;
        return -1;
    }
    const auto readSource = [&](char* destinationBytes) {
        size_t read = 0;
        while (read < size) {
            const ssize_t result = pread(source, destinationBytes + read, size - read, read);
            if (result < 0 && errno == EINTR) continue;
            if (result <= 0) { if (result == 0) errno = EIO; return false; }
            read += static_cast<size_t>(result);
        }
        return true;
    };
    // Some CPU aliases share an area with mutable properties. Do not capture
    // bytes while property_service is updating that area's trie or values.
    bool stable = false;
    for (unsigned attempt = 0; attempt < 8; ++attempt) {
        if (!readSource(bytes)) break;
        usleep(1000);
        if (!readSource(comparison)) break;
        if (memcmp(bytes, comparison, size) == 0) { stable = true; break; }
        errno = EAGAIN;
    }
    const int readError = errno;
    free(comparison);
    if (!stable) {
        free(bytes);
        errno = readError;
        return -1;
    }
    if (!patchProperties(bytes, size, properties, propertyCount)) {
        free(bytes);
        errno = EINVAL;
        return -1;
    }
    if (ftruncate(destination, static_cast<off_t>(size)) != 0) {
        const int error = errno;
        free(bytes);
        errno = error;
        return -1;
    }
    size_t done = 0;
    while (done < size) {
        const ssize_t result = pwrite(destination, bytes + done, size - done, done);
        if (result < 0 && errno == EINTR) {
            continue;
        }
        if (result <= 0) {
            const int error = result == 0 ? EIO : errno;
            free(bytes);
            errno = error;
            return -1;
        }
        done += static_cast<size_t>(result);
    }
    free(bytes);
    return 0;
}

int bindReadOnlySnapshot(int snapshot, const char* source, const char* target) {
    struct stat descriptor{}, named{};
    if (fstat(snapshot, &descriptor) != 0 || stat(source, &named) != 0) {
        return -1;
    }
    if (!S_ISREG(descriptor.st_mode) || descriptor.st_dev != named.st_dev ||
        descriptor.st_ino != named.st_ino) {
        errno = ESTALE;
        return -1;
    }
    if (mount(source, target, nullptr, MS_BIND, nullptr) != 0) {
        return -1;
    }
    if (mount(nullptr, target, nullptr,
              MS_BIND | MS_REMOUNT | MS_RDONLY | MS_NOSUID | MS_NODEV | MS_NOEXEC,
              nullptr) != 0) {
        const int error = errno;
        umount2(target, MNT_DETACH);
        errno = error;
        return -2;
    }
    return 0;
}

bool waitForSharedFlag(const uint32_t* flag, unsigned timeoutMs) {
    timespec start{};
    if (clock_gettime(CLOCK_MONOTONIC, &start) != 0) return false;
    while (__atomic_load_n(flag, __ATOMIC_ACQUIRE) == 0) {
        timespec now{};
        if (clock_gettime(CLOCK_MONOTONIC, &now) != 0) return false;
        const int64_t elapsed = static_cast<int64_t>(now.tv_sec - start.tv_sec) * 1000000000LL +
            now.tv_nsec - start.tv_nsec;
        if (elapsed >= static_cast<int64_t>(timeoutMs) * 1000000LL) { errno = ETIMEDOUT; return false; }
        const timespec pause{0, 1000000};
        nanosleep(&pause, nullptr);
    }
    return true;
}

int bindReadOnlySnapshotSet(const AreaFile* areas, const int* snapshots, size_t count,
                             size_t* failedArea) {
    if (failedArea) *failedArea = static_cast<size_t>(-1);
    if (!areas || !snapshots || count > kMaxAreas) { errno = EINVAL; return -1; }
    size_t mounted = 0;
    for (; mounted < count; ++mounted) {
        // Keep the named snapshot until both specialization phases finish.
        // Resolve its descriptor to a regular path: mount(2) does not accept
        // every procfs magic-link reference across namespace transitions.
        char descriptor[64], source[512];
        snprintf(descriptor, sizeof(descriptor), "/proc/self/fd/%d", snapshots[mounted]);
        const ssize_t length = readlink(descriptor, source, sizeof(source) - 1);
        if (length < 0) break;
        if (static_cast<size_t>(length) == sizeof(source) - 1) { errno = ENAMETOOLONG; break; }
        source[length] = '\0';
        if (bindReadOnlySnapshot(snapshots[mounted], source, areas[mounted].path) != 0) break;
    }
    if (mounted == count) return 0;
    const int error = errno;
    if (failedArea) *failedArea = mounted;
    while (mounted > 0) umount2(areas[--mounted].path, MNT_DETACH);
    errno = error;
    return -1;
}

int openReadOnlySnapshots(const AreaFile* areas, size_t count, int* snapshots,
                          SnapshotOpenStatus* status) {
    SnapshotOpenStatus local{};
    if (!status) status = &local;
    *status = SnapshotOpenStatus{};
    if (!areas || !snapshots || count > kMaxAreas) {
        status->step = "arguments";
        errno = EINVAL;
        return -1;
    }
    for (size_t i = 0; i < count; ++i) snapshots[i] = -1;
    for (size_t i = 0; i < count; ++i) {
        if (areas[i].path[0] != '/' || strnlen(areas[i].path, sizeof(areas[i].path)) == sizeof(areas[i].path) ||
            areas[i].size == 0 || areas[i].size > kMaxAreaBytes) {
            status->step = "metadata";
            status->failedArea = i;
            errno = EINVAL;
            return -1;
        }
    }

    // Root can enumerate areas which zygote is forbidden to read (for example,
    // build_bootimage_prop on ColorOS). Do not open an area unless this process
    // actually inherited a mapping that must be replaced. The root-installed
    // readonly bind remains available to later opens under their normal policy.
    bool needed[kMaxAreas]{};
    FILE* maps = fopen("/proc/self/maps", "re");
    if (!maps) { status->step = "maps-open"; return -1; }
    char* line = nullptr;
    size_t capacity = 0;
    while (getline(&line, &capacity, maps) >= 0) {
        Mapping mapping{};
        if (!parseMapping(line, &mapping)) continue;
        for (size_t i = 0; i < count; ++i) {
            if (mapping.inode == areas[i].inode &&
                mapping.deviceMajor == major(static_cast<dev_t>(areas[i].device)) &&
                mapping.deviceMinor == minor(static_cast<dev_t>(areas[i].device))) needed[i] = true;
        }
    }
    const bool readFailed = ferror(maps) != 0;
    free(line);
    fclose(maps);
    if (readFailed) { status->step = "maps-read"; errno = EIO; return -1; }

    int error = 0;
    for (size_t i = 0; i < count; ++i) {
        if (!needed[i]) { ++status->skipped; continue; }
        status->failedArea = i;
        status->step = "open";
        snapshots[i] = open(areas[i].path, O_RDONLY | O_CLOEXEC | O_NOFOLLOW);
        if (snapshots[i] < 0) { error = errno; break; }
        struct stat info{};
        struct statvfs filesystem{};
        status->step = "fstat";
        if (fstat(snapshots[i], &info) != 0) { error = errno; break; }
        status->step = "file-layout";
        if (!S_ISREG(info.st_mode) || static_cast<uint64_t>(info.st_size) != areas[i].size) {
            error = EINVAL; break;
        }
        status->step = "snapshot-inode";
        if (static_cast<uint64_t>(info.st_dev) == areas[i].device &&
            static_cast<uint64_t>(info.st_ino) == areas[i].inode) { error = ESTALE; break; }
        status->step = "fstatvfs";
        if (fstatvfs(snapshots[i], &filesystem) != 0) { error = errno; break; }
        status->step = "readonly-mount";
        if (!(filesystem.f_flag & ST_RDONLY)) { error = EACCES; break; }
        ++status->opened;
    }
    if (error) {
        for (size_t i = 0; i < count; ++i) {
            if (snapshots[i] >= 0) close(snapshots[i]);
            snapshots[i] = -1;
        }
        errno = error;
        return -1;
    }
    status->failedArea = static_cast<size_t>(-1);
    status->step = "none";
    return 0;
}

int remapSnapshots(const AreaFile* areas, const int* snapshots, size_t count) {
    FILE* maps = fopen("/proc/self/maps", "re");
    if (maps == nullptr) {
        return -1;
    }
    char* line = nullptr;
    size_t capacity = 0;
    int remapped = 0;
    int error = 0;
    while (getline(&line, &capacity, maps) >= 0) {
        Mapping mapping{};
        if (!parseMapping(line, &mapping)) {
            continue;
        }
        for (size_t i = 0; i < count; ++i) {
            if (mapping.inode != areas[i].inode ||
                mapping.deviceMajor != major(static_cast<dev_t>(areas[i].device)) ||
                mapping.deviceMinor != minor(static_cast<dev_t>(areas[i].device))) {
                continue;
            }
            // An inaccessible area may be skipped only when it has no cached
            // mapping. Never silently leave an inherited original mapping live.
            if (snapshots[i] < 0) { error = EBADF; break; }
            const size_t length = mapping.end - mapping.start;
            if (mapping.permissions[0] != 'r' || mapping.permissions[1] != '-' ||
                mapping.permissions[2] != '-' || mapping.offset > areas[i].size ||
                length > areas[i].size - mapping.offset) {
                error = EINVAL;
                break;
            }
            void* address = reinterpret_cast<void*>(mapping.start);
            if (mmap(address, length, PROT_READ, MAP_SHARED | MAP_FIXED,
                     snapshots[i], static_cast<off_t>(mapping.offset)) == MAP_FAILED) {
                error = errno;
                break;
            }
            ++remapped;
        }
        if (error != 0) {
            break;
        }
    }
    if (ferror(maps) && error == 0) {
        error = EIO;
    }
    free(line);
    fclose(maps);
    if (error != 0) {
        errno = error;
        return -1;
    }
    return remapped;
}

namespace {

// Whitespace-separated token range inside a mountinfo line: [begin, end).
struct MountInfoToken {
    const char* begin;
    const char* end;
};

MountInfoToken nextMountInfoToken(const char* cursor, const char* lineEnd) {
    while (cursor < lineEnd && (*cursor == ' ' || *cursor == '\t')) ++cursor;
    const char* begin = cursor;
    while (cursor < lineEnd && *cursor != ' ' && *cursor != '\t') ++cursor;
    return {begin, cursor};
}

bool tokenEquals(const MountInfoToken& token, const char* text) {
    const size_t length = strlen(text);
    return static_cast<size_t>(token.end - token.begin) == length &&
           memcmp(token.begin, text, length) == 0;
}

// A shared peer-group token is exactly "shared:" followed by decimal digits.
bool isSharedToken(const MountInfoToken& token) {
    constexpr char prefix[] = "shared:";
    constexpr size_t prefixLength = sizeof(prefix) - 1;
    if (static_cast<size_t>(token.end - token.begin) <= prefixLength ||
        memcmp(token.begin, prefix, prefixLength) != 0) {
        return false;
    }
    for (const char* digit = token.begin + prefixLength; digit < token.end; ++digit) {
        if (*digit < '0' || *digit > '9') return false;
    }
    return true;
}

bool coversTargetPath(const MountInfoToken& mountPoint, const char* targetPath) {
    const size_t mountLength = static_cast<size_t>(mountPoint.end - mountPoint.begin);
    if (mountLength == 1 && mountPoint.begin[0] == '/') return true;
    if (strncmp(mountPoint.begin, targetPath, mountLength) != 0) return false;
    return targetPath[mountLength] == '\0' || targetPath[mountLength] == '/';
}

bool isUnderDevMount(const char* mountPoint) {
    return strcmp(mountPoint, "/dev") == 0 || strncmp(mountPoint, "/dev/", 5) == 0;
}

}  // namespace

MountPropagationCheck inspectCoveringMountPropagation(const char* mountInfoText,
                                                      const char* targetPath,
                                                      char* coveringMountPoint,
                                                      size_t capacity) {
    if (coveringMountPoint != nullptr && capacity > 0) coveringMountPoint[0] = '\0';
    if (mountInfoText == nullptr || targetPath == nullptr || targetPath[0] != '/' ||
        coveringMountPoint == nullptr || capacity == 0) {
        return MountPropagationCheck::MissingOrBad;
    }

    size_t bestLength = 0;
    bool bestShared = false;
    bool found = false;
    const char* bestBegin = nullptr;

    const char* cursor = mountInfoText;
    while (*cursor != '\0') {
        const char* lineEnd = cursor;
        while (*lineEnd != '\0' && *lineEnd != '\n') ++lineEnd;
        const char* contentEnd = lineEnd;
        if (contentEnd > cursor && contentEnd[-1] == '\r') --contentEnd;

        if (contentEnd > cursor) {
            // Six mandatory fields, then optional propagation tags, then "-"
            // and at least fs_type, source and super options.
            MountInfoToken fields[6];
            const char* position = cursor;
            bool malformed = false;
            for (auto& field : fields) {
                field = nextMountInfoToken(position, contentEnd);
                position = field.end;
                if (field.begin == field.end) { malformed = true; break; }
            }
            bool shared = false;
            bool separator = false;
            size_t trailing = 0;
            if (!malformed) {
                while (position < contentEnd) {
                    const MountInfoToken token = nextMountInfoToken(position, contentEnd);
                    position = token.end;
                    if (token.begin == token.end) break;
                    if (!separator) {
                        if (tokenEquals(token, "-")) {
                            separator = true;
                        } else if (isSharedToken(token)) {
                            shared = true;
                        }
                    } else {
                        ++trailing;
                    }
                }
                if (!separator || trailing < 3) malformed = true;
            }
            if (malformed) return MountPropagationCheck::MissingOrBad;

            const MountInfoToken& mountPoint = fields[4];
            const size_t mountLength = static_cast<size_t>(mountPoint.end - mountPoint.begin);
            if (coversTargetPath(mountPoint, targetPath) && mountLength >= bestLength) {
                found = true;
                bestLength = mountLength;
                bestBegin = mountPoint.begin;
                bestShared = shared;
            }
        }

        cursor = *lineEnd == '\n' ? lineEnd + 1 : lineEnd;
    }

    if (!found || bestLength >= capacity) return MountPropagationCheck::MissingOrBad;
    memcpy(coveringMountPoint, bestBegin, bestLength);
    coveringMountPoint[bestLength] = '\0';
    return bestShared ? MountPropagationCheck::Shared : MountPropagationCheck::Isolated;
}

namespace {

constexpr size_t kMountInfoLimit = 8u * 1024u * 1024u;

void freeMountInfo(char* buffer) { free(buffer); }

// Reads mountinfo fully into a heap buffer; nullptr on error with errno set.
char* readMountInfo() {
    FILE* source = fopen("/proc/self/mountinfo", "re");
    if (source == nullptr) return nullptr;
    size_t capacity = 64u * 1024u, length = 0;
    char* buffer = static_cast<char*>(malloc(capacity));
    if (buffer == nullptr) {
        fclose(source);
        errno = ENOMEM;
        return nullptr;
    }
    int error = 0;
    for (;;) {
        if (length + 4096 + 1 > capacity) {
            if (capacity >= kMountInfoLimit) { error = EFBIG; break; }
            capacity = capacity * 2 > kMountInfoLimit ? kMountInfoLimit : capacity * 2;
            char* grown = static_cast<char*>(realloc(buffer, capacity));
            if (grown == nullptr) { error = ENOMEM; break; }
            buffer = grown;
        }
        const size_t chunk = fread(buffer + length, 1, capacity - length - 1, source);
        length += chunk;
        if (chunk == 0) {
            if (ferror(source)) error = EIO;
            break;
        }
    }
    fclose(source);
    if (error != 0 || length + 1 >= kMountInfoLimit) {
        free(buffer);
        errno = error != 0 ? error : EFBIG;
        return nullptr;
    }
    buffer[length] = '\0';
    return buffer;
}

int detachOneMount(const char* mountInfo, const char* targetPath, char* covering,
                   size_t coveringCapacity) {
    const MountPropagationCheck check =
        inspectCoveringMountPropagation(mountInfo, targetPath, covering, coveringCapacity);
    if (check == MountPropagationCheck::MissingOrBad || !isUnderDevMount(covering)) {
        errno = EPERM;
        return -1;
    }
    if (strcmp(covering, "/dev") != 0 &&
        mount(nullptr, covering, nullptr, MS_SLAVE, nullptr) != 0) {
        return -1;
    }
    return 0;
}

}  // namespace

// Non-recursive MS_SLAVE detaches only the mountpoints the property binds
// touch: propagation can never reach the host or sibling namespaces, while the
// master peer-group tags of /dev and unrelated /dev/* submounts survive.
int detachPropertyMountPropagation(const AreaFile* areas, size_t count) {
    if (count > kMaxAreas || (count != 0 && areas == nullptr)) {
        errno = EINVAL;
        return -1;
    }
    for (size_t i = 0; i < count; ++i) {
        if (!isPropertyAreaPath(areas[i].path)) {
            errno = EINVAL;
            return -1;
        }
    }

    char* mountInfo = readMountInfo();
    if (mountInfo == nullptr) return -1;

    int error = 0;
    char covering[512];
    char propertiesCovering[512];
    propertiesCovering[0] = '\0';
    do {
        // The /dev mount itself must be the covering mount; a missing or
        // nested mount means the namespace layout is not what binds expect.
        const MountPropagationCheck devCheck =
            inspectCoveringMountPropagation(mountInfo, "/dev", covering, sizeof(covering));
        if (devCheck == MountPropagationCheck::MissingOrBad || strcmp(covering, "/dev") != 0) {
            error = ENOENT;
            break;
        }
        if (mount(nullptr, "/dev", nullptr, MS_SLAVE, nullptr) != 0) {
            error = errno;
            break;
        }
        if (detachOneMount(mountInfo, "/dev/__properties__", propertiesCovering,
                           sizeof(propertiesCovering)) != 0) {
            error = errno;
            break;
        }
        for (size_t i = 0; i < count; ++i) {
            char areaCovering[512];
            const MountPropagationCheck areaCheck = inspectCoveringMountPropagation(
                mountInfo, areas[i].path, areaCovering, sizeof(areaCovering));
            if (areaCheck == MountPropagationCheck::MissingOrBad || !isUnderDevMount(areaCovering)) {
                error = EPERM;
                break;
            }
            if (strcmp(areaCovering, "/dev") != 0 &&
                strcmp(areaCovering, propertiesCovering) != 0 &&
                mount(nullptr, areaCovering, nullptr, MS_SLAVE, nullptr) != 0) {
                error = errno;
                break;
            }
        }
        if (error != 0) break;
    } while (false);
    freeMountInfo(mountInfo);
    if (error != 0) {
        errno = error;
        return -1;
    }

    // Fail closed: re-read the live table and require every covering mount to
    // be isolated before any bind is attempted.
    mountInfo = readMountInfo();
    if (mountInfo == nullptr) return -1;
    do {
        if (inspectCoveringMountPropagation(mountInfo, "/dev", covering, sizeof(covering)) !=
                MountPropagationCheck::Isolated ||
            strcmp(covering, "/dev") != 0) {
            error = EPERM;
            break;
        }
        if (inspectCoveringMountPropagation(mountInfo, "/dev/__properties__", covering,
                                            sizeof(covering)) != MountPropagationCheck::Isolated ||
            !isUnderDevMount(covering)) {
            error = EPERM;
            break;
        }
        for (size_t i = 0; i < count; ++i) {
            if (inspectCoveringMountPropagation(mountInfo, areas[i].path, covering,
                                                sizeof(covering)) != MountPropagationCheck::Isolated ||
                !isUnderDevMount(covering)) {
                error = EPERM;
                break;
            }
        }
    } while (false);
    freeMountInfo(mountInfo);
    if (error != 0) {
        errno = error;
        return -1;
    }
    return 0;
}

namespace {

constexpr size_t kMaxRewrittenBuildPropBytes = kMaxBuildPropBytes * 2;

bool appendBytes(char** buffer, size_t* length, size_t* capacity,
                 const char* data, size_t count) {
    if (count == 0) return true;
    if (count > kMaxRewrittenBuildPropBytes || *length > kMaxRewrittenBuildPropBytes - count) {
        errno = EFBIG;
        return false;
    }
    const size_t needed = *length + count + 1;
    if (needed > *capacity) {
        size_t nextCapacity = *capacity ? *capacity : 4096;
        while (nextCapacity < needed) {
            if (nextCapacity >= kMaxRewrittenBuildPropBytes + 1) {
                nextCapacity = kMaxRewrittenBuildPropBytes + 1;
                break;
            }
            nextCapacity = nextCapacity > (kMaxRewrittenBuildPropBytes + 1) / 2
                ? kMaxRewrittenBuildPropBytes + 1
                : nextCapacity * 2;
        }
        char* grown = static_cast<char*>(realloc(*buffer, nextCapacity));
        if (grown == nullptr) {
            errno = ENOMEM;
            return false;
        }
        *buffer = grown;
        *capacity = nextCapacity;
    }
    memcpy(*buffer + *length, data, count);
    *length += count;
    return true;
}

const BuildPropReplacement* findBuildPropReplacement(const BuildPropReplacement* replacements,
                                                     size_t replacementCount,
                                                     const char* keyBegin, size_t keyLength) {
    for (size_t i = 0; i < replacementCount; ++i) {
        const size_t candidateLength = strlen(replacements[i].name);
        if (candidateLength == keyLength && memcmp(replacements[i].name, keyBegin, keyLength) == 0) {
            return &replacements[i];
        }
    }
    return nullptr;
}

bool addUniqueDetachTarget(MountDetachPlan* plan, const char* target) {
    for (size_t i = 0; i < plan->count; ++i) {
        if (strcmp(plan->targets[i], target) == 0) return true;
    }
    const size_t length = strlen(target);
    if (plan->count >= kMaxBuildPropFiles + 1 || length >= sizeof(plan->targets[0])) {
        return false;
    }
    memcpy(plan->targets[plan->count], target, length + 1);
    ++plan->count;
    return true;
}

}  // namespace

bool rewriteBuildPropContent(const char* input, size_t inputSize,
                             const BuildPropReplacement* replacements, size_t replacementCount,
                             char** output, size_t* outputSize, bool* changed) {
    if (output == nullptr || outputSize == nullptr || changed == nullptr) {
        errno = EINVAL;
        return false;
    }
    *output = nullptr;
    *outputSize = 0;
    *changed = false;
    if ((inputSize > 0 && input == nullptr) || inputSize > kMaxBuildPropBytes ||
        (replacementCount > 0 && replacements == nullptr)) {
        errno = EINVAL;
        return false;
    }
    for (size_t i = 0; i < replacementCount; ++i) {
        if (replacements[i].name == nullptr || strncmp(replacements[i].name, "ro.", 3) != 0 ||
            replacements[i].name[3] == '\0' || replacements[i].value == nullptr ||
            strchr(replacements[i].value, '\n') != nullptr ||
            strchr(replacements[i].value, '\r') != nullptr) {
            errno = EINVAL;
            return false;
        }
    }
    if (inputSize == 0) return true;
    if (memchr(input, '\0', inputSize) != nullptr) {
        errno = EINVAL;
        return false;
    }
    if (replacementCount == 0) return true;

    size_t capacity = inputSize + 256;
    if (capacity > kMaxRewrittenBuildPropBytes + 1) capacity = kMaxRewrittenBuildPropBytes + 1;
    char* buffer = static_cast<char*>(malloc(capacity));
    if (buffer == nullptr) {
        errno = ENOMEM;
        return false;
    }
    size_t length = 0;
    bool anyChanged = false;

    const char* cursor = input;
    const char* const end = input + inputSize;
    while (cursor < end) {
        const char* lineEnd = static_cast<const char*>(
            memchr(cursor, '\n', static_cast<size_t>(end - cursor)));
        const char* nextCursor = lineEnd ? lineEnd + 1 : end;
        const char* contentEnd = lineEnd ? lineEnd : end;
        if (contentEnd > cursor && contentEnd[-1] == '\r') --contentEnd;

        const bool commentOrEmpty = buildPropLineIsCommentOrEmpty(cursor, contentEnd);
        const char* blockEnd = nextCursor;
        const char* lastContentEnd = contentEnd;
        bool hadContinuation = false;
        if (!commentOrEmpty && buildPropLineHasContinuation(cursor, contentEnd)) {
            hadContinuation = true;
            while (blockEnd < end) {
                const char* contBegin = blockEnd;
                const char* contLineEnd = static_cast<const char*>(
                    memchr(contBegin, '\n', static_cast<size_t>(end - contBegin)));
                const char* contNext = contLineEnd ? contLineEnd + 1 : end;
                const char* contContentEnd = contLineEnd ? contLineEnd : end;
                if (contContentEnd > contBegin && contContentEnd[-1] == '\r') --contContentEnd;
                blockEnd = contNext;
                lastContentEnd = contContentEnd;
                if (!buildPropLineHasContinuation(contBegin, contContentEnd)) break;
            }
        }

        BuildPropAssignment assignment{};
        const BuildPropReplacement* replacement = nullptr;
        if (!commentOrEmpty && parseBuildPropAssignment(cursor, contentEnd, &assignment)) {
            replacement = findBuildPropReplacement(replacements, replacementCount,
                                                   assignment.keyBegin, assignment.keyLength);
        }

        bool copied = false;
        if (replacement != nullptr) {
            const size_t replacementLength = strlen(replacement->value);
            const bool alreadyMatches = !hadContinuation &&
                assignment.valueLength == replacementLength &&
                memcmp(assignment.valueBegin, replacement->value, replacementLength) == 0;
            if (!alreadyMatches) {
                copied = appendBytes(&buffer, &length, &capacity, cursor,
                                     static_cast<size_t>(assignment.eqPos - cursor) + 1) &&
                         appendBytes(&buffer, &length, &capacity, replacement->value,
                                     replacementLength) &&
                         appendBytes(&buffer, &length, &capacity, lastContentEnd,
                                     static_cast<size_t>(blockEnd - lastContentEnd));
                anyChanged = true;
            } else {
                copied = appendBytes(&buffer, &length, &capacity, cursor,
                                     static_cast<size_t>(blockEnd - cursor));
            }
        } else {
            copied = appendBytes(&buffer, &length, &capacity, cursor,
                                 static_cast<size_t>(blockEnd - cursor));
        }

        if (!copied) {
            const int error = errno;
            free(buffer);
            errno = error;
            return false;
        }
        cursor = blockEnd;
    }

    if (!anyChanged) {
        free(buffer);
        return true;
    }
    buffer[length] = '\0';
    *output = buffer;
    *outputSize = length;
    *changed = true;
    return true;
}

int planBuildPropMountDetaches(const char* mountInfoText, const AreaFile* files, size_t count,
                               MountDetachPlan* plan) {
    if (plan == nullptr) {
        errno = EINVAL;
        return -1;
    }
    plan->count = 0;
    if (count == 0) return 0;
    if (mountInfoText == nullptr || files == nullptr || count > kMaxBuildPropFiles) {
        errno = EINVAL;
        return -1;
    }
    for (size_t i = 0; i < count; ++i) {
        if (!isAllowedBuildPropPath(files[i].path)) {
            errno = EINVAL;
            return -1;
        }
    }

    char covering[512];
    const MountPropagationCheck devCheck =
        inspectCoveringMountPropagation(mountInfoText, "/dev", covering, sizeof(covering));
    if (devCheck == MountPropagationCheck::MissingOrBad || strcmp(covering, "/dev") != 0) {
        errno = ENOENT;
        return -1;
    }
    if (devCheck == MountPropagationCheck::Shared && !addUniqueDetachTarget(plan, "/dev")) {
        errno = E2BIG;
        return -1;
    }

    for (size_t i = 0; i < count; ++i) {
        const MountPropagationCheck check =
            inspectCoveringMountPropagation(mountInfoText, files[i].path, covering, sizeof(covering));
        if (check == MountPropagationCheck::MissingOrBad || isUnderDevMount(covering)) {
            errno = EPERM;
            return -1;
        }
        if (check == MountPropagationCheck::Shared && !addUniqueDetachTarget(plan, covering)) {
            errno = E2BIG;
            return -1;
        }
    }
    return 0;
}

bool verifyBuildPropMountIsolation(const char* mountInfoText, const AreaFile* files, size_t count) {
    if (count == 0) return true;
    if (mountInfoText == nullptr || files == nullptr || count > kMaxBuildPropFiles) return false;
    char covering[512];
    if (inspectCoveringMountPropagation(mountInfoText, "/dev", covering, sizeof(covering)) !=
            MountPropagationCheck::Isolated ||
        strcmp(covering, "/dev") != 0) {
        return false;
    }
    for (size_t i = 0; i < count; ++i) {
        if (!isAllowedBuildPropPath(files[i].path)) return false;
        if (inspectCoveringMountPropagation(mountInfoText, files[i].path, covering,
                                            sizeof(covering)) != MountPropagationCheck::Isolated ||
            isUnderDevMount(covering)) {
            return false;
        }
    }
    return true;
}

// Detaches only shared covering mounts for build.prop bind targets using
// non-recursive MS_SLAVE, leaving already-isolated mounts and all unrelated
// child mounts untouched so peer-group continuity is preserved.
int detachBuildPropMountPropagation(const AreaFile* files, size_t count) {
    if (count == 0) return 0;
    if (files == nullptr || count > kMaxBuildPropFiles) {
        errno = EINVAL;
        return -1;
    }
    char* mountInfo = readMountInfo();
    if (mountInfo == nullptr) return -1;

    MountDetachPlan plan{};
    const int planned = planBuildPropMountDetaches(mountInfo, files, count, &plan);
    const int planError = errno;
    freeMountInfo(mountInfo);
    if (planned != 0) {
        errno = planError;
        return -1;
    }

    for (size_t i = 0; i < plan.count; ++i) {
        if (mount(nullptr, plan.targets[i], nullptr, MS_SLAVE, nullptr) != 0) {
            return -1;
        }
    }

    // Fail closed: re-read mountinfo and verify /dev and every build.prop
    // covering mount are isolated before attempting any bind mount.
    mountInfo = readMountInfo();
    if (mountInfo == nullptr) return -1;
    const bool isolated = verifyBuildPropMountIsolation(mountInfo, files, count);
    freeMountInfo(mountInfo);
    if (!isolated) {
        errno = EPERM;
        return -1;
    }
    return 0;
}

}  // namespace maskcpu

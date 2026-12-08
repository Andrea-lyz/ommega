// SPDX-License-Identifier: MIT
#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif

#include "property_view.h"
#include "property_storage.h"
#include "identity_profile.h"
#include "runtime_profile.h"

#include <android/log.h>
#include <ctype.h>
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <poll.h>
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mount.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/sysmacros.h>
#include <sys/system_properties.h>
#include <sys/time.h>
#include <sys/wait.h>
#include <sys/xattr.h>
#include <time.h>
#include <unistd.h>

namespace maskcpu {
namespace {

constexpr char kTag[] = "MaskCPU";
constexpr uint32_t kProtocol = 0x4d435041;  // MCPA: scoped relay/local mode, pidfd namespace entry, post shared-memory coordination

struct ScopeRequest { uint32_t protocol; int32_t pid; uint32_t uid; char package[256]; };
struct ScopeReply { uint32_t protocol; int32_t error; uint32_t debugLog; uint32_t mode; uint32_t usePidfdSetns; RuntimeProfile profile; };
bool gAppDebugLogEnabled = false;
bool gLocalHostAttestManufacturerLong = false;
char gLocalHostAttestManufacturer[PROP_VALUE_MAX]{};

void captureLongProperty(void* cookie, const char*, const char* value, uint32_t serial) {
    auto* longProperty = static_cast<bool*>(cookie);
    *longProperty = (serial & kLongPropertyFlag) != 0 || strlen(value) >= kPropertyValueBytes;
}

void captureHostIdentity() {
    if (kViewMode == ViewMode::LocalManufacturer) {
        __system_property_get("ro.product.manufacturer", kHostValues[3]);
        gLocalHostAttestManufacturerLong = false;
        gLocalHostAttestManufacturer[0] = '\0';
        if (const prop_info* property = __system_property_find("ro.product.manufacturer_for_attestation")) {
            __system_property_read_callback(property, captureLongProperty, &gLocalHostAttestManufacturerLong);
            if (!gLocalHostAttestManufacturerLong) {
                __system_property_get("ro.product.manufacturer_for_attestation", gLocalHostAttestManufacturer);
            }
        }
        return;
    }
    for (size_t i = 0; i < kIdentityCount; ++i) {
        char key[80];
        snprintf(key, sizeof(key), "ro.product.%s", kIdentity[i].property);
        __system_property_get(key, kHostValues[i]);
    }
    for (size_t i = 0; i < kDirectCount; ++i) __system_property_get(kDirectProperties[i].property, kHostValues[5 + i]);
}

struct NamespaceId { uint64_t device; uint64_t inode; };
struct Request {
    uint32_t protocol;
    int32_t pid;
    uint32_t uid;
    NamespaceId parentNamespace;
};
struct Reply {
    uint32_t protocol;
    int32_t error;
    uint32_t count;
    uint32_t patches;
    AreaFile areas[kMaxAreas];
};
struct AreaPlan {
    AreaFile file;
    PropertyPatch properties[kMaxPatches];
    size_t count;
};
struct Plan {
    AreaPlan areas[kMaxAreas];
    size_t count;
    size_t patches;
    int error;
    bool modelFound;
    uint32_t identityFound;
    unsigned skippedAliases;
    bool directFound[kDirectCount];
    bool localAttestManufacturerFound;
};

struct PropertyContext { Plan* plan; const prop_info* property; };

class Fd {
public:
    explicit Fd(int value = -1) : value_(value) {}
    ~Fd() { if (value_ >= 0) close(value_); }
    Fd(const Fd&) = delete;
    Fd& operator=(const Fd&) = delete;
    int get() const { return value_; }
    int release() { const int value = value_; value_ = -1; return value; }
    void reset(int value = -1) {
        if (value_ == value) return;
        if (value_ >= 0) close(value_);
        value_ = value;
    }
private:
    int value_;
};

class StatusPage {
public:
    explicit StatusPage(int fd) {
        struct stat info{};
        if (fstat(fd, &info) != 0) return;
        if (!S_ISREG(info.st_mode) || info.st_size != sysconf(_SC_PAGESIZE)) { errno = EINVAL; return; }
        size_ = static_cast<size_t>(info.st_size);
        void* page = mmap(nullptr, size_, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
        if (page != MAP_FAILED) page_ = static_cast<SharedViewStatus*>(page);
    }
    ~StatusPage() { if (page_) munmap(page_, size_); }
    SharedViewStatus* get() const { return page_; }
    void* release() { void* page = page_; page_ = nullptr; return page; }
private:
    SharedViewStatus* page_ = nullptr;
    size_t size_ = 0;
};

bool transferBytes(int socket, void* data, size_t size, bool sending) {
    char* bytes = static_cast<char*>(data);
    size_t done = 0;
    while (done < size) {
        const ssize_t result = sending
            ? send(socket, bytes + done, size - done, MSG_NOSIGNAL)
            : recv(socket, bytes + done, size - done, 0);
        if (result < 0 && errno == EINTR) continue;
        if (result <= 0) { if (result == 0) errno = EPIPE; return false; }
        done += static_cast<size_t>(result);
    }
    return true;
}

void socketTimeout(int socket) {
    const timeval timeout{10, 0};
    setsockopt(socket, SOL_SOCKET, SO_RCVTIMEO, &timeout, sizeof(timeout));
    setsockopt(socket, SOL_SOCKET, SO_SNDTIMEO, &timeout, sizeof(timeout));
}

bool sendPacket(int socket, void* packet, size_t size, const int* fds,
                 size_t count, bool includeCredentials = false) {
    if (count > kMaxAreas) { errno = EINVAL; return false; }
    alignas(cmsghdr) char control[CMSG_SPACE(sizeof(int) * kMaxAreas) +
                                   CMSG_SPACE(sizeof(ucred))]{};
    iovec io{packet, size};
    msghdr message{};
    message.msg_iov = &io;
    message.msg_iovlen = 1;
    if (count != 0 || includeCredentials) {
        message.msg_control = control;
        message.msg_controllen = (count ? CMSG_SPACE(count * sizeof(int)) : 0) +
            (includeCredentials ? CMSG_SPACE(sizeof(ucred)) : 0);
        cmsghdr* header = CMSG_FIRSTHDR(&message);
        if (count != 0) {
            header->cmsg_level = SOL_SOCKET;
            header->cmsg_type = SCM_RIGHTS;
            header->cmsg_len = CMSG_LEN(count * sizeof(int));
            memcpy(CMSG_DATA(header), fds, count * sizeof(int));
            if (includeCredentials) header = CMSG_NXTHDR(&message, header);
        }
        if (includeCredentials) {
            header->cmsg_level = SOL_SOCKET;
            header->cmsg_type = SCM_CREDENTIALS;
            header->cmsg_len = CMSG_LEN(sizeof(ucred));
            const ucred credentials{getpid(), getuid(), getgid()};
            memcpy(CMSG_DATA(header), &credentials, sizeof(credentials));
        }
    }
    ssize_t sent;
    do { sent = sendmsg(socket, &message, MSG_NOSIGNAL); } while (sent < 0 && errno == EINTR);
    if (sent <= 0) { if (sent == 0) errno = EPIPE; return false; }
    return transferBytes(socket, static_cast<char*>(packet) + sent, size - sent, true);
}

bool receivePacket(int socket, void* packet, size_t size, int* fds,
                    size_t* count, ucred* credentials = nullptr) {
    *count = 0;
    if (credentials) *credentials = {};
    alignas(cmsghdr) char control[CMSG_SPACE(sizeof(int) * kMaxAreas) +
                                   CMSG_SPACE(sizeof(ucred))]{};
    iovec io{packet, size};
    msghdr message{};
    message.msg_iov = &io;
    message.msg_iovlen = 1;
    message.msg_control = control;
    message.msg_controllen = sizeof(control);
    ssize_t received;
    do { received = recvmsg(socket, &message, MSG_WAITALL | MSG_CMSG_CLOEXEC); }
    while (received < 0 && errno == EINTR);
    if (received <= 0) { if (received == 0) errno = EPIPE; return false; }
    bool valid = !(message.msg_flags & (MSG_CTRUNC | MSG_TRUNC));
    for (cmsghdr* header = CMSG_FIRSTHDR(&message); header;
         header = CMSG_NXTHDR(&message, header)) {
        if (header->cmsg_level != SOL_SOCKET) continue;
        if (header->cmsg_len < CMSG_LEN(0)) { valid = false; continue; }
        if (header->cmsg_type == SCM_RIGHTS) {
            const size_t n = (header->cmsg_len - CMSG_LEN(0)) / sizeof(int);
            const int* values = reinterpret_cast<const int*>(CMSG_DATA(header));
            for (size_t i = 0; i < n; ++i) {
                if (*count < kMaxAreas) fds[(*count)++] = values[i];
                else { close(values[i]); valid = false; }
            }
        } else if (header->cmsg_type == SCM_CREDENTIALS && credentials &&
                   header->cmsg_len == CMSG_LEN(sizeof(ucred))) {
            memcpy(credentials, CMSG_DATA(header), sizeof(ucred));
        }
    }
    if (!valid) {
        __android_log_print(ANDROID_LOG_ERROR, kTag, "companion IPC control truncated: flags=0x%x fds=%zu",
                            message.msg_flags, *count);
        errno = EPROTO;
        return false;
    }
    return transferBytes(socket, static_cast<char*>(packet) + received,
                         size - received, false);
}

bool namespaceId(int descriptor, NamespaceId* id) {
    struct stat info{};
    if (fstat(descriptor, &info) != 0) return false;
    *id = {static_cast<uint64_t>(info.st_dev), static_cast<uint64_t>(info.st_ino)};
    return true;
}

bool currentNamespaceId(int ownNsDir, NamespaceId* id) {
    struct stat info{};
    if (fstatat(ownNsDir, "mnt", &info, 0) != 0) return false;
    *id = {static_cast<uint64_t>(info.st_dev), static_cast<uint64_t>(info.st_ino)};
    return true;
}

bool sameNamespace(const NamespaceId& a, const NamespaceId& b) {
    return a.device == b.device && a.inode == b.inode;
}

bool supportsPidfdMountNamespace() {
    Fd selfPid(static_cast<int>(syscall(__NR_pidfd_open, getpid(), 0)));
    return selfPid.get() >= 0 && setns(selfPid.get(), CLONE_NEWNS) == 0;
}

// Legacy fallback (< Linux 5.8): open the thread-level procfs entry instead of
// /proc/<pid>/ns/mnt so the process-level /proc/<pid>/ns/mnt symlink inode is
// never instantiated prematurely in procfs dcache.
int openTaskMountNamespace(pid_t pid) {
    char path[96];
    snprintf(path, sizeof(path), "/proc/%d/task/%d/ns/mnt", pid, pid);
    return open(path, O_RDONLY | O_CLOEXEC);
}

bool statTaskMountNamespace(int procFd, long pid, NamespaceId* outId) {
    char path[96];
    snprintf(path, sizeof(path), "%ld/task/%ld/ns/mnt", pid, pid);
    struct stat info{};
    if (fstatat(procFd, path, &info, 0) == 0) {
        *outId = {static_cast<uint64_t>(info.st_dev), static_cast<uint64_t>(info.st_ino)};
        return true;
    }
    if (errno != ENOENT) return false;
    snprintf(path, sizeof(path), "%ld/task", pid);
    Fd taskDirFd(openat(procFd, path, O_RDONLY | O_DIRECTORY | O_CLOEXEC));
    if (taskDirFd.get() < 0) return false;
    DIR* tasks = fdopendir(taskDirFd.get());
    if (!tasks) return false;
    taskDirFd.release();
    bool found = false;
    int lastError = ENOENT;
    while (dirent* taskEntry = readdir(tasks)) {
        char* end = nullptr;
        const long tid = strtol(taskEntry->d_name, &end, 10);
        if (end == taskEntry->d_name || *end != '\0' || tid <= 0 || tid == pid) continue;
        snprintf(path, sizeof(path), "%ld/ns/mnt", tid);
        if (fstatat(dirfd(tasks), path, &info, 0) == 0) {
            *outId = {static_cast<uint64_t>(info.st_dev), static_cast<uint64_t>(info.st_ino)};
            found = true;
            break;
        }
        if (errno != ENOENT && errno != ESRCH) {
            lastError = errno;
            break;
        }
    }
    closedir(tasks);
    if (!found) errno = lastError;
    return found;
}

bool targetUidInstalled(uint32_t uid) {
    const uint32_t appId = uid % 100000;
    if (appId < 10000 || appId > 19999) return false;
    FILE* packages = fopen("/data/system/packages.list", "re");
    if (!packages) return false;
    char* line = nullptr;
    size_t capacity = 0;
    bool found = false;
    while (getline(&line, &capacity, packages) >= 0) {
        char package[256];
        unsigned packageUid;
        if (sscanf(line, "%255s %u", package, &packageUid) == 2 &&
            strcmp(package, kTargetPackage) == 0) {
            found = packageUid % 100000 == appId;
            break;
        }
    }
    free(line);
    fclose(packages);
    return found;
}

// Check before entering the namespace: no other process may be affected.
// Inspects other processes via pidfd setns + worker's own ns dir (or task-level
// procfs fallback on legacy kernels) so /proc/<pid>/ns/mnt is never touched on
// other processes (including idle USAP workers).
bool namespaceExclusiveTo(pid_t target, const NamespaceId& targetNamespace,
                          int ownNsDir, int ownNamespace, bool usePidfdSetns) {
    DIR* processes = opendir("/proc");
    if (!processes) return false;
    const int procFd = dirfd(processes);
    if (procFd < 0) {
        const int error = errno;
        closedir(processes);
        errno = error;
        return false;
    }
    const long selfPid = static_cast<long>(getpid());
    bool exclusive = true;
    bool switched = false;
    int failure = 0;
    while (dirent* entry = readdir(processes)) {
        char* end = nullptr;
        const long pid = strtol(entry->d_name, &end, 10);
        if (end == entry->d_name || *end != '\0' || pid <= 0 || pid == target || pid == selfPid) continue;
        NamespaceId other{};
        bool resolved = false;
        if (usePidfdSetns && ownNsDir >= 0) {
            Fd otherProcess(static_cast<int>(syscall(__NR_pidfd_open, static_cast<pid_t>(pid), 0)));
            if (otherProcess.get() < 0) {
                if (errno == ENOENT || errno == ESRCH) continue;
                failure = errno;
                exclusive = false;
                break;
            }
            if (setns(otherProcess.get(), CLONE_NEWNS) == 0) {
                switched = true;
                if (!currentNamespaceId(ownNsDir, &other)) {
                    failure = errno;
                    exclusive = false;
                    break;
                }
                resolved = true;
            } else if (errno == ENOENT || errno == ESRCH) {
                continue;
            }
        }
        if (!resolved) {
            if (statTaskMountNamespace(procFd, pid, &other)) {
                resolved = true;
            } else if (errno == ENOENT || errno == ESRCH) {
                continue;
            } else {
                failure = errno;
                exclusive = false;
                break;
            }
        }
        if (resolved && sameNamespace(other, targetNamespace)) {
            failure = EBUSY;
            exclusive = false;
            break;
        }
    }
    closedir(processes);
    if (switched && setns(ownNamespace, CLONE_NEWNS) != 0) {
        if (!failure) failure = errno;
        exclusive = false;
    }
    if (!exclusive) errno = failure ? failure : EBUSY;
    return exclusive;
}

bool mappingForValue(const char* value, Mapping* found) {
    FILE* maps = fopen("/proc/self/maps", "re");
    if (!maps) return false;
    const uintptr_t address = reinterpret_cast<uintptr_t>(value);
    char* line = nullptr;
    size_t capacity = 0;
    bool matched = false;
    while (getline(&line, &capacity, maps) >= 0) {
        Mapping mapping{};
        if (parseMapping(line, &mapping) && address >= mapping.start && address < mapping.end &&
            mapping.permissions[0] == 'r' && mapping.permissions[1] == '-' &&
            mapping.permissions[2] == '-' && isPropertyAreaPath(mapping.path)) {
            *found = mapping;
            matched = true;
            break;
        }
    }
    free(line);
    fclose(maps);
    if (!matched) errno = EINVAL;
    return matched;
}

void planProperty(void* cookie, const char* name, const char* value, uint32_t serial) {
    const auto* context = static_cast<PropertyContext*>(cookie);
    Plan* plan = context->plan;
    if (strcmp(name, "ro.soc.model") == 0) plan->modelFound = true;
    for (size_t i = 0; i < kDirectCount; ++i) {
        if (strcmp(name, kDirectProperties[i].property) == 0) plan->directFound[i] = true;
    }
    for (size_t i = 0; i < kIdentityCount; ++i) {
        char key[80];
        snprintf(key, sizeof(key), "ro.product.%s", kIdentity[i].property);
        if (strcmp(name, key) == 0) plan->identityFound |= 1u << i;
    }
    if (kViewMode == ViewMode::LocalManufacturer) {
        const bool manufacturer = strcmp(name, "ro.product.manufacturer") == 0;
        const bool attestManufacturer = strcmp(name, "ro.product.manufacturer_for_attestation") == 0;
        if (!manufacturer && !attestManufacturer) return;
        if (attestManufacturer) plan->localAttestManufacturerFound = true;
        if (manufacturer && strcmp(value, kIdentity[3].hostValue) != 0) {
            __android_log_print(ANDROID_LOG_ERROR, kTag, "unexpected host identity: %s=%s", name, value);
            plan->error = EPROTO;
            return;
        }
    }
    if (plan->error || strncmp(name, "ro.", 3) != 0) return;
    // The readonly property area stores long properties separately, and the host
    // snapshot buffer only covers the short form (92 bytes). Xiaomi's build
    // fingerprints exceed that, so the captured value can never compare equal.
    // Keep such values untouched instead of refusing the entire view; device-ID
    // attestation depends on the identity fields, not on the fingerprint.
    if (strlen(value) >= kPropertyValueBytes) {
        __android_log_print(ANDROID_LOG_INFO, kTag, "long property retained: %s (len=%zu)", name, strlen(value));
        return;
    }
    const auto* direct = kViewMode == ViewMode::LocalManufacturer ? nullptr : directProperty(name);
    const char* replacement = kViewMode == ViewMode::LocalManufacturer
        ? kIdentity[3].value
        : direct ? direct->value : identityPropertyOverride(name);
    if (kViewMode != ViewMode::LocalManufacturer) {
        bool uncovered = false;
        if (const char* error = experimentHostError(name, value, &uncovered)) {
            __android_log_print(ANDROID_LOG_ERROR, kTag, "experiment refused: %s %s=%s", error, name, value);
            plan->error = EPROTO;
            return;
        }
        if (uncovered) {
            ++plan->skippedAliases;
            __android_log_print(ANDROID_LOG_INFO, kTag, "uncovered partition alias retained: %s=%s", name, value);
            return;
        }
        if (!direct && replacement && replacement[0] == '\0') {
            return; // Dedicated attestation properties remain empty; no insertion.
        }
    }
    if (!replacement || strcmp(value, replacement) == 0) return;
    // exp6 already patches the complete short prop_info union and length serial.
    // B's tuple may have a different byte length without moving any trie offsets.
    const uintptr_t record = reinterpret_cast<uintptr_t>(context->property);
    if ((serial & (kLongPropertyFlag | 1u)) != 0 || strlen(value) >= kPropertyValueBytes ||
        (serial >> 24) != strlen(value) || strlen(name) >= sizeof(PropertyPatch::name) ||
        reinterpret_cast<uintptr_t>(value) != record + 4 ||
        reinterpret_cast<uintptr_t>(name) != record + kPropertyNameOffset) {
        __android_log_print(ANDROID_LOG_ERROR, kTag, "unsupported readonly property layout: %s", name);
        plan->error = EOPNOTSUPP;
        return;
    }
    Mapping mapping{};
    if (!mappingForValue(reinterpret_cast<const char*>(record), &mapping)) {
        plan->error = errno; return;
    }
    struct stat info{};
    if (stat(mapping.path, &info) != 0) { plan->error = errno; return; }
    if (info.st_ino != mapping.inode || info.st_size <= 0 ||
        static_cast<uint64_t>(info.st_size) > kMaxAreaBytes ||
        major(info.st_dev) != mapping.deviceMajor || minor(info.st_dev) != mapping.deviceMinor) {
        plan->error = EINVAL;
        return;
    }
    size_t index = 0;
    for (; index < plan->count; ++index) {
        if (plan->areas[index].file.device == static_cast<uint64_t>(info.st_dev) &&
            plan->areas[index].file.inode == static_cast<uint64_t>(info.st_ino)) break;
    }
    if (index == plan->count) {
        if (plan->count == kMaxAreas) { plan->error = E2BIG; return; }
        AreaFile& file = plan->areas[plan->count++].file;
        file.device = info.st_dev;
        file.inode = info.st_ino;
        file.size = info.st_size;
        if (strlen(mapping.path) >= sizeof(file.path)) { plan->error = ENAMETOOLONG; return; }
        strcpy(file.path, mapping.path);
    }
    AreaPlan& area = plan->areas[index];
    const uint64_t offset = mapping.offset + record - mapping.start;
    if (area.count == kMaxPatches || offset > area.file.size ||
        area.file.size - offset < kPropertyNameOffset + strlen(name) + 1) {
        plan->error = E2BIG;
        return;
    }
    PropertyPatch& patch = area.properties[area.count++];
    patch.recordOffset = offset;
    patch.serial = serial;
    strcpy(patch.name, name);
    strcpy(patch.expected, value);
    strcpy(patch.replacement, replacement);
    ++plan->patches;
}

void enumerateForPlan(const prop_info* property, void* cookie) {
    PropertyContext context{static_cast<Plan*>(cookie), property};
    __system_property_read_callback(property, planProperty, &context);
}

struct OriginalCheck { const PropertyPatch* patch; bool matches; };
void checkOriginal(void* cookie, const char* name, const char* value, uint32_t serial) {
    auto* check = static_cast<OriginalCheck*>(cookie);
    check->matches = strcmp(name, check->patch->name) == 0 &&
        strcmp(value, check->patch->expected) == 0 && serial == check->patch->serial;
}

bool verifyOriginalAreas(const Plan& plan) {
    for (size_t i = 0; i < plan.count; ++i) {
        for (size_t j = 0; j < plan.areas[i].count; ++j) {
            const auto& patch = plan.areas[i].properties[j];
            const prop_info* property = __system_property_find(patch.name);
            if (!property) return false;
            OriginalCheck check{&patch, false};
            __system_property_read_callback(property, checkOriginal, &check);
            if (!check.matches) return false;
        }
    }
    return true;
}

int createSnapshot(const AreaPlan& area, int* snapshot, char* temporary, size_t capacity) {
    Fd source(open(area.file.path, O_RDONLY | O_CLOEXEC | O_NOFOLLOW));
    if (source.get() < 0) return -1;
    struct stat info{};
    if (fstat(source.get(), &info) != 0) return -1;
    if (!S_ISREG(info.st_mode) || static_cast<uint64_t>(info.st_dev) != area.file.device ||
        static_cast<uint64_t>(info.st_ino) != area.file.inode ||
        static_cast<uint64_t>(info.st_size) != area.file.size) {
        errno = ESTALE;
        return -1;
    }
    snprintf(temporary, capacity, "/dev/.tmp-%d-XXXXXX", getpid());
    *snapshot = mkostemp(temporary, O_CLOEXEC);
    if (*snapshot < 0) return -1;
    if (copyPatchedSnapshot(source.get(), *snapshot, area.file.size,
                            area.properties, area.count) != 0) return -1;
    char context[256];
    const ssize_t length = fgetxattr(source.get(), "security.selinux", context, sizeof(context));
    if (length <= 0) { if (length == 0) errno = EINVAL; return -1; }
    if (fsetxattr(*snapshot, "security.selinux", context, length, 0) != 0 ||
        fchown(*snapshot, 0, 0) != 0 || fchmod(*snapshot, 0444) != 0) return -1;
    return 0;
}

bool isNonRootReadable(const struct stat& info) {
    return (info.st_mode & S_IROTH) != 0 || ((info.st_mode & S_IRGRP) != 0 && info.st_gid != 0);
}

int readRegularFileText(int fd, size_t size, char** output) {
    *output = nullptr;
    if (size == 0 || size > kMaxBuildPropBytes) {
        errno = EINVAL;
        return -1;
    }
    char* buffer = static_cast<char*>(malloc(size + 1));
    if (!buffer) {
        errno = ENOMEM;
        return -1;
    }
    size_t done = 0;
    while (done < size) {
        const ssize_t chunk = pread(fd, buffer + done, size - done, static_cast<off_t>(done));
        if (chunk < 0 && errno == EINTR) continue;
        if (chunk <= 0) {
            const int error = chunk == 0 ? EIO : errno;
            free(buffer);
            errno = error;
            return -1;
        }
        done += static_cast<size_t>(chunk);
    }
    if (memchr(buffer, '\0', size) != nullptr) {
        free(buffer);
        errno = EINVAL;
        return -1;
    }
    buffer[size] = '\0';
    *output = buffer;
    return 0;
}

int writeAllBytes(int fd, const char* data, size_t size) {
    if (ftruncate(fd, static_cast<off_t>(size)) != 0) return -1;
    size_t done = 0;
    while (done < size) {
        const ssize_t written = pwrite(fd, data + done, size - done, static_cast<off_t>(done));
        if (written < 0 && errno == EINTR) continue;
        if (written <= 0) {
            if (written == 0) errno = EIO;
            return -1;
        }
        done += static_cast<size_t>(written);
    }
    return 0;
}

// Projects readable partition build.prop files whose assignments the active view
// rewrites. This projection is additional hardening for property/file agreement,
// so every per-file problem (unreadable, unlabelled, oversized, unwritable
// snapshot) skips just that file and never fails the property-area view.
int createBuildPropSnapshots(const Plan& plan, AreaFile* files, int* snapshots,
                             char temporary[kMaxBuildPropFiles][128], size_t* outCount) {
    if (!files || !snapshots || !temporary || !outCount) {
        errno = EINVAL;
        return -1;
    }
    *outCount = 0;
    if (plan.patches == 0) return 0;

    auto* replacements = static_cast<BuildPropReplacement*>(
        malloc(plan.patches * sizeof(BuildPropReplacement)));
    if (!replacements) {
        __android_log_print(ANDROID_LOG_ERROR, kTag, "build.prop projection skipped: out of memory");
        return 0;
    }
    size_t replacementCount = 0;
    for (size_t i = 0; i < plan.count; ++i) {
        for (size_t j = 0; j < plan.areas[i].count; ++j) {
            if (replacementCount < plan.patches) {
                replacements[replacementCount++] = {
                    plan.areas[i].properties[j].name,
                    plan.areas[i].properties[j].replacement,
                };
            }
        }
    }

    struct SeenFile { uint64_t device; uint64_t inode; };
    SeenFile seen[sizeof(kBuildPropPaths) / sizeof(kBuildPropPaths[0])]{};
    size_t seenCount = 0;

    for (const char* candidate : kBuildPropPaths) {
        char resolved[PATH_MAX];
        if (realpath(candidate, resolved) == nullptr) continue;
        if (!isAllowedBuildPropPath(resolved) || strlen(resolved) >= sizeof(files[0].path)) continue;
        Fd source(open(resolved, O_RDONLY | O_CLOEXEC | O_NOFOLLOW));
        if (source.get() < 0) continue;
        struct stat info{};
        if (fstat(source.get(), &info) != 0 || !S_ISREG(info.st_mode)) continue;
        bool duplicate = false;
        for (size_t i = 0; i < seenCount; ++i) {
            if (seen[i].device == static_cast<uint64_t>(info.st_dev) &&
                seen[i].inode == static_cast<uint64_t>(info.st_ino)) {
                duplicate = true;
                break;
            }
        }
        if (duplicate) continue;
        if (seenCount < sizeof(seen) / sizeof(seen[0])) {
            seen[seenCount++] = {static_cast<uint64_t>(info.st_dev), static_cast<uint64_t>(info.st_ino)};
        }
        // Only project files an unprivileged app can actually read; root-only
        // files (e.g. 0600) stay untouched with no extra bind mount.
        if (!isNonRootReadable(info)) continue;
        if (info.st_size <= 0 || static_cast<uint64_t>(info.st_size) > kMaxBuildPropBytes) continue;
        if (*outCount >= kMaxBuildPropFiles) {
            __android_log_print(ANDROID_LOG_ERROR, kTag,
                                "build.prop projection limit reached: kept=%zu skipped=%s",
                                *outCount, resolved);
            continue;
        }

        char* original = nullptr;
        if (readRegularFileText(source.get(), static_cast<size_t>(info.st_size), &original) != 0) {
            __android_log_print(ANDROID_LOG_ERROR, kTag,
                                "build.prop read skipped: path=%s error=%s", resolved, strerror(errno));
            continue;
        }
        char* rewritten = nullptr;
        size_t rewrittenSize = 0;
        bool changed = false;
        const bool ok = rewriteBuildPropContent(original, static_cast<size_t>(info.st_size),
                                                replacements, replacementCount,
                                                &rewritten, &rewrittenSize, &changed);
        const int rewriteError = errno;
        free(original);
        if (!ok) {
            __android_log_print(ANDROID_LOG_ERROR, kTag,
                                "build.prop rewrite skipped: path=%s error=%s",
                                resolved, strerror(rewriteError ? rewriteError : EINVAL));
            continue;
        }
        if (!changed) {
            free(rewritten);
            continue;
        }

        char tempPath[128]{};
        snprintf(tempPath, sizeof(tempPath), "/dev/.tmp-%d-XXXXXX", getpid());
        const int fd = mkostemp(tempPath, O_CLOEXEC);
        if (fd < 0) {
            __android_log_print(ANDROID_LOG_ERROR, kTag,
                                "build.prop snapshot skipped: path=%s error=%s", resolved, strerror(errno));
            free(rewritten);
            continue;
        }
        const bool written = writeAllBytes(fd, rewritten, rewrittenSize) == 0;
        const int writeError = errno;
        free(rewritten);
        if (!written) {
            close(fd);
            unlink(tempPath);
            __android_log_print(ANDROID_LOG_ERROR, kTag,
                                "build.prop snapshot write skipped: path=%s error=%s",
                                resolved, strerror(writeError));
            continue;
        }

        // The snapshot must carry the original label: without it the app could
        // not read the projected file and the mount would expose a foreign
        // context, so an unlabelled snapshot is dropped instead of mounted.
        char context[256];
        const ssize_t contextLength = fgetxattr(source.get(), "security.selinux", context, sizeof(context));
        if (contextLength <= 0) {
            close(fd);
            unlink(tempPath);
            __android_log_print(ANDROID_LOG_ERROR, kTag,
                                "build.prop snapshot selinux read skipped: path=%s error=%s",
                                resolved, strerror(contextLength == 0 ? EINVAL : errno));
            continue;
        }
        if (fsetxattr(fd, "security.selinux", context, static_cast<size_t>(contextLength), 0) != 0) {
            const int xattrError = errno;
            close(fd);
            unlink(tempPath);
            __android_log_print(ANDROID_LOG_ERROR, kTag,
                                "build.prop snapshot selinux label skipped: path=%s error=%s",
                                resolved, strerror(xattrError));
            continue;
        }
        const mode_t mode = static_cast<mode_t>(info.st_mode & 0644);
        if (fchown(fd, info.st_uid, info.st_gid) != 0 || fchmod(fd, mode) != 0) {
            const int metadataError = errno;
            close(fd);
            unlink(tempPath);
            __android_log_print(ANDROID_LOG_ERROR, kTag,
                                "build.prop snapshot metadata skipped: path=%s error=%s",
                                resolved, strerror(metadataError));
            continue;
        }
        const timespec times[2] = {info.st_atim, info.st_mtim};
        (void)futimens(fd, times);

        const size_t index = (*outCount)++;
        files[index] = {};
        files[index].device = static_cast<uint64_t>(info.st_dev);
        files[index].inode = static_cast<uint64_t>(info.st_ino);
        files[index].size = static_cast<uint64_t>(rewrittenSize);
        strcpy(files[index].path, resolved);
        snapshots[index] = fd;
        strcpy(temporary[index], tempPath);
    }

    free(replacements);
    return 0;
}

bool processHasUid(pid_t pid, uid_t expected) {
    char path[80], line[256];
    snprintf(path, sizeof(path), "/proc/%d/status", pid);
    FILE* status = fopen(path, "re");
    if (!status) return false;
    bool matched = false;
    while (fgets(line, sizeof(line), status)) {
        unsigned real = 0, effective = 0, saved = 0, filesystem = 0;
        if (sscanf(line, "Uid: %u %u %u %u", &real, &effective, &saved, &filesystem) == 4) {
            matched = real == expected && effective == expected && saved == expected && filesystem == expected;
            break;
        }
    }
    fclose(status);
    if (!matched) errno = EPERM;
    return matched;
}

void companionWork(int socket) {
    socketTimeout(socket);
    int enabled = 1;
    if (setsockopt(socket, SOL_SOCKET, SO_PASSCRED, &enabled, sizeof(enabled)) != 0) return;
    uint32_t ready = kProtocol;
    if (!transferBytes(socket, &ready, sizeof(ready), true)) return;
    // Check the package and locally cached B profile before unsharing or mounting.
    ScopeRequest scope{};
    ScopeReply scopeReply{};
    scopeReply.protocol = kProtocol;
    ucred scopeCredentials{};
    int scopeFds[kMaxAreas];
    size_t scopeFdCount = 0;
    if (!receivePacket(socket, &scope, sizeof(scope), scopeFds, &scopeFdCount, &scopeCredentials)) return;
    for (size_t i = 0; i < scopeFdCount; ++i) close(scopeFds[i]);
    if (getuid() != 0 || scope.protocol != kProtocol || scope.pid <= 1 || scopeCredentials.uid != 0 ||
        scopeCredentials.pid != scope.pid || scopeFdCount ||
        strnlen(scope.package, sizeof(scope.package)) == sizeof(scope.package)) scopeReply.error = EPERM;
    else {
        strcpy(kTargetPackage, scope.package);
        ViewMode viewMode = ViewMode::RelayFull;
        scopeReply.error = loadConfiguredView(scope.package, &scopeReply.profile, &viewMode);
        if (!scopeReply.error) scopeReply.mode = static_cast<uint32_t>(viewMode);
        if (!scopeReply.error && !targetUidInstalled(scope.uid)) scopeReply.error = EPERM;
        if (!scopeReply.error) scopeReply.debugLog = readDebugLoggingSwitch() ? 1u : 0u;
    }
    Fd ownNsDir;
    Fd ownNamespace;
    Fd targetProcess;
    NamespaceId preUnshareParent{};
    bool usePidfdSetns = false;
    if (!scopeReply.error) {
        ownNsDir.reset(open("/proc/thread-self/ns", O_RDONLY | O_DIRECTORY | O_CLOEXEC));
        ownNamespace.reset(ownNsDir.get() >= 0
            ? openat(ownNsDir.get(), "mnt", O_RDONLY | O_CLOEXEC)
            : open("/proc/thread-self/ns/mnt", O_RDONLY | O_CLOEXEC));
        targetProcess.reset(static_cast<int>(syscall(__NR_pidfd_open, scope.pid, 0)));
        if (ownNsDir.get() >= 0 && ownNamespace.get() >= 0 && targetProcess.get() >= 0 &&
            supportsPidfdMountNamespace()) {
            if (setns(targetProcess.get(), CLONE_NEWNS) == 0) {
                const bool captured = currentNamespaceId(ownNsDir.get(), &preUnshareParent);
                if (setns(ownNamespace.get(), CLONE_NEWNS) != 0) {
                    scopeReply.error = errno ? errno : EIO;
                } else if (captured) {
                    usePidfdSetns = true;
                    scopeReply.usePidfdSetns = 1u;
                }
            }
        }
    }
    if (!sendPacket(socket, &scopeReply, sizeof(scopeReply), nullptr, 0) || scopeReply.error) return;
    kRuntimeProfile = scopeReply.profile;
    kViewMode = static_cast<ViewMode>(scopeReply.mode);
    captureHostIdentity();
    Request request{};
    ucred credentials{};
    int incoming[kMaxAreas];
    size_t incomingCount = 0;
    Reply reply{};
    reply.protocol = kProtocol;
    if (!receivePacket(socket, &request, sizeof(request), incoming, &incomingCount, &credentials)) {
        for (size_t i = 0; i < incomingCount; ++i) close(incoming[i]);
        return;
    }
    const size_t expectedIncoming = usePidfdSetns ? 1 : 2;
    if (incomingCount != expectedIncoming) {
        for (size_t i = 0; i < incomingCount; ++i) close(incoming[i]);
        reply.error = EPROTO;
        sendPacket(socket, &reply, sizeof(reply), nullptr, 0);
        return;
    }
    Fd targetNamespace(usePidfdSetns ? -1 : incoming[0]);
    Fd stateFd(usePidfdSetns ? incoming[0] : incoming[1]);
    StatusPage shared(stateFd.get());
    if (!shared.get() || shared.get()->protocol != kProtocol) {
        reply.error = EPROTO;
        sendPacket(socket, &reply, sizeof(reply), nullptr, 0);
        return;
    }
    if (targetProcess.get() < 0) {
        targetProcess.reset(static_cast<int>(syscall(__NR_pidfd_open, request.pid, 0)));
    }
    int snapshots[kMaxAreas];
    char temporary[kMaxAreas][128]{};
    for (int& descriptor : snapshots) descriptor = -1;
    auto* allocatedPlan = static_cast<Plan*>(calloc(1, sizeof(Plan)));
    if (!allocatedPlan) {
        reply.error = ENOMEM;
        sendPacket(socket, &reply, sizeof(reply), nullptr, 0);
        return;
    }
    Plan& plan = *allocatedPlan;
    size_t mounted = 0;
    bool entered = false;
    const NamespaceId parentNamespace = usePidfdSetns ? preUnshareParent : request.parentNamespace;
    do {
        if (getuid() != 0 || request.protocol != kProtocol || request.pid <= 1 ||
            credentials.pid != request.pid || credentials.uid != 0 ||
            request.pid != scope.pid || request.uid != scope.uid ||
            !targetUidInstalled(request.uid)) { reply.error = EPERM; break; }
        if (targetProcess.get() < 0) { reply.error = errno ? errno : ESRCH; break; }
        if (ownNamespace.get() < 0) { reply.error = errno ? errno : EIO; break; }
        NamespaceId targetId{}, ownId{};
        if (!namespaceId(ownNamespace.get(), &ownId)) { reply.error = errno; break; }
        pollfd lifetime{targetProcess.get(), POLLIN, 0};
        if (usePidfdSetns) {
            const int alive = poll(&lifetime, 1, 0);
            if (alive < 0) { reply.error = errno; break; }
            if (alive != 0) { reply.error = ESRCH; break; }
            if (setns(targetProcess.get(), CLONE_NEWNS) != 0) { reply.error = errno; break; }
            entered = true;
            if (!currentNamespaceId(ownNsDir.get(), &targetId)) { reply.error = errno; break; }
            if (setns(ownNamespace.get(), CLONE_NEWNS) != 0) { reply.error = errno; break; }
            entered = false;
            if (sameNamespace(targetId, parentNamespace) || sameNamespace(targetId, ownId)) {
                reply.error = EPERM; break;
            }
        } else {
            NamespaceId actualId{};
            Fd actualNamespace(openTaskMountNamespace(request.pid));
            if (!namespaceId(targetNamespace.get(), &targetId) ||
                !namespaceId(actualNamespace.get(), &actualId)) { reply.error = errno; break; }
            if (sameNamespace(targetId, parentNamespace) || sameNamespace(targetId, ownId) ||
                !sameNamespace(targetId, actualId)) { reply.error = EPERM; break; }
        }
        if (!namespaceExclusiveTo(request.pid, targetId, ownNsDir.get(),
                                  ownNamespace.get(), usePidfdSetns)) { reply.error = errno; break; }
        if (__system_property_foreach(enumerateForPlan, &plan) != 0) {
            reply.error = EIO; break;
        }
        if (kViewMode == ViewMode::LocalManufacturer) {
            if (plan.error || (plan.identityFound & (1u << 3)) == 0) {
                reply.error = plan.error ? plan.error : ENODEV; break;
            }
            if (!plan.localAttestManufacturerFound) {
                __android_log_print(ANDROID_LOG_INFO, kTag,
                                    "host lacks property, keeping it absent: ro.product.manufacturer_for_attestation");
            }
        } else {
            if (plan.error || !plan.modelFound || plan.identityFound != ((1u << kIdentityCount) - 1)) {
                reply.error = plan.error ? plan.error : ENODEV; break;
            }
        }
        // Readonly property areas cannot gain new entries. A target value for a
        // property this host never defines is simply unavailable here; the
        // identity five and ro.soc.model stay mandatory above, everything else
        // may keep the host's absent state instead of failing the whole view.
        if (kViewMode == ViewMode::RelayFull) {
            for (size_t i = 0; i < kDirectCount; ++i) {
                if (!plan.directFound[i] && kDirectProperties[i].value[0]) {
                    __android_log_print(ANDROID_LOG_INFO, kTag,
                                        "host lacks property, keeping it absent: %s", kDirectProperties[i].property);
                }
            }
        }
        for (size_t i = 0; i < plan.count; ++i) {
            if (createSnapshot(plan.areas[i], &snapshots[i], temporary[i], sizeof(temporary[i])) != 0) {
                reply.error = errno; break;
            }
            reply.areas[i] = plan.areas[i].file;
        }
        if (reply.error) break;
        if (usePidfdSetns) {
            const int alive = poll(&lifetime, 1, 0);
            if (alive < 0) { reply.error = errno; break; }
            if (alive != 0) { reply.error = ESRCH; break; }
            if (setns(targetProcess.get(), CLONE_NEWNS) != 0) { reply.error = errno; break; }
            entered = true;
            NamespaceId enteredId{};
            if (!currentNamespaceId(ownNsDir.get(), &enteredId) || !sameNamespace(enteredId, targetId)) {
                reply.error = EPERM; break;
            }
        } else {
            if (setns(targetNamespace.get(), CLONE_NEWNS) != 0) { reply.error = errno; break; }
            entered = true;
        }
        // Detach propagation on /dev (and any property submount) with
        // non-recursive MS_SLAVE so bind mounts stay local without stripping
        // master peer-group tags from /dev or unrelated /dev/* submounts.
        if (detachPropertyMountPropagation(reply.areas, plan.count) != 0) {
            reply.error = errno; break;
        }
        for (; mounted < plan.count; ++mounted) {
            const int result = bindReadOnlySnapshot(snapshots[mounted], temporary[mounted],
                                                    plan.areas[mounted].file.path);
            if (result != 0) {
                reply.error = errno;
                __android_log_print(ANDROID_LOG_ERROR, kTag, "property mount failed: step=%s path=%s error=%s",
                                    result == -2 ? "readonly" : "bind", plan.areas[mounted].file.path,
                                    strerror(reply.error));
                break;
            }
        }
        if (reply.error) break;
        const bool hostUnchanged = verifyOriginalAreas(plan);
        __android_log_print(hostUnchanged ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, kTag,
                            "host original readonly values unchanged=%s checked=%zu uncovered_partition_aliases=%u",
                            hostUnchanged ? "yes" : "no", plan.patches, plan.skippedAliases);
        if (!hostUnchanged) { reply.error = ESTALE; break; }
        reply.count = static_cast<uint32_t>(plan.count);
        reply.patches = static_cast<uint32_t>(plan.patches);
    } while (false);

    // This worker is a separate process; it exits in the target namespace.
    // Neither the persistent companion nor zygote ever enters it.
    if (reply.error && entered) {
        while (mounted > 0) umount2(plan.areas[--mounted].file.path, MNT_DETACH);
    }
    // The binds are already installed in the caller's private namespace. Return
    // metadata only; let zygote open its own O_RDONLY descriptors after receiving it.
    const bool delivered = sendPacket(socket, &reply, sizeof(reply), nullptr, 0);
    __android_log_print(delivered ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, kTag,
                        "companion metadata reply: sent=%s areas=%u patches=%u reply_fds=0 status=%d ns=%s mode=%s",
                        delivered ? "yes" : "no", reply.count, reply.patches, reply.error,
                        usePidfdSetns ? "pidfd" : "task",
                        kViewMode == ViewMode::LocalManufacturer ? "local" : "relay");
    if (!delivered && !reply.error && entered) {
        while (mounted > 0) umount2(plan.areas[--mounted].file.path, MNT_DETACH);
    }
    if (delivered && !reply.error) {
        // No socket operations are required in the app after its SELinux
        // transition. The pre-authenticated shared page signals post entry;
        // kernel proc data and pidfd still determine identity and lifetime.
        AreaFile buildPropFiles[kMaxBuildPropFiles]{};
        int buildPropSnapshots[kMaxBuildPropFiles];
        char buildPropTemporary[kMaxBuildPropFiles][128]{};
        for (int& descriptor : buildPropSnapshots) descriptor = -1;
        size_t buildPropCount = 0;
        size_t buildPropMounted = 0;
        do {
            if (setns(ownNamespace.get(), CLONE_NEWNS) != 0) { reply.error = errno; break; }
            entered = false;
            mounted = 0;
            if (!waitForSharedFlag(&shared.get()->appReady, 10000)) { reply.error = errno; break; }
            pollfd lifetime{targetProcess.get(), POLLIN, 0};
            const int alive = poll(&lifetime, 1, 0);
            if (alive < 0) { reply.error = errno; break; }
            if (alive != 0) { reply.error = ESRCH; break; }
            if (!processHasUid(request.pid, static_cast<uid_t>(request.uid))) { reply.error = errno; break; }
            NamespaceId finalId{}, ownId{};
            if (!namespaceId(ownNamespace.get(), &ownId)) { reply.error = errno; break; }
            if (usePidfdSetns) {
                if (setns(targetProcess.get(), CLONE_NEWNS) != 0) { reply.error = errno; break; }
                entered = true;
                if (!currentNamespaceId(ownNsDir.get(), &finalId)) { reply.error = errno; break; }
                if (setns(ownNamespace.get(), CLONE_NEWNS) != 0) { reply.error = errno; break; }
                entered = false;
                if (sameNamespace(finalId, ownId) || sameNamespace(finalId, parentNamespace)) {
                    reply.error = EPERM; break;
                }
                if (!namespaceExclusiveTo(request.pid, finalId, ownNsDir.get(),
                                          ownNamespace.get(), usePidfdSetns)) { reply.error = errno; break; }
                if (poll(&lifetime, 1, 0) != 0) { reply.error = ESRCH; break; }
                if (setns(targetProcess.get(), CLONE_NEWNS) != 0) { reply.error = errno; break; }
                entered = true;
                NamespaceId enteredFinalId{};
                if (!currentNamespaceId(ownNsDir.get(), &enteredFinalId) ||
                    !sameNamespace(enteredFinalId, finalId)) { reply.error = EPERM; break; }
            } else {
                Fd finalNamespace(openTaskMountNamespace(request.pid));
                if (!namespaceId(finalNamespace.get(), &finalId)) { reply.error = errno; break; }
                if (sameNamespace(finalId, ownId) || sameNamespace(finalId, parentNamespace)) {
                    reply.error = EPERM; break;
                }
                if (!namespaceExclusiveTo(request.pid, finalId, ownNsDir.get(),
                                          ownNamespace.get(), false)) { reply.error = errno; break; }
                if (poll(&lifetime, 1, 0) != 0) { reply.error = ESRCH; break; }
                if (setns(finalNamespace.get(), CLONE_NEWNS) != 0) { reply.error = errno; break; }
                entered = true;
            }
            if (detachPropertyMountPropagation(reply.areas, reply.count) != 0) {
                reply.error = errno; break;
            }
            // Prepare and isolate readable build.prop targets in the final app
            // namespace before installing any bind mount. This projection is
            // additional hardening: a failure here only drops the projection
            // and never rolls back the property-area view below.
            bool buildPropReady = true;
            if (createBuildPropSnapshots(plan, buildPropFiles, buildPropSnapshots,
                                         buildPropTemporary, &buildPropCount) != 0) {
                buildPropReady = false;
                __android_log_print(ANDROID_LOG_ERROR, kTag,
                                    "build.prop projection skipped: prepare error=%s", strerror(errno));
            }
            if (buildPropReady && buildPropCount > 0 &&
                detachBuildPropMountPropagation(buildPropFiles, buildPropCount) != 0) {
                const int detachError = errno;
                buildPropReady = false;
                __android_log_print(ANDROID_LOG_ERROR, kTag,
                                    "build.prop projection skipped: propagation detach count=%zu error=%s",
                                    buildPropCount, strerror(detachError));
            }
            size_t failed = 0;
            if (bindReadOnlySnapshotSet(reply.areas, snapshots, reply.count, &failed) != 0) {
                reply.error = errno;
                __android_log_print(ANDROID_LOG_ERROR, kTag, "post-specialize mount failed: path=%s error=%s",
                                    failed < reply.count ? reply.areas[failed].path : "<none>", strerror(reply.error));
                break;
            }
            mounted = reply.count;
            if (buildPropReady && buildPropCount > 0) {
                // A failed bind set unmounts its own partial mounts, so a
                // failure here leaves only the property-area view in place.
                size_t failedBuildProp = 0;
                if (bindReadOnlySnapshotSet(buildPropFiles, buildPropSnapshots, buildPropCount,
                                            &failedBuildProp) != 0) {
                    __android_log_print(ANDROID_LOG_ERROR, kTag,
                                        "build.prop projection mount skipped: path=%s error=%s",
                                        failedBuildProp < buildPropCount ? buildPropFiles[failedBuildProp].path : "<none>",
                                        strerror(errno));
                } else {
                    buildPropMounted = buildPropCount;
                }
            }
            if (!verifyOriginalAreas(plan)) { reply.error = ESTALE; break; }
        } while (false);
        for (size_t i = 0; i < kMaxBuildPropFiles; ++i) {
            if (buildPropTemporary[i][0]) unlink(buildPropTemporary[i]);
            if (buildPropSnapshots[i] >= 0) close(buildPropSnapshots[i]);
        }
        if (reply.error && entered) {
            while (buildPropMounted > 0) umount2(buildPropFiles[--buildPropMounted].path, MNT_DETACH);
            while (mounted > 0) umount2(plan.areas[--mounted].file.path, MNT_DETACH);
        }
        __atomic_store_n(&shared.get()->error, reply.error, __ATOMIC_RELAXED);
        __atomic_store_n(&shared.get()->done, 1u, __ATOMIC_RELEASE);
        __android_log_print(reply.error ? ANDROID_LOG_ERROR : ANDROID_LOG_INFO, kTag,
                            "companion post-specialize shared status: areas=%u build_props=%zu status=%d uid=%d pidfd_bound=yes mode=%s",
                            reply.count, buildPropMounted, reply.error, request.uid,
                            kViewMode == ViewMode::LocalManufacturer ? "local" : "relay");
    }
    // Temporary paths belong to the worker's original /dev, even if the app
    // switched to a different filesystem view during specialization.
    if (ownNamespace.get() >= 0) setns(ownNamespace.get(), CLONE_NEWNS);
    for (size_t i = 0; i < kMaxAreas; ++i) {
        if (temporary[i][0]) unlink(temporary[i]);
        if (snapshots[i] >= 0) close(snapshots[i]);
    }
    free(allocatedPlan);
}

bool childGetprop(char* output, size_t capacity) {
    int descriptors[2];
    if (pipe2(descriptors, O_CLOEXEC) != 0) return false;
    const pid_t child = fork();
    if (child == 0) {
        close(descriptors[0]);
        if (dup2(descriptors[1], STDOUT_FILENO) < 0) _exit(126);
        close(descriptors[1]);
        execl("/system/bin/getprop", "getprop", static_cast<char*>(nullptr));
        _exit(127);
    }
    close(descriptors[1]);
    if (child < 0) { close(descriptors[0]); return false; }
    timespec now{};
    clock_gettime(CLOCK_MONOTONIC, &now);
    const int64_t deadline = now.tv_sec * 1000LL + now.tv_nsec / 1000000 + 3000;
    size_t used = 0;
    bool eof = false;
    while (used + 1 < capacity) {
        clock_gettime(CLOCK_MONOTONIC, &now);
        const int remaining = static_cast<int>(deadline - (now.tv_sec * 1000LL + now.tv_nsec / 1000000));
        if (remaining <= 0) break;
        pollfd descriptor{descriptors[0], POLLIN | POLLHUP, 0};
        const int ready = poll(&descriptor, 1, remaining);
        if (ready < 0 && errno == EINTR) continue;
        if (ready <= 0) break;
        const ssize_t length = read(descriptors[0], output + used, capacity - used - 1);
        if (length < 0 && errno == EINTR) continue;
        if (length < 0) break;
        if (length == 0) { eof = true; break; }
        used += static_cast<size_t>(length);
    }
    close(descriptors[0]);
    output[used] = '\0';
    int status = 0;
    pid_t waited = 0;
    for (int attempt = 0; attempt < 100 && eof; ++attempt) {
        waited = waitpid(child, &status, WNOHANG);
        if (waited == child || (waited < 0 && errno != EINTR)) break;
        usleep(10000);
    }
    if (waited != child) {
        kill(child, SIGKILL);
        while (waitpid(child, &status, 0) < 0 && errno == EINTR) {}
        return false;
    }
    return eof && WIFEXITED(status) && WEXITSTATUS(status) == 0;
}

bool listingValue(const char* listing, const char* key, char* output, size_t capacity, bool allowMissing) {
    char prefix[160];
    snprintf(prefix, sizeof(prefix), "[%s]: [", key);
    const size_t prefixLength = strlen(prefix);
    const char* line = listing;
    output[0] = '\0';
    while (*line) {
        const char* end = strchr(line, '\n');
        if (!end) end = line + strlen(line);
        if (strncmp(line, prefix, prefixLength) == 0) {
            const char* value = line + prefixLength;
            if (end <= value || end[-1] != ']') return false;
            const size_t length = static_cast<size_t>(end - value - 1);
            if (length >= capacity) return false;
            memcpy(output, value, length);
            output[length] = '\0';
            return true;
        }
        line = *end ? end + 1 : end;
    }
    return allowMissing;
}

struct ExpectedValue { const char* value; bool matches; };
void verifyCallback(void* cookie, const char*, const char* value, uint32_t serial) {
    auto* expected = static_cast<ExpectedValue*>(cookie);
    expected->matches = strcmp(value, expected->value) == 0 &&
        (serial & (kLongPropertyFlag | 1u)) == 0 && (serial >> 24) == strlen(value);
}

bool verifyNativeKey(const char* key, const char* expected) {
    char direct[PROP_VALUE_MAX]{};
    const int length = __system_property_get(key, direct);
    if (length != static_cast<int>(strlen(expected)) || strcmp(direct, expected) != 0) return false;
    const prop_info* property = __system_property_find(key);
    if (!property) return expected[0] == '\0';
    char name[128]{}, value[PROP_VALUE_MAX]{};
    const int read = __system_property_read(property, name, value);
    ExpectedValue callback{expected, false};
    __system_property_read_callback(property, verifyCallback, &callback);
    return read == length && strcmp(name, key) == 0 && strcmp(value, expected) == 0 && callback.matches;
}

struct AliasCheck { unsigned mismatches; unsigned uncovered; };
void checkAlias(void* cookie, const char* name, const char* value, uint32_t) {
    auto* check = static_cast<AliasCheck*>(cookie);
    if (const auto* direct = directProperty(name)) {
        if (strcmp(value, direct->value) != 0) ++check->mismatches;
        return;
    }
    const char* expected = identityPropertyOverride(name);
    if (expected) {
        if (strcmp(value, expected) == 0) return;
        if (expected[0] == '\0') { ++check->mismatches; return; }
        const auto* field = identityFieldForProperty(name);
        char root[80];
        snprintf(root, sizeof(root), "ro.product.%s", field->property);
        if (strcmp(name, root) == 0 || strcmp(value, field->hostValue) == 0 ||
            (strncmp(name, "ro.product.vendor.", 18) == 0 && !emptyOrUnknown(value))) {
            ++check->mismatches;
        } else if (!emptyOrUnknown(value)) {
            ++check->uncovered;
        }
        return;
    }
    for (const auto& alias : kDirectProperties) {
        if (strcmp(name, alias.property) == 0 && strcmp(value, alias.value) != 0) ++check->mismatches;
    }
}
void enumerateForAliases(const prop_info* property, void* cookie) {
    __system_property_read_callback(property, checkAlias, cookie);
}

}  // namespace

bool appDebugLogEnabled() {
    return gAppDebugLogEnabled;
}

void propertyCompanion(int socket) {
    // Never change the persistent root companion's own mount namespace.
    const pid_t worker = fork();
    if (worker == 0) {
        companionWork(socket);
        close(socket);
        _exit(0);
    }
    close(socket);
    if (worker > 0) {
        while (waitpid(worker, nullptr, 0) < 0 && errno == EINTR) {}
    }
}

bool preparePropertyView(zygisk::Api* api, int targetUid, const char* package, void** pendingState) {
    gAppDebugLogEnabled = false;
    if (!pendingState) { errno = EINVAL; return false; }
    *pendingState = nullptr;
    Fd socket(api->connectCompanion());
    if (socket.get() < 0) return false;
    socketTimeout(socket.get());
    uint32_t ready = 0;
    ScopeRequest scope{};
    scope.protocol = kProtocol; scope.pid = getpid(); scope.uid = targetUid;
    if (!package || strlen(package) >= sizeof(scope.package)) return false;
    strcpy(scope.package, package);
    if (!transferBytes(socket.get(), &ready, sizeof(ready), false) || ready != kProtocol ||
        !sendPacket(socket.get(), &scope, sizeof(scope), nullptr, 0, true)) return false;
    ScopeReply scopeReply{};
    int unused[kMaxAreas];
    size_t unusedCount = 0;
    const bool scopeReceived = receivePacket(socket.get(), &scopeReply, sizeof(scopeReply), unused, &unusedCount);
    for (size_t i = 0; i < unusedCount; ++i) close(unused[i]);
    if (!scopeReceived || unusedCount || scopeReply.protocol != kProtocol || scopeReply.error ||
        scopeReply.debugLog > 1 || scopeReply.usePidfdSetns > 1 ||
        (scopeReply.mode != static_cast<uint32_t>(ViewMode::RelayFull) &&
         scopeReply.mode != static_cast<uint32_t>(ViewMode::LocalManufacturer))) return false;
    kRuntimeProfile = scopeReply.profile;
    kViewMode = static_cast<ViewMode>(scopeReply.mode);
    gAppDebugLogEnabled = scopeReply.debugLog == 1;
    // One diagnostic line per specialized process: which app requested the view
    // and the identity it will observe. Without it a report can only show that
    // the feature is enabled, not whether it reached a particular package.
    if (kViewMode == ViewMode::LocalManufacturer) {
        MASKCPU_APP_LOG(ANDROID_LOG_INFO, kTag,
                        "property view scope: mode=local package=%s uid=%d pid=%d manufacturer=%s",
                        package, targetUid, getpid(), kIdentity[3].value);
    } else {
        MASKCPU_APP_LOG(ANDROID_LOG_INFO, kTag,
                        "property view scope: package=%s uid=%d pid=%d brand=%s device=%s product=%s "
                        "manufacturer=%s model=%s",
                        package, targetUid, getpid(), kIdentity[0].value, kIdentity[1].value,
                        kIdentity[2].value, kIdentity[3].value, kIdentity[4].value);
    }
    captureHostIdentity();
    Fd stateFd(memfd_create("maskcpu-view-status", MFD_CLOEXEC));
    if (stateFd.get() < 0 || ftruncate(stateFd.get(), sysconf(_SC_PAGESIZE)) != 0) {
        MASKCPU_APP_LOG(ANDROID_LOG_ERROR, kTag, "shared status create failed: %s", strerror(errno));
        return false;
    }
    StatusPage status(stateFd.get());
    if (!status.get()) {
        MASKCPU_APP_LOG(ANDROID_LOG_ERROR, kTag, "shared status map failed: %s", strerror(errno));
        return false;
    }
    status.get()->protocol = kProtocol;
    Request request{};
    request.protocol = kProtocol;
    request.pid = getpid();
    request.uid = targetUid;
    if (scopeReply.usePidfdSetns == 1) {
        if (unshare(CLONE_NEWNS) != 0) {
            MASKCPU_APP_LOG(ANDROID_LOG_ERROR, kTag, "private namespace failed: %s", strerror(errno));
            return false;
        }
        const int requestFds[] = {stateFd.get()};
        if (!sendPacket(socket.get(), &request, sizeof(request), requestFds, 1, true)) {
            MASKCPU_APP_LOG(ANDROID_LOG_ERROR, kTag, "companion request failed: %s", strerror(errno));
            return false;
        }
    } else {
        Fd parentNamespace(open("/proc/thread-self/ns/mnt", O_RDONLY | O_CLOEXEC));
        if (!namespaceId(parentNamespace.get(), &request.parentNamespace) || unshare(CLONE_NEWNS) != 0) {
            MASKCPU_APP_LOG(ANDROID_LOG_ERROR, kTag, "private namespace failed: %s", strerror(errno));
            return false;
        }
        Fd targetNamespace(open("/proc/thread-self/ns/mnt", O_RDONLY | O_CLOEXEC));
        if (targetNamespace.get() < 0) {
            MASKCPU_APP_LOG(ANDROID_LOG_ERROR, kTag, "target namespace open failed: %s", strerror(errno));
            return false;
        }
        const int requestFds[] = {targetNamespace.get(), stateFd.get()};
        if (!sendPacket(socket.get(), &request, sizeof(request), requestFds, 2, true)) {
            MASKCPU_APP_LOG(ANDROID_LOG_ERROR, kTag, "companion request failed: %s", strerror(errno));
            return false;
        }
    }
    Reply reply{};
    int snapshots[kMaxAreas];
    size_t count = 0;
    const bool received = receivePacket(socket.get(), &reply, sizeof(reply), snapshots, &count);
    for (size_t i = 0; i < count; ++i) close(snapshots[i]);
    for (int& snapshot : snapshots) snapshot = -1;
    bool success = false;
    if (received && reply.protocol == kProtocol && reply.error == 0 && count == 0 && reply.count <= kMaxAreas) {
        bool pathsValid = true;
        for (size_t i = 0; i < reply.count; ++i) {
            pathsValid &= strnlen(reply.areas[i].path, sizeof(reply.areas[i].path)) < sizeof(reply.areas[i].path) &&
                isPropertyAreaPath(reply.areas[i].path);
        }
        if (!pathsValid) errno = EPROTO;
        SnapshotOpenStatus status{};
        const bool opened = pathsValid && openReadOnlySnapshots(reply.areas, reply.count, snapshots, &status) == 0;
        const int remapped = opened ? remapSnapshots(reply.areas, snapshots, reply.count) : -1;
        success = remapped >= 0;
        const int error = success ? 0 : errno;
        MASKCPU_APP_LOG(success ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, kTag,
                        "private property view: areas=%u patches=%u reply_fds=%zu local_readonly=%s opened=%zu unmapped=%zu remapped=%d error=%s",
                        reply.count, reply.patches, count, opened ? "yes" : "no", status.opened, status.skipped,
                        remapped, error ? strerror(error) : "none");
        if (!opened) {
            const char* path = status.failedArea < reply.count ? reply.areas[status.failedArea].path : "<none>";
            MASKCPU_APP_LOG(ANDROID_LOG_ERROR, kTag, "snapshot reader failed: step=%s path=%s errno=%d",
                            pathsValid ? status.step : "reply-path", path, error);
        }
    } else {
        MASKCPU_APP_LOG(ANDROID_LOG_ERROR, kTag,
                        "property view reply failed: received=%s protocol=0x%x expected=0x%x status=%d fds=%zu areas=%u errno=%d",
                        received ? "yes" : "no", reply.protocol, kProtocol, reply.error, count, reply.count, errno);
    }
    for (int snapshot : snapshots) if (snapshot >= 0) close(snapshot);
    if (success) *pendingState = status.release();
    return success;
}

bool finalizePropertyView(void* opaque) {
    auto* status = static_cast<SharedViewStatus*>(opaque);
    if (!status) return false;
    bool completed = false;
    int error = EPROTO;
    if (status->protocol == kProtocol) {
        __atomic_store_n(&status->appReady, 1u, __ATOMIC_RELEASE);
        completed = waitForSharedFlag(&status->done, 10000);
        error = completed ? status->error : errno;
    }
    const bool success = completed && error == 0;
    MASKCPU_APP_LOG(success ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, kTag,
                    "post-specialize shared status: completed=%s status=%d ready=%s (no post socket IPC)",
                    completed ? "yes" : "no", error, success ? "yes" : "no");
    munmap(opaque, static_cast<size_t>(sysconf(_SC_PAGESIZE)));
    return success;
}

// The self-check mirrors the injection policy: a long target cannot be patched in
// a readonly property area, a property the host never defines stays absent, and a
// dedicated attestation property without a target keeps the host's record. Those
// are intentional outcomes, not failures.
static bool policySkipped(const char* expected, const char* actual) {
    if (!expected || expected[0] == '\0') return true;
    if (strlen(expected) >= kPropertyValueBytes) return true;
    return !actual || actual[0] == '\0';
}

static bool verifyPolicy(const char* expected, const char* actual, bool preserveHost = false) {
    // A preserved host field must match even when empty or absent. The B-view
    // exceptions must not silently accept a changed or missing host SPL.
    if (preserveHost) return expected && actual && strcmp(actual, expected) == 0;
    if (policySkipped(expected, actual)) return true;
    return strcmp(actual, expected) == 0;
}

bool expectedRewrittenBuildPropLive(const char* key, char* liveOut, size_t liveCapacity) {
    if (!key || strncmp(key, "ro.", 3) != 0 || !liveOut || liveCapacity < PROP_VALUE_MAX) return false;
    const prop_info* property = __system_property_find(key);
    if (!property) return false;
    bool isLong = false;
    __system_property_read_callback(property, captureLongProperty, &isLong);
    if (isLong) return false;
    char live[PROP_VALUE_MAX]{};
    const int length = __system_property_get(key, live);
    if (length < 0 || static_cast<size_t>(length) >= liveCapacity) return false;
    if (kViewMode == ViewMode::LocalManufacturer) {
        if (strcmp(key, "ro.product.manufacturer") == 0) {
            if (strcmp(kIdentity[3].hostValue, kIdentity[3].value) == 0 ||
                strcmp(live, kIdentity[3].value) != 0) {
                return false;
            }
            strcpy(liveOut, live);
            return true;
        }
        if (strcmp(key, "ro.product.manufacturer_for_attestation") == 0 &&
            !gLocalHostAttestManufacturerLong &&
            strcmp(gLocalHostAttestManufacturer, kIdentity[3].value) != 0 &&
            strcmp(live, kIdentity[3].value) == 0) {
            strcpy(liveOut, live);
            return true;
        }
        return false;
    }
    const auto* direct = directProperty(key);
    const char* expected = direct ? direct->value : identityPropertyOverride(key);
    if (!expected) return false;
    if (direct && direct->value == direct->hostValue) return false;
    if (!direct && expected[0] == '\0') return false;
    const char* hostValue = direct ? direct->hostValue : nullptr;
    if (!hostValue) {
        const auto* field = identityFieldForProperty(key);
        if (!field) return false;
        hostValue = field->hostValue;
    }
    if (strcmp(hostValue, expected) == 0) return false;
    if (strcmp(live, expected) != 0) return false;
    strcpy(liveOut, live);
    return true;
}

bool verifyBuildPropText(const char* path, const char* text, size_t size,
                         unsigned* checked, unsigned* mismatches) {
    if (!text || !checked || !mismatches) return false;
    const char* cursor = text;
    const char* const end = text + size;
    unsigned localMismatches = 0;
    while (cursor < end) {
        const char* lineEnd = static_cast<const char*>(
            memchr(cursor, '\n', static_cast<size_t>(end - cursor)));
        const char* contentEnd = lineEnd ? lineEnd : end;
        const char* nextCursor = lineEnd ? lineEnd + 1 : end;
        if (contentEnd > cursor && contentEnd[-1] == '\r') --contentEnd;

        BuildPropAssignment assignment{};
        if (parseBuildPropAssignment(cursor, contentEnd, &assignment) && assignment.keyLength < 128) {
            char key[128]{};
            memcpy(key, assignment.keyBegin, assignment.keyLength);
            char live[PROP_VALUE_MAX]{};
            if (expectedRewrittenBuildPropLive(key, live, sizeof(live))) {
                ++(*checked);
                const size_t liveLength = strlen(live);
                if (assignment.valueLength != liveLength ||
                    memcmp(assignment.valueBegin, live, liveLength) != 0) {
                    ++(*mismatches);
                    ++localMismatches;
                    MASKCPU_APP_LOG(ANDROID_LOG_ERROR, kTag,
                                    "build.prop mismatch: path=%s key=%s runtime=%s",
                                    path ? path : "<inline>", key, live);
                }
            }
        }
        cursor = nextCursor;
    }
    return localMismatches == 0;
}

// Only files this view projected are checked: they live on the /dev tmpfs and
// therefore report that filesystem's device id. Partition files that stayed
// original (root-only, unchanged, or skipped while labelling) keep their own
// device and are reported as unprojected instead of as mismatches.
bool verifyBuildPropFiles() {
    struct stat devInfo{};
    const bool devKnown = stat("/dev", &devInfo) == 0;
    struct SeenFile { uint64_t device; uint64_t inode; };
    SeenFile seen[sizeof(kBuildPropPaths) / sizeof(kBuildPropPaths[0])]{};
    size_t seenCount = 0;
    unsigned readable = 0, projected = 0, checked = 0, mismatches = 0;
    for (const char* candidate : kBuildPropPaths) {
        Fd file(open(candidate, O_RDONLY | O_CLOEXEC));
        if (file.get() < 0) continue;
        struct stat info{};
        if (fstat(file.get(), &info) != 0 || !S_ISREG(info.st_mode)) continue;
        bool duplicate = false;
        for (size_t i = 0; i < seenCount; ++i) {
            if (seen[i].device == static_cast<uint64_t>(info.st_dev) &&
                seen[i].inode == static_cast<uint64_t>(info.st_ino)) {
                duplicate = true;
                break;
            }
        }
        if (duplicate) continue;
        if (seenCount < sizeof(seen) / sizeof(seen[0])) {
            seen[seenCount++] = {static_cast<uint64_t>(info.st_dev), static_cast<uint64_t>(info.st_ino)};
        }
        if (info.st_size <= 0 || static_cast<uint64_t>(info.st_size) > kMaxBuildPropBytes) continue;
        ++readable;
        if (!devKnown || static_cast<uint64_t>(info.st_dev) != static_cast<uint64_t>(devInfo.st_dev)) continue;
        ++projected;
        char* text = nullptr;
        if (readRegularFileText(file.get(), static_cast<size_t>(info.st_size), &text) != 0) continue;
        verifyBuildPropText(candidate, text, static_cast<size_t>(info.st_size), &checked, &mismatches);
        free(text);
    }
    MASKCPU_APP_LOG(mismatches == 0 ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, kTag,
                    "build.prop view: readable=%u projected=%u checked=%u mismatches=%u verified=%s",
                    readable, projected, checked, mismatches, mismatches == 0 ? "yes" : "no");
    return mismatches == 0;
}

bool verifyPropertyView() {
    if (kViewMode == ViewMode::LocalManufacturer) {
        bool nativeOk = verifyNativeKey("ro.product.manufacturer", kIdentity[3].value);
        char manufacturer[PROP_VALUE_MAX]{}, attest[PROP_VALUE_MAX]{};
        __system_property_get("ro.product.manufacturer", manufacturer);
        const bool attestPresent = __system_property_find("ro.product.manufacturer_for_attestation") != nullptr;
        const bool hostAttestLong = gLocalHostAttestManufacturerLong;
        if (attestPresent) {
            __system_property_get("ro.product.manufacturer_for_attestation", attest);
            if (hostAttestLong) {
                bool remainsLong = false;
                __system_property_read_callback(__system_property_find("ro.product.manufacturer_for_attestation"),
                                                captureLongProperty, &remainsLong);
                nativeOk &= remainsLong;
            } else {
                nativeOk &= verifyNativeKey("ro.product.manufacturer_for_attestation", kIdentity[3].value);
            }
        }
        MASKCPU_APP_LOG(nativeOk ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, kTag,
                        "native local manufacturer=%s attest=%s verified=%s",
                        manufacturer, attestPresent ? attest : "<absent>", nativeOk ? "yes" : "no");

        constexpr size_t listingCapacity = 1024 * 1024;
        char* listing = static_cast<char*>(malloc(listingCapacity));
        bool childOk = listing && childGetprop(listing, listingCapacity);
        char child[PROP_VALUE_MAX]{}, childAttest[512]{};
        if (childOk) {
            childOk &= listingValue(listing, "ro.product.manufacturer", child, sizeof(child), false) &&
                strcmp(child, kIdentity[3].value) == 0;
            if (!hostAttestLong) {
                const bool attestListed = listingValue(listing, "ro.product.manufacturer_for_attestation",
                                                       childAttest, sizeof(childAttest), !attestPresent);
                childOk &= attestListed && (!attestPresent
                    ? !childAttest[0]
                    : strcmp(childAttest, kIdentity[3].value) == 0);
            }
        }
        free(listing);
        MASKCPU_APP_LOG(childOk ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, kTag,
                        "child local manufacturer=%s attest=%s verified=%s",
                        child, childAttest[0] ? childAttest : "<empty>", childOk ? "yes" : "no");
        const bool buildPropOk = verifyBuildPropFiles();
        const bool complete = nativeOk && childOk && buildPropOk;
        MASKCPU_APP_LOG(complete ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, kTag,
                        "local manufacturer native/child complete=%s", complete ? "yes" : "no");
        return complete;
    }
    char native[kIdentityCount][PROP_VALUE_MAX]{}, attest[kIdentityCount][PROP_VALUE_MAX]{};
    char vendor[kIdentityCount][PROP_VALUE_MAX]{};
    bool nativeOk = true;
    for (size_t i = 0; i < kIdentityCount; ++i) {
        char key[128];
        snprintf(key, sizeof(key), "ro.product.%s", kIdentity[i].property);
        __system_property_get(key, native[i]);
        nativeOk &= verifyNativeKey(key, kIdentity[i].value);
        snprintf(key, sizeof(key), "ro.product.%s_for_attestation", kIdentity[i].property);
        __system_property_get(key, attest[i]);
        nativeOk &= verifyPolicy(identityPropertyOverride(key), attest[i]);
        snprintf(key, sizeof(key), "ro.product.vendor.%s", kIdentity[i].property);
        __system_property_get(key, vendor[i]);
        const auto* expectedVendor = directProperty(key);
        nativeOk &= expectedVendor ? strcmp(vendor[i], expectedVendor->value) == 0 :
            (emptyOrUnknown(vendor[i]) || strcmp(vendor[i], kIdentity[i].value) == 0);
    }
    char nativeSoc[PROP_VALUE_MAX]{};
    __system_property_get("ro.soc.model", nativeSoc);
    nativeOk &= verifyNativeKey("ro.soc.model", kSocModel);
    for (const auto& field : kDirectProperties) {
        char actual[PROP_VALUE_MAX]{};
        if (__system_property_get(field.property, actual) == 0) actual[0] = '\0';
        const bool preserveHost = field.value == field.hostValue;
        nativeOk &= verifyPolicy(field.value, actual, preserveHost);
        if (preserveHost) nativeOk &= verifyNativeKey(field.property, field.value);
    }
    AliasCheck aliases{};
    if (__system_property_foreach(enumerateForAliases, &aliases) != 0) ++aliases.mismatches;
    MASKCPU_APP_LOG(ANDROID_LOG_INFO, kTag, "native tuple=%s/%s/%s/%s/%s SOC_MODEL=%s APIs_verified=%s",
                    native[0], native[1], native[2], native[3], native[4], nativeSoc, nativeOk ? "yes" : "no");
    MASKCPU_APP_LOG(ANDROID_LOG_INFO, kTag, "native FOR props=%s/%s/%s/%s/%s",
                    attest[0][0] ? attest[0] : "<empty>", attest[1][0] ? attest[1] : "<empty>",
                    attest[2][0] ? attest[2] : "<empty>", attest[3][0] ? attest[3] : "<empty>",
                    attest[4][0] ? attest[4] : "<empty>");
    MASKCPU_APP_LOG(ANDROID_LOG_INFO, kTag, "native vendor fallback=%s/%s/%s/%s/%s",
                    vendor[0][0] ? vendor[0] : "<empty>", vendor[1][0] ? vendor[1] : "<empty>",
                    vendor[2][0] ? vendor[2] : "<empty>", vendor[3][0] ? vendor[3] : "<empty>",
                    vendor[4][0] ? vendor[4] : "<empty>");

    constexpr size_t listingCapacity = 1024 * 1024;
    char* listing = static_cast<char*>(malloc(listingCapacity));
    bool childOk = listing && childGetprop(listing, listingCapacity);
    char child[kIdentityCount][PROP_VALUE_MAX]{}, childAttest[kIdentityCount][PROP_VALUE_MAX]{};
    char childSoc[PROP_VALUE_MAX]{};
    if (childOk) {
        for (size_t i = 0; i < kIdentityCount; ++i) {
            char key[128];
            snprintf(key, sizeof(key), "ro.product.%s", kIdentity[i].property);
            childOk &= listingValue(listing, key, child[i], sizeof(child[i]), false) &&
                strcmp(child[i], kIdentity[i].value) == 0;
            snprintf(key, sizeof(key), "ro.product.%s_for_attestation", kIdentity[i].property);
            childOk &= listingValue(listing, key, childAttest[i], sizeof(childAttest[i]), true) &&
                verifyPolicy(identityPropertyOverride(key), childAttest[i]);
        }
        childOk &= listingValue(listing, "ro.soc.model", childSoc, sizeof(childSoc), false) &&
            strcmp(childSoc, kSocModel) == 0;
        for (const auto& alias : kDirectProperties) {
            char value[PROP_VALUE_MAX]{};
            listingValue(listing, alias.property, value, sizeof(value), true);
            childOk &= verifyPolicy(alias.value, value, alias.value == alias.hostValue);
        }
    }
    free(listing);
    MASKCPU_APP_LOG(childOk ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, kTag,
                    "child getprop tuple=%s/%s/%s/%s/%s SOC_MODEL=%s FOR_props_empty=%s verified=%s",
                    child[0], child[1], child[2], child[3], child[4], childSoc,
                    childOk ? "yes" : "not verified", childOk ? "yes" : "no");
    // Partition aliases and uncovered properties are reported for diagnosis, but
    // only the properties the policy actually claims decide completeness.
    const bool buildPropOk = verifyBuildPropFiles();
    const bool complete = nativeOk && childOk && buildPropOk;
    MASKCPU_APP_LOG(complete ? ANDROID_LOG_INFO : ANDROID_LOG_ERROR, kTag,
                    "native/child identity complete=%s alias_mismatches=%u (informational) "
                    "uncovered_partition_aliases=%u",
                    complete ? "yes" : "no", aliases.mismatches, aliases.uncovered);
    return complete;
}

}  // namespace maskcpu

REGISTER_ZYGISK_COMPANION(maskcpu::propertyCompanion)

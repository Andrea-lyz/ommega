// SPDX-License-Identifier: MIT
// Production planning/native policy and JNI cache paths against memory-only mocks.
// Never call prepare/finalizePropertyView, companionWork, childGetprop or mount APIs.
#include <assert.h>
#include <map>
#include <memory>
#include <string>
#include <vector>
#include "zygisk.hpp"
#include "../src/property_view.cpp"
// Expose only the existing Java transaction to the test, not a runtime test API.
#define private public
#include "../src/main.cpp"
#undef private

namespace mock {
constexpr char kSpl[] = "ro.build.version.security_patch";
constexpr char kBuildDateUtc[] = "ro.build.date.utc";
std::map<std::string, prop_info> properties;
unsigned gets = 0, finds = 0, reads = 0, callbacks = 0;
bool badRead = false, badCallback = false;
const char* badValue = "B-SPL";

void put(const char* name, const char* value) {
    auto& record = properties[name];
    record = {};
    strcpy(record.name, name);
    strcpy(record.value, value);
    record.serial = static_cast<uint32_t>(strlen(value)) << 24;
}

void profile(const char* host, const char* target,
             const char* hostDate = "1796714940", const char* targetDate = "1765979644") {
    properties.clear();
    for (size_t i = 0; i < maskcpu::kProfileCount; ++i) {
        strcpy(maskcpu::kRuntimeProfile.values[i], i >= 5 && i < 10 ? "" : "B-value");
        put(maskcpu::kProfileKeys[i], "A-value");
    }
    for (const auto& item : std::map<size_t, const char*>{
        {21, targetDate}, {32, "36"}, {33, target}, {36, "0"}, {37, "31"}, {38, "23"},
        {39, "arm64-v8a"}, {40, ""}, {41, "arm64-v8a"}, {52, "36.1"}, {53, "REL"}, {54, ""}})
        strcpy(maskcpu::kRuntimeProfile.values[item.first], item.second);
    put(kBuildDateUtc, hostDate);
    put(kSpl, host);
    maskcpu::captureHostIdentity();
}

struct String : _jstring { std::string text; };
struct Array : _jobjectArray { std::vector<jobject> values; };
struct Class : _jclass { std::string name; };
struct Field { std::string name; std::string signature; jvalue value{}; };
std::map<std::string, Class> classes;
std::map<std::string, Field> fields;
std::vector<std::unique_ptr<String>> strings;
std::vector<std::unique_ptr<Array>> arrays;
std::string javaSpl, failWrite;
long long javaBuildTimeMs = 0;
unsigned splWrites = 0, timeWrites = 0, writes = 0;
bool pendingException = false, oldAndroid = false, missingSpl = false, missingTime = false;
bool failSplReadAfterWrites = false, failTimeReadAfterWrites = false;
_jthrowable exception;

jstring newString(JNIEnv*, const char* text) {
    auto value = std::make_unique<String>();
    value->text = text;
    auto result = value.get();
    strings.push_back(std::move(value));
    return result;
}
jclass findClass(JNIEnv*, const char* name) {
    auto& owner = classes[name]; owner.name = name; return &owner;
}
jfieldID fieldId(JNIEnv* env, jclass owner, const char* name, const char* signature) {
    const bool optionalAbsent = oldAndroid &&
        (strstr(name, "FOR_ATTESTATION") || !strcmp(name, "RELEASE_OR_CODENAME") ||
         !strcmp(name, "RELEASE_OR_PREVIEW_DISPLAY") || !strcmp(name, "SDK_INT_FULL") ||
         !strcmp(name, "RESOURCES_SDK_INT_FULL"));
    if (optionalAbsent || (missingSpl && !strcmp(name, "SECURITY_PATCH")) ||
        (missingTime && !strcmp(name, "TIME"))) {
        pendingException = true; return nullptr;
    }
    const std::string key = static_cast<Class*>(owner)->name + "." + name;
    auto found = fields.find(key);
    if (found == fields.end()) {
        Field field; field.name = name; field.signature = signature;
        if (!strcmp(signature, "Ljava/lang/String;"))
            field.value.l = newString(env, !strcmp(name, "SECURITY_PATCH") ? javaSpl.c_str() : "A-cache");
        else if (!strcmp(signature, "[Ljava/lang/String;")) {
            auto array = std::make_unique<Array>();
            field.value.l = array.get(); arrays.push_back(std::move(array));
        } else if (!strcmp(signature, "I")) field.value.i = 31;
        else field.value.j = !strcmp(name, "TIME") ? javaBuildTimeMs : 1000;
        found = fields.emplace(key, std::move(field)).first;
    }
    return reinterpret_cast<jfieldID>(&found->second);
}
Field& field(jfieldID id) { return *reinterpret_cast<Field*>(id); }
bool fail(Field& value) {
    ++writes;
    if (value.name == "SECURITY_PATCH") ++splWrites;
    if (value.name == "TIME") ++timeWrites;
    if (value.name != failWrite) return false;
    failWrite.clear(); pendingException = true; return true;
}
JNINativeInterface table{};
JNIEnv env{&table};
void java(const char* patch, bool old = false, long long buildTimeSec = 1796714940LL) {
    fields.clear(); classes.clear(); strings.clear(); arrays.clear();
    javaSpl = patch; javaBuildTimeMs = buildTimeSec * 1000LL;
    oldAndroid = old; missingSpl = false; missingTime = false; failWrite.clear();
    splWrites = timeWrites = writes = 0;
    pendingException = failSplReadAfterWrites = failTimeReadAfterWrites = false;
    table = {};
    table.FindClass = findClass;
    table.GetStaticFieldID = fieldId;
    table.NewStringUTF = newString;
    table.GetStringUTFChars = [](JNIEnv*, jstring value, jboolean*) { return static_cast<String*>(value)->text.c_str(); };
    table.ReleaseStringUTFChars = [](JNIEnv*, jstring, const char*) {};
    table.DeleteLocalRef = [](JNIEnv*, jobject) {};
    table.ExceptionCheck = [](JNIEnv*) -> jboolean { return pendingException; };
    table.ExceptionOccurred = [](JNIEnv*) -> jthrowable { return pendingException ? &exception : nullptr; };
    table.ExceptionClear = [](JNIEnv*) { pendingException = false; };
    table.IsInstanceOf = [](JNIEnv*, jobject value, jclass owner) -> jboolean {
        return value == &exception && static_cast<Class*>(owner)->name == "java/lang/NoSuchFieldError";
    };
    table.GetStaticObjectField = [](JNIEnv*, jclass, jfieldID id) -> jobject {
        if (field(id).name == "SECURITY_PATCH" && failSplReadAfterWrites && writes) return nullptr;
        return field(id).value.l;
    };
    table.GetStaticIntField = [](JNIEnv*, jclass, jfieldID id) { return field(id).value.i; };
    table.GetStaticLongField = [](JNIEnv*, jclass, jfieldID id) {
        if (field(id).name == "TIME" && failTimeReadAfterWrites && writes) return field(id).value.j + 1000;
        return field(id).value.j;
    };
    table.SetStaticObjectField = [](JNIEnv*, jclass, jfieldID id, jobject value) {
        if (!fail(field(id))) field(id).value.l = value;
    };
    table.SetStaticIntField = [](JNIEnv*, jclass, jfieldID id, jint value) {
        if (!fail(field(id))) field(id).value.i = value;
    };
    table.SetStaticLongField = [](JNIEnv*, jclass, jfieldID id, jlong value) {
        if (!fail(field(id))) field(id).value.j = value;
    };
    table.NewObjectArray = [](JNIEnv*, jsize count, jclass, jobject initial) -> jobjectArray {
        auto value = std::make_unique<Array>(); value->values.resize(count, initial);
        auto result = value.get(); arrays.push_back(std::move(value)); return result;
    };
    table.GetArrayLength = [](JNIEnv*, jarray value) { return static_cast<jsize>(static_cast<Array*>(value)->values.size()); };
    table.GetObjectArrayElement = [](JNIEnv*, jobjectArray value, jsize index) { return static_cast<Array*>(value)->values.at(index); };
    table.SetObjectArrayElement = [](JNIEnv*, jobjectArray value, jsize index, jobject element) {
        static_cast<Array*>(value)->values.at(index) = element;
    };
}
std::string text(const char* owner, const char* name) {
    const auto id = fieldId(&env, findClass(&env, owner), name, "Ljava/lang/String;");
    return static_cast<String*>(field(id).value.l)->text;
}
} // namespace mock

extern "C" int __system_property_get(const char* name, char* value) {
    if (!strcmp(name, mock::kSpl) || !strcmp(name, mock::kBuildDateUtc)) ++mock::gets;
    const auto found = mock::properties.find(name);
    strcpy(value, found == mock::properties.end() ? "" : found->second.value);
    return static_cast<int>(strlen(value));
}
extern "C" const prop_info* __system_property_find(const char* name) {
    if (!strcmp(name, mock::kSpl) || !strcmp(name, mock::kBuildDateUtc)) ++mock::finds;
    const auto found = mock::properties.find(name);
    return found == mock::properties.end() ? nullptr : &found->second;
}
extern "C" int __system_property_read(const prop_info* record, char* name, char* value) {
    if (!strcmp(record->name, mock::kSpl) || !strcmp(record->name, mock::kBuildDateUtc)) ++mock::reads;
    strcpy(name, record->name); strcpy(value, mock::badRead ? mock::badValue : record->value);
    return static_cast<int>(strlen(value));
}
extern "C" void __system_property_read_callback(const prop_info* record,
        void (*callback)(void*, const char*, const char*, uint32_t), void* cookie) {
    if (!strcmp(record->name, mock::kSpl) || !strcmp(record->name, mock::kBuildDateUtc)) ++mock::callbacks;
    callback(cookie, record->name, mock::badCallback ? mock::badValue : record->value, record->serial);
}
extern "C" int __system_property_foreach(void (*callback)(const prop_info*, void*), void* cookie) {
    for (const auto& entry : mock::properties) callback(&entry.second, cookie);
    return 0;
}

static void nativePolicy(const char* host, const char* target) {
    using namespace maskcpu;
    mock::profile(host, target);
    const auto* patch = directProperty(mock::kSpl);
    assert(patch && patch->value == patch->hostValue && !strcmp(patch->value, host));
    assert(!strcmp(kRuntimeProfile.values[33], target));
    auto plan = std::make_unique<Plan>();
    const auto* record = __system_property_find(mock::kSpl);
    PropertyContext context{plan.get(), record};
    planProperty(&context, record->name, record->value, record->serial);
    assert(!plan->error && plan->count == 0 && plan->patches == 0);
    assert(plan->directFound[23]);
    for (size_t i = 0; i < kDirectCount; ++i) assert(plan->directFound[i] == (i == 23));
    bool uncovered = true;
    assert(!experimentHostError(mock::kSpl, host, &uncovered) && !uncovered);
    assert(experimentHostError(mock::kSpl, target, &uncovered));
    assert(verifyPolicy(patch->value, host, true));
    assert(!verifyPolicy(patch->value, target, true));
    assert(!verifyPolicy(patch->value, nullptr, true));
    if (host[0]) assert(!verifyPolicy(patch->value, "", true));
    mock::gets = mock::finds = mock::reads = mock::callbacks = 0;
    assert(verifyNativeKey(mock::kSpl, patch->value));
    assert(mock::gets && mock::finds && mock::reads && mock::callbacks);
    mock::badValue = "B-SPL";
    mock::badRead = true; assert(!verifyNativeKey(mock::kSpl, patch->value)); mock::badRead = false;
    mock::badCallback = true; assert(!verifyNativeKey(mock::kSpl, patch->value)); mock::badCallback = false;
    AliasCheck aliases{};
    checkAlias(&aliases, mock::kSpl, host, record->serial);
    assert(aliases.mismatches == 0);
    checkAlias(&aliases, mock::kSpl, target, record->serial);
    assert(aliases.mismatches == 1);
    char listing[256], value[PROP_VALUE_MAX];
    snprintf(listing, sizeof(listing), "[%s]: [%s]\n", mock::kSpl, host);
    assert(listingValue(listing, mock::kSpl, value, sizeof(value), true));
    assert(verifyPolicy(patch->value, value, patch->value == patch->hostValue));
    snprintf(listing, sizeof(listing), "[%s]: [%s]\n", mock::kSpl, target);
    assert(listingValue(listing, mock::kSpl, value, sizeof(value), true));
    assert(!verifyPolicy(patch->value, value, patch->value == patch->hostValue));
    assert(listingValue("", mock::kSpl, value, sizeof(value), true));
    assert(verifyPolicy(patch->value, value, true) == !host[0]);
    mock::properties.erase(mock::kSpl);
    assert(verifyNativeKey(mock::kSpl, patch->value) == !host[0]);
    // The existing optional-B absence policy is unchanged for other fields.
    assert(verifyPolicy("B-optional", ""));
    assert(verifyPolicy("", "A-optional"));
}

static void nativeBuildDatePolicy(const char* hostDate, const char* targetDate) {
    using namespace maskcpu;
    mock::profile("2026-12-01", "2026-12-01", hostDate, targetDate);
    const auto* date = directProperty(mock::kBuildDateUtc);
    assert(date && date->value == date->hostValue && !strcmp(date->value, hostDate));
    assert(!strcmp(kRuntimeProfile.values[21], targetDate));
    auto plan = std::make_unique<Plan>();
    const auto* record = __system_property_find(mock::kBuildDateUtc);
    PropertyContext context{plan.get(), record};
    planProperty(&context, record->name, record->value, record->serial);
    assert(!plan->error && plan->count == 0 && plan->patches == 0);
    assert(plan->directFound[11]);
    for (size_t i = 0; i < kDirectCount; ++i) assert(plan->directFound[i] == (i == 11));
    bool uncovered = true;
    assert(!experimentHostError(mock::kBuildDateUtc, hostDate, &uncovered) && !uncovered);
    assert(experimentHostError(mock::kBuildDateUtc, targetDate, &uncovered));
    assert(verifyPolicy(date->value, hostDate, true));
    assert(!verifyPolicy(date->value, targetDate, true));
    assert(!verifyPolicy(date->value, nullptr, true));
    if (hostDate[0]) assert(!verifyPolicy(date->value, "", true));
    mock::gets = mock::finds = mock::reads = mock::callbacks = 0;
    assert(verifyNativeKey(mock::kBuildDateUtc, date->value));
    assert(mock::gets && mock::finds && mock::reads && mock::callbacks);
    mock::badValue = targetDate;
    mock::badRead = true; assert(!verifyNativeKey(mock::kBuildDateUtc, date->value)); mock::badRead = false;
    mock::badCallback = true; assert(!verifyNativeKey(mock::kBuildDateUtc, date->value)); mock::badCallback = false;
    AliasCheck aliases{};
    checkAlias(&aliases, mock::kBuildDateUtc, hostDate, record->serial);
    assert(aliases.mismatches == 0);
    checkAlias(&aliases, mock::kBuildDateUtc, targetDate, record->serial);
    assert(aliases.mismatches == 1);
    char listing[256], value[PROP_VALUE_MAX];
    snprintf(listing, sizeof(listing), "[%s]: [%s]\n", mock::kBuildDateUtc, hostDate);
    assert(listingValue(listing, mock::kBuildDateUtc, value, sizeof(value), true));
    assert(verifyPolicy(date->value, value, date->value == date->hostValue));
    snprintf(listing, sizeof(listing), "[%s]: [%s]\n", mock::kBuildDateUtc, targetDate);
    assert(listingValue(listing, mock::kBuildDateUtc, value, sizeof(value), true));
    assert(!verifyPolicy(date->value, value, date->value == date->hostValue));
    assert(listingValue("", mock::kBuildDateUtc, value, sizeof(value), true));
    assert(verifyPolicy(date->value, value, true) == !hostDate[0]);
    mock::properties.erase(mock::kBuildDateUtc);
    assert(verifyNativeKey(mock::kBuildDateUtc, date->value) == !hostDate[0]);
}

static void javaPolicy(const char* host, const char* target, bool old) {
    mock::profile(host, target);
    mock::java(host, old);
    MaskCpuModule module; module.onLoad(nullptr, &mock::env);
    assert(module.replaceBuildIdentity());
    assert(mock::splWrites == 0 && mock::timeWrites == 0 && mock::writes > 30);
    assert(mock::text("android/os/Build$VERSION", "SECURITY_PATCH") == host);
    assert(mock::fields.at("android/os/Build.TIME").value.j == 1796714940LL * 1000LL);
    char native[PROP_VALUE_MAX]{};
    __system_property_get(mock::kSpl, native);
    assert(mock::text("android/os/Build$VERSION", "SECURITY_PATCH") == native);
    assert(!strcmp(maskcpu::kRuntimeProfile.values[33], target));
    assert(!strcmp(maskcpu::kRuntimeProfile.values[21], "1765979644"));
    assert(mock::text("android/os/Build", "MODEL") == "B-value");
    assert(mock::text("android/os/Build", "SOC_MODEL") == "B-value");
    assert(mock::text("android/os/Build$VERSION", "BASE_OS") == "B-value");
    assert(mock::fields.at("android/os/Build$VERSION.SDK_INT").value.i == 36);
    mock::java(target);
    assert(!module.replaceBuildIdentity());
    assert(mock::splWrites == 0 && mock::timeWrites == 0 && mock::writes == 0); // Cached/native disagreement is not rewritten.
    mock::java(host, old, 1765979644LL);
    assert(!module.replaceBuildIdentity());
    assert(mock::splWrites == 0 && mock::timeWrites == 0 && mock::writes == 0);
    mock::java(host); mock::missingSpl = true;
    assert(!module.replaceBuildIdentity());
    assert(mock::splWrites == 0 && mock::timeWrites == 0 && mock::writes == 0);
    mock::java(host); mock::missingTime = true;
    assert(!module.replaceBuildIdentity());
    assert(mock::splWrites == 0 && mock::timeWrites == 0 && mock::writes == 0);
    mock::java(host); mock::failWrite = "SDK_INT";
    assert(!module.replaceBuildIdentity());
    assert(mock::splWrites == 0 && mock::timeWrites == 0 && mock::writes > 30);
    assert(mock::text("android/os/Build$VERSION", "SECURITY_PATCH") == host);
    assert(mock::fields.at("android/os/Build.TIME").value.j == 1796714940LL * 1000LL);
    assert(mock::text("android/os/Build", "MODEL") == "A-cache");
    mock::java(host); mock::failSplReadAfterWrites = true;
    assert(!module.replaceBuildIdentity());
    assert(mock::splWrites == 0 && mock::timeWrites == 0 && mock::writes > 30);
    assert(mock::text("android/os/Build$VERSION", "SECURITY_PATCH") == host);
    assert(mock::text("android/os/Build", "MODEL") == "A-cache");
    mock::java(host); mock::failTimeReadAfterWrites = true;
    assert(!module.replaceBuildIdentity());
    assert(mock::splWrites == 0 && mock::timeWrites == 0 && mock::writes > 30);
    assert(mock::fields.at("android/os/Build.TIME").value.j == 1796714940LL * 1000LL);
    assert(mock::text("android/os/Build", "MODEL") == "A-cache");
    mock::profile(host, target, "", "1765979644");
    mock::java(host);
    assert(!module.replaceBuildIdentity());
    assert(mock::splWrites == 0 && mock::timeWrites == 0 && mock::writes == 0);
}

static void sharedRecordArea() {
    using namespace maskcpu;
    // A snapshot also containing a patched B model retains the entire A SPL record.
    prop_info area[2]{};
    strcpy(area[0].name, "ro.product.model"); strcpy(area[0].value, "A-model");
    strcpy(area[1].name, mock::kSpl); strcpy(area[1].value, "2024-02-05");
    for (auto& record : area) record.serial = static_cast<uint32_t>(strlen(record.value)) << 24;
    const auto saved = area[1];
    PropertyPatch model{};
    model.serial = area[0].serial;
    strcpy(model.name, area[0].name); strcpy(model.expected, area[0].value);
    strcpy(model.replacement, "B-different-model");
    assert(patchProperties(reinterpret_cast<char*>(area), sizeof(area), &model, 1));
    assert(!strcmp(area[0].value, model.replacement));
    assert(!memcmp(&saved, &area[1], sizeof(saved)));
}

static void localPlanningPolicy() {
    using namespace maskcpu;
    mock::profile("2024-02-05", "2026-10-05");
    memset(&kRuntimeProfile, 0, sizeof(kRuntimeProfile));
    strcpy(kRuntimeProfile.values[3], "Google");
    mock::put("ro.product.manufacturer", "OnePlus");
    mock::put("ro.product.manufacturer_for_attestation", "OPPO");
    mock::put("ro.product.brand", "OnePlus");
    mock::put("ro.soc.model", "OnePlusSoc");
    kViewMode = ViewMode::LocalManufacturer;
    captureHostIdentity();
    auto plan = std::make_unique<Plan>();
    for (const char* name : {"ro.product.brand", "ro.soc.model", "ro.product.vendor.manufacturer"}) {
        const auto* record = __system_property_find(name);
        if (!record) continue;
        PropertyContext context{plan.get(), record};
        planProperty(&context, record->name, record->value, record->serial);
    }
    assert(!plan->error && plan->patches == 0 && plan->count == 0);
    const auto* record = __system_property_find("ro.product.manufacturer");
    PropertyContext context{plan.get(), record};
    planProperty(&context, record->name, record->value, record->serial);
    assert(plan->identityFound & (1u << 3));
    const auto* attest = __system_property_find("ro.product.manufacturer_for_attestation");
    auto attestPlan = std::make_unique<Plan>();
    PropertyContext attestContext{attestPlan.get(), attest};
    planProperty(&attestContext, attest->name, attest->value, attest->serial);
    assert(attestPlan->localAttestManufacturerFound);
    assert(attestPlan->skippedAliases == 0);
    assert(attestPlan->error != 0 && attestPlan->error != EPROTO);
    // Snapshot mapping is intentionally absent in memory-only mocks; selection
    // itself is proven by identity bits and by non-manufacturer properties no-oping.
    assert(!strcmp(kIdentity[3].hostValue, "OnePlus"));
    assert(!strcmp(kIdentity[3].value, "Google"));
    planProperty(&context, record->name, "UnexpectedHost", record->serial);
    assert(plan->error == EPROTO);
    kViewMode = ViewMode::RelayFull;
}

static void localJavaPolicy(bool attestPropPresent, bool oldAndroid) {
    using namespace maskcpu;
    mock::profile("2024-02-05", "2026-10-05");
    memset(&kRuntimeProfile, 0, sizeof(kRuntimeProfile));
    strcpy(kRuntimeProfile.values[3], "Google");
    if (!attestPropPresent) mock::properties.erase("ro.product.manufacturer_for_attestation");
    kViewMode = ViewMode::LocalManufacturer;
    mock::java("2024-02-05", oldAndroid);
    MaskCpuModule module;
    module.onLoad(nullptr, &mock::env);
    assert(module.replaceLocalManufacturerIdentity());
    assert(mock::text("android/os/Build", "MANUFACTURER") == "Google");
    if (attestPropPresent) {
        assert(mock::text("android/os/Build", "MANUFACTURER_FOR_ATTESTATION") == "Google");
    } else if (!oldAndroid) {
        assert(mock::text("android/os/Build", "MANUFACTURER_FOR_ATTESTATION").empty());
    }
    const auto writes = mock::writes;
    mock::java("2024-02-05", oldAndroid);
    mock::failWrite = "MANUFACTURER";
    assert(!module.replaceLocalManufacturerIdentity());
    assert(mock::text("android/os/Build", "MANUFACTURER") == "A-cache");
    (void)writes;
    kViewMode = ViewMode::RelayFull;
}

static void mountPropagationParsing() {
    using maskcpu::MountPropagationCheck;
    using maskcpu::inspectCoveringMountPropagation;
    char covering[600];
    const char* area = "/dev/__properties__/u:object_r:build_prop:s0";

    // Stock ColorOS layout: /dev and its children are slave copies of host
    // peer groups (master tags only), so no mount is shared.
    const char* stock =
        "23 1 0:24 / / rw,relatime master:1 - ext4 /dev/block/dm-0 rw,seclabel\n"
        "33 23 0:32 / /dev rw,nosuid,relatime master:2 - tmpfs tmpfs rw,seclabel,mode=755\n"
        "34 33 0:33 / /dev/pts rw,relatime master:3 - devpts devpts rw,seclabel,mode=600\n"
        "35 33 0:25 / /dev/blkio rw,relatime master:29 - cgroup2 none rw\n";
    assert(inspectCoveringMountPropagation(stock, "/dev", covering, sizeof(covering)) ==
           MountPropagationCheck::Isolated);
    assert(!strcmp(covering, "/dev"));
    assert(inspectCoveringMountPropagation(stock, area, covering, sizeof(covering)) ==
           MountPropagationCheck::Isolated);
    assert(!strcmp(covering, "/dev"));

    // A shared /dev is what must be detached before any bind.
    const char* sharedDev =
        "23 1 0:24 / / rw,relatime master:1 - ext4 /dev/block/dm-0 rw,seclabel\n"
        "33 23 0:32 / /dev rw,nosuid,relatime shared:2 - tmpfs tmpfs rw,seclabel,mode=755\n";
    assert(inspectCoveringMountPropagation(sharedDev, "/dev", covering, sizeof(covering)) ==
           MountPropagationCheck::Shared);
    assert(!strcmp(covering, "/dev"));

    // Slave copies propagate upward when they are also shared themselves.
    const char* sharedSlave =
        "33 23 0:32 / /dev rw,nosuid,relatime master:2 shared:99 - tmpfs tmpfs rw,seclabel,mode=755\n";
    assert(inspectCoveringMountPropagation(sharedSlave, "/dev", covering, sizeof(covering)) ==
           MountPropagationCheck::Shared);
    assert(!strcmp(covering, "/dev"));

    // A private /dev carries no propagation tag at all.
    const char* privateDev =
        "33 23 0:32 / /dev rw,nosuid,relatime - tmpfs tmpfs rw,seclabel,mode=755\n";
    assert(inspectCoveringMountPropagation(privateDev, "/dev", covering, sizeof(covering)) ==
           MountPropagationCheck::Isolated);
    assert(!strcmp(covering, "/dev"));

    // A separately mounted properties area covers its files more tightly than
    // /dev and is what the shared check must see.
    const char* splitProps =
        "33 23 0:32 / /dev rw,nosuid,relatime master:2 - tmpfs tmpfs rw,seclabel,mode=755\n"
        "50 33 0:60 / /dev/__properties__ rw,relatime shared:40 - tmpfs tmpfs rw,seclabel\n";
    assert(inspectCoveringMountPropagation(splitProps, "/dev", covering, sizeof(covering)) ==
           MountPropagationCheck::Isolated);
    assert(!strcmp(covering, "/dev"));
    assert(inspectCoveringMountPropagation(splitProps, area, covering, sizeof(covering)) ==
           MountPropagationCheck::Shared);
    assert(!strcmp(covering, "/dev/__properties__"));

    // Stacked mounts on one point: the later line is the topmost mount.
    const char* stackedSharedFirst =
        "60 33 0:70 / /dev/__properties__/u:object_r:build_prop:s0 rw,relatime shared:50 - tmpfs tmpfs rw\n"
        "61 33 0:71 / /dev/__properties__/u:object_r:build_prop:s0 rw,relatime master:2 - tmpfs tmpfs rw\n";
    assert(inspectCoveringMountPropagation(stackedSharedFirst, area, covering, sizeof(covering)) ==
           MountPropagationCheck::Isolated);
    const char* stackedSharedLast =
        "60 33 0:70 / /dev/__properties__/u:object_r:build_prop:s0 rw,relatime master:2 - tmpfs tmpfs rw\n"
        "61 33 0:71 / /dev/__properties__/u:object_r:build_prop:s0 rw,relatime shared:50 - tmpfs tmpfs rw\n";
    assert(inspectCoveringMountPropagation(stackedSharedLast, area, covering, sizeof(covering)) ==
           MountPropagationCheck::Shared);
    assert(!strcmp(covering, area));

    // Arbitrarily long unrelated mount paths never break the parse.
    std::string longMount = "90 23 0:90 / /mnt/";
    longMount.append(1100, 'x');
    longMount += " rw,relatime shared:70 - tmpfs tmpfs rw\n";
    longMount += stock;
    assert(inspectCoveringMountPropagation(longMount.c_str(), "/dev", covering, sizeof(covering)) ==
           MountPropagationCheck::Isolated);
    assert(!strcmp(covering, "/dev"));

    // /dev2 must not cover /dev; without a /dev line the root mount covers it.
    const char* boundary =
        "23 1 0:24 / / rw,relatime master:1 - ext4 /dev/block/dm-0 rw,seclabel\n"
        "33 23 0:32 / /dev2 rw,nosuid,relatime shared:2 - tmpfs tmpfs rw,seclabel,mode=755\n";
    assert(inspectCoveringMountPropagation(boundary, "/dev", covering, sizeof(covering)) ==
           MountPropagationCheck::Isolated);
    assert(!strcmp(covering, "/"));

    // A malformed line without the "-" separator fails closed, and a covering
    // path too long for the caller buffer is never truncated into a lie.
    const char* malformed =
        "33 23 0:32 / /dev rw,nosuid,relatime master:2 tmpfs tmpfs rw\n";
    assert(inspectCoveringMountPropagation(malformed, "/dev", covering, sizeof(covering)) ==
           MountPropagationCheck::MissingOrBad);
    assert(inspectCoveringMountPropagation(stock, "/dev", covering, 4) ==
           MountPropagationCheck::MissingOrBad);
    assert(inspectCoveringMountPropagation(nullptr, "/dev", covering, sizeof(covering)) ==
           MountPropagationCheck::MissingOrBad);
    assert(inspectCoveringMountPropagation(stock, "dev", covering, sizeof(covering)) ==
           MountPropagationCheck::MissingOrBad);
}

static void buildPropRewritePolicy() {
    using maskcpu::BuildPropReplacement;
    using maskcpu::rewriteBuildPropContent;

    const BuildPropReplacement replacements[] = {
        {"ro.build.version.incremental", "cae3db"},
        {"ro.product.product.model", "moto g06 power"},
        {"ro.product.vendor_dlkm.brand", ""},
        {"ro.build.description", "lagos_gpi-user 15 VVOB35.78-202 cae3db release-keys"},
    };
    const size_t replacementCount = sizeof(replacements) / sizeof(replacements[0]);

    // Xiaomi HyperOS /product/etc/build.prop scenario: patched keys follow the
    // live view while host SPL, comments, imports, prefix-similar keys and
    // unpatched long fingerprints stay byte-identical. A trailing backslash is
    // an ordinary value byte: init and Java Properties read one assignment per
    // line, so the next line is still parsed on its own.
    const std::string input =
        "# begin build properties\n"
        "#ro.build.version.incremental?=commented\n"
        "import /vendor/etc/build.prop\n"
        "ro.build.version.incremental=OS3.0.303.0.WOATWXM\n"
        "ro.build.version.incremental_extra=keep-me\n"
        "ro.build.version.security_patch=2026-10-01\n"
        "ro.product.product.model ?= 24117RK2CC\r\n"
        "ro.product.vendor_dlkm.brand=oplus\n"
        "ro.build.description=old line 1 \\\n"
        "  old line 2\n"
        "ro.unrelated.multiline=keep \\\n"
        "ro.build.version.incremental=inside-continuation\n"
        "ro.build.fingerprint=Xiaomi/very_long_unpatched_fingerprint_kept_verbatim\n"
        "ro.build.version.incremental=duplicate-at-eof";

    char* output = nullptr;
    size_t outputSize = 0;
    bool changed = false;
    assert(rewriteBuildPropContent(input.data(), input.size(), replacements, replacementCount,
                                   &output, &outputSize, &changed));
    assert(changed && output != nullptr);
    const std::string expected =
        "# begin build properties\n"
        "#ro.build.version.incremental?=commented\n"
        "import /vendor/etc/build.prop\n"
        "ro.build.version.incremental=cae3db\n"
        "ro.build.version.incremental_extra=keep-me\n"
        "ro.build.version.security_patch=2026-10-01\n"
        "ro.product.product.model ?=moto g06 power\r\n"
        "ro.product.vendor_dlkm.brand=\n"
        "ro.build.description=lagos_gpi-user 15 VVOB35.78-202 cae3db release-keys\n"
        "  old line 2\n"
        "ro.unrelated.multiline=keep \\\n"
        "ro.build.version.incremental=cae3db\n"
        "ro.build.fingerprint=Xiaomi/very_long_unpatched_fingerprint_kept_verbatim\n"
        "ro.build.version.incremental=cae3db";
    assert(outputSize == expected.size());
    assert(memcmp(output, expected.data(), outputSize) == 0);
    free(output);

    // Already-consistent content produces changed=false so no mount is installed.
    output = nullptr;
    outputSize = 0;
    changed = true;
    assert(rewriteBuildPropContent(expected.data(), expected.size(), replacements, replacementCount,
                                   &output, &outputSize, &changed));
    assert(!changed && output == nullptr && outputSize == 0);

    // Content with no patched keys also stays unchanged.
    const std::string untouched = "ro.build.version.security_patch=2026-10-01\n";
    assert(rewriteBuildPropContent(untouched.data(), untouched.size(), replacements, replacementCount,
                                   &output, &outputSize, &changed));
    assert(!changed && output == nullptr && outputSize == 0);

    // A backslash at end of line never swallows the next assignment.
    const std::string trailing =
        "ro.build.version.incremental=abc \\\n"
        "ro.build.version.incremental=def\n";
    const std::string trailingExpected =
        "ro.build.version.incremental=cae3db\n"
        "ro.build.version.incremental=cae3db\n";
    assert(rewriteBuildPropContent(trailing.data(), trailing.size(), replacements, replacementCount,
                                   &output, &outputSize, &changed));
    assert(changed && outputSize == trailingExpected.size() &&
           memcmp(output, trailingExpected.data(), outputSize) == 0);
    free(output);

    // Only the first '=' separates key from value; later '=' stay in the value.
    const std::string equals = "ro.build.description=a=b=c\n";
    const std::string equalsExpected = "ro.build.description=lagos_gpi-user 15 VVOB35.78-202 cae3db release-keys\n";
    assert(rewriteBuildPropContent(equals.data(), equals.size(), replacements, replacementCount,
                                   &output, &outputSize, &changed));
    assert(changed && outputSize == equalsExpected.size() &&
           memcmp(output, equalsExpected.data(), outputSize) == 0);
    free(output);

    // Empty input and comment-only input are no-ops.
    assert(rewriteBuildPropContent("", 0, replacements, replacementCount, &output, &outputSize, &changed));
    assert(!changed && output == nullptr);
    const std::string comments = "# nothing here\n\n";
    assert(rewriteBuildPropContent(comments.data(), comments.size(), replacements, replacementCount,
                                   &output, &outputSize, &changed));
    assert(!changed && output == nullptr);

    // Reject embedded NUL bytes and malformed replacements.
    const char withNul[] = "ro.build.version.incremental=a\0b\n";
    assert(!rewriteBuildPropContent(withNul, sizeof(withNul) - 1, replacements, replacementCount,
                                    &output, &outputSize, &changed));
    const BuildPropReplacement badNewline[] = {{"ro.build.version.incremental", "a\nb"}};
    assert(!rewriteBuildPropContent(input.data(), input.size(), badNewline, 1,
                                    &output, &outputSize, &changed));
    const BuildPropReplacement nonRo[] = {{"persist.sys.foo", "bar"}};
    assert(!rewriteBuildPropContent(input.data(), input.size(), nonRo, 1,
                                    &output, &outputSize, &changed));
}

static void buildPropReadability() {
    using namespace maskcpu;
    struct stat info{};
    info.st_mode = S_IFREG | 0644;
    info.st_gid = 0;
    assert(isNonRootReadable(info));
    info.st_mode = S_IFREG | 0444;
    assert(isNonRootReadable(info));
    info.st_mode = S_IFREG | 0600;
    assert(!isNonRootReadable(info));
    info.st_mode = S_IFREG | 0640;
    info.st_gid = 0;
    assert(!isNonRootReadable(info));
    info.st_mode = S_IFREG | 0640;
    info.st_gid = 1000;
    assert(isNonRootReadable(info));
    info.st_mode = S_IFREG | 0040;
    info.st_gid = 0;
    assert(!isNonRootReadable(info));
}

static void buildPropMountPropagation() {
    using maskcpu::AreaFile;
    using maskcpu::MountDetachPlan;
    using maskcpu::planBuildPropMountDetaches;
    using maskcpu::verifyBuildPropMountIsolation;

    auto makeFile = [](const char* path) {
        AreaFile f{};
        strcpy(f.path, path);
        return f;
    };

    // Stock Android post-specialize namespace: all mounts already carry
    // contiguous master:N tags with no shared propagation. Planning produces
    // zero detach targets (no unnecessary mount syscalls) and passes isolation.
    const char* stockApp =
        "7011 7010 254:19 / / ro,nodev,relatime master:1 - erofs /dev/block/dm-19 ro,seclabel\n"
        "7012 7011 0:18 / /dev rw,nosuid,relatime master:2 - tmpfs tmpfs rw,seclabel,mode=755\n"
        "7013 7012 0:19 / /dev/pts rw,relatime master:3 - devpts devpts rw,seclabel,mode=600\n"
        "7063 7011 254:21 / /product ro,relatime master:11 - erofs /dev/block/dm-21 ro,seclabel\n"
        "7064 7063 0:25 / /product/overlay ro,noatime master:12 - overlay overlay ro,seclabel\n"
        "7071 7011 254:22 / /vendor ro,relatime master:13 - erofs /dev/block/dm-22 ro,seclabel\n"
        "7078 7011 254:23 / /vendor_dlkm ro,relatime master:14 - ext4 /dev/block/dm-23 ro,seclabel\n";
    const AreaFile stockTargets[] = {
        makeFile("/system/build.prop"),
        makeFile("/product/etc/build.prop"),
        makeFile("/vendor_dlkm/etc/build.prop"),
    };
    MountDetachPlan plan{};
    assert(planBuildPropMountDetaches(stockApp, stockTargets, 3, &plan) == 0);
    assert(plan.count == 0);
    assert(verifyBuildPropMountIsolation(stockApp, stockTargets, 3));

    // Shared /dev and /product: only those two unique covering mountpoints are
    // scheduled for non-recursive MS_SLAVE, never child mounts like /product/overlay.
    const char* sharedLayout =
        "7011 7010 254:19 / / ro,nodev,relatime master:1 - erofs /dev/block/dm-19 ro,seclabel\n"
        "7012 7011 0:18 / /dev rw,nosuid,relatime shared:2 - tmpfs tmpfs rw,seclabel,mode=755\n"
        "7063 7011 254:21 / /product ro,relatime master:11 shared:99 - erofs /dev/block/dm-21 ro,seclabel\n"
        "7064 7063 0:25 / /product/overlay ro,noatime shared:12 - overlay overlay ro,seclabel\n";
    const AreaFile dupProductTargets[] = {
        makeFile("/product/etc/build.prop"),
        makeFile("/product/build.prop"),
        makeFile("/system/build.prop"),
    };
    assert(planBuildPropMountDetaches(sharedLayout, dupProductTargets, 3, &plan) == 0);
    assert(plan.count == 2);
    assert(!strcmp(plan.targets[0], "/dev"));
    assert(!strcmp(plan.targets[1], "/product"));
    assert(!verifyBuildPropMountIsolation(sharedLayout, dupProductTargets, 3));

    // Shared root covering /system/build.prop schedules only "/" (non-recursive).
    const char* sharedRoot =
        "7011 7010 254:19 / / ro,nodev,relatime shared:1 - erofs /dev/block/dm-19 ro,seclabel\n"
        "7012 7011 0:18 / /dev rw,nosuid,relatime master:2 - tmpfs tmpfs rw,seclabel,mode=755\n"
        "7063 7011 254:21 / /product ro,relatime master:11 - erofs /dev/block/dm-21 ro,seclabel\n";
    const AreaFile rootAndProduct[] = {
        makeFile("/system/build.prop"),
        makeFile("/product/etc/build.prop"),
    };
    assert(planBuildPropMountDetaches(sharedRoot, rootAndProduct, 2, &plan) == 0);
    assert(plan.count == 1 && !strcmp(plan.targets[0], "/"));
    assert(!verifyBuildPropMountIsolation(sharedRoot, rootAndProduct, 2));

    // Stacked mounts on a build.prop target: topmost mount decides isolation.
    const char* stackedSharedLast =
        "7011 7010 254:19 / / ro,nodev,relatime master:1 - erofs /dev/block/dm-19 ro\n"
        "7012 7011 0:18 / /dev rw,nosuid,relatime master:2 - tmpfs tmpfs rw\n"
        "7063 7011 254:21 / /product ro,relatime master:11 - erofs /dev/block/dm-21 ro\n"
        "7090 7063 0:50 / /product/etc/build.prop ro,relatime master:30 - tmpfs tmpfs ro\n"
        "7091 7063 0:51 / /product/etc/build.prop ro,relatime shared:40 - tmpfs tmpfs ro\n";
    const AreaFile oneProduct[] = {makeFile("/product/etc/build.prop")};
    assert(planBuildPropMountDetaches(stackedSharedLast, oneProduct, 1, &plan) == 0);
    assert(plan.count == 1 && !strcmp(plan.targets[0], "/product/etc/build.prop"));
    assert(!verifyBuildPropMountIsolation(stackedSharedLast, oneProduct, 1));

    // Disallowed paths and malformed mountinfo fail closed.
    const AreaFile badTarget[] = {makeFile("/data/local/tmp/build.prop")};
    assert(planBuildPropMountDetaches(stockApp, badTarget, 1, &plan) != 0);
    assert(!verifyBuildPropMountIsolation(stockApp, badTarget, 1));
    const AreaFile devTarget[] = {makeFile("/dev/__properties__/u:object_r:build_prop:s0")};
    assert(planBuildPropMountDetaches(stockApp, devTarget, 1, &plan) != 0);
    const char* malformed = "7011 7010 254:19 / / ro master:1 erofs /dev/block/dm-19 ro\n";
    assert(planBuildPropMountDetaches(malformed, oneProduct, 1, &plan) != 0);
    assert(!verifyBuildPropMountIsolation(malformed, oneProduct, 1));
}

static void buildPropInAppVerification() {
    using namespace maskcpu;
    mock::profile("2024-02-05", "2026-10-05");
    // Simulate RelayFull after property patching: incremental changed A->B,
    // host SPL stayed A, ro.build.type stayed identical, fingerprint stayed long.
    strcpy(kHostValues[11], "OS3.0.303.0.WOATWXM");
    strcpy(kRuntimeProfile.values[16], "cae3db");
    mock::put("ro.build.version.incremental", "cae3db");
    strcpy(kHostValues[12], "user");
    strcpy(kRuntimeProfile.values[17], "user");
    mock::put("ro.build.type", "user");
    mock::put("ro.build.fingerprint", "long-host-fp");
    mock::properties["ro.build.fingerprint"].serial |= kLongPropertyFlag;
    kViewMode = ViewMode::RelayFull;

    unsigned checked = 0, mismatches = 0;
    const std::string consistent =
        "ro.build.version.incremental=cae3db\n"
        "ro.build.version.security_patch=2024-02-05\n"
        "ro.build.date.utc=1796714940\n"
        "ro.build.type=userdebug\n"
        "ro.build.fingerprint=Xiaomi/long-host-fp-on-disk\n";
    assert(verifyBuildPropText("/product/etc/build.prop", consistent.data(), consistent.size(),
                               &checked, &mismatches));
    assert(checked == 1 && mismatches == 0);

    checked = mismatches = 0;
    const std::string stale =
        "ro.build.version.incremental=OS3.0.303.0.WOATWXM\n"
        "ro.build.version.security_patch=2024-02-05\n";
    assert(!verifyBuildPropText("/product/etc/build.prop", stale.data(), stale.size(),
                                &checked, &mismatches));
    assert(checked == 1 && mismatches == 1);

    // LocalManufacturer verifies only manufacturer keys rewritten by local mode.
    memset(&kRuntimeProfile, 0, sizeof(kRuntimeProfile));
    strcpy(kRuntimeProfile.values[3], "Google");
    mock::put("ro.product.manufacturer", "OnePlus");
    mock::put("ro.product.manufacturer_for_attestation", "OPPO");
    kViewMode = ViewMode::LocalManufacturer;
    captureHostIdentity();
    mock::put("ro.product.manufacturer", "Google");
    mock::put("ro.product.manufacturer_for_attestation", "Google");
    checked = mismatches = 0;
    const std::string localOk =
        "ro.product.manufacturer=Google\n"
        "ro.product.manufacturer_for_attestation=Google\n"
        "ro.build.version.incremental=OS3.0.303.0.WOATWXM\n";
    assert(verifyBuildPropText("/product/etc/build.prop", localOk.data(), localOk.size(),
                               &checked, &mismatches));
    assert(checked == 2 && mismatches == 0);
    checked = mismatches = 0;
    const std::string localBad = "ro.product.manufacturer=OnePlus\n";
    assert(!verifyBuildPropText("/product/etc/build.prop", localBad.data(), localBad.size(),
                                &checked, &mismatches));
    assert(checked == 1 && mismatches == 1);
    kViewMode = ViewMode::RelayFull;
}

int main() {
    nativePolicy("2024-02-05", "2026-10-05");
    nativePolicy("2026-10-05", "2024-02-05");
    nativePolicy("", "2026-10-05");
    nativePolicy("2024-02-05", "");
    nativeBuildDatePolicy("1796714940", "1765979644");
    nativeBuildDatePolicy("1765979644", "1796714940");
    nativeBuildDatePolicy("", "1765979644");
    sharedRecordArea();
    javaPolicy("2024-02-05", "2026-10-05", false);
    javaPolicy("2026-10-05", "2024-02-05", true);
    javaPolicy("", "2026-10-05", false);
    javaPolicy("2024-02-05", "", false);
    localPlanningPolicy();
    localJavaPolicy(true, false);
    localJavaPolicy(false, false);
    localJavaPolicy(false, true);
    mountPropagationParsing();
    buildPropRewritePolicy();
    buildPropReadability();
    buildPropMountPropagation();
    buildPropInAppVerification();
    puts("host SPL planning/directFound/native APIs/child-listing policy/Java transaction/build.prop mocks passed");
}

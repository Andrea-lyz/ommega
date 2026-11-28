// SPDX-License-Identifier: MIT
#pragma once
#include "identity_profile.h"

namespace maskcpu {
// Buffers are consumed while parsing. No network or device service calls.
bool parseConfiguredScope(char* contents, const char* package);
bool parseRuntimeProfile(char* contents, RuntimeProfile* profile);
bool parseRelayModeIsLocal(const char* contents);
bool parseLocalProfile(char* contents, char* manufacturer, size_t manufacturerCapacity,
                       char* source, size_t sourceCapacity);
int loadConfiguredView(const char* package, RuntimeProfile* profile, ViewMode* mode);
int loadConfiguredProfile(const char* package, RuntimeProfile* profile);
bool debugLoggingEnabled(const char* tomlContents);
bool readDebugLoggingSwitch();
}  // namespace maskcpu

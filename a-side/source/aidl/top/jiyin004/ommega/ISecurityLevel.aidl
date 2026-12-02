package top.jiyin004.ommega;

import android.hardware.security.keymint.KeyParameter;
import android.system.keystore2.AuthenticatorSpec;
import android.system.keystore2.CreateOperationResponse;
import android.system.keystore2.EphemeralStorageKeyResponse;
import android.system.keystore2.IKeystoreOperation;
import android.system.keystore2.KeyDescriptor;
import android.system.keystore2.KeyMetadata;

import top.jiyin004.ommega.CallerInfo;

interface ISecurityLevel {

    const int KEY_FLAG_AUTH_BOUND_WITHOUT_CRYPTOGRAPHIC_LSKF_BINDING = 0x1;

    CreateOperationResponse createOperation(in @nullable CallerInfo ctx, in KeyDescriptor key,
                  in KeyParameter[] operationParameters, in boolean forced);

    // callerPackages and callerProcess come from the trusted injector, not from the app parcel.
    KeyMetadata generateKey(in @nullable CallerInfo ctx, in KeyDescriptor key, in @nullable KeyDescriptor attestationKey,
                            in KeyParameter[] params, in int flags, in byte[] entropy, in String[] callerPackages,
                            in @nullable String callerProcess);

    KeyMetadata importKey(in @nullable CallerInfo ctx, in KeyDescriptor key, in @nullable KeyDescriptor attestationKey,
                          in KeyParameter[] params, in int flags, in byte[] keyData);

    KeyMetadata importWrappedKey(in @nullable CallerInfo ctx, in KeyDescriptor key, in KeyDescriptor wrappingKey,
                                 in @nullable byte[] maskingKey, in KeyParameter[] params,
                                 in AuthenticatorSpec[] authenticators);

    EphemeralStorageKeyResponse convertStorageKeyToEphemeral(in @nullable CallerInfo ctx, in KeyDescriptor storageKey);

    void deleteKey(in @nullable CallerInfo ctx, in KeyDescriptor key);
}

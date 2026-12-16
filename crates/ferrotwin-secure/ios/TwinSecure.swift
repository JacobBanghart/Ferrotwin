// ferrotwin-secure on iOS: Keychain generic passwords under the service "<bundle id>.ferrotwin",
// one item per key, `…ThisDeviceOnly` so never in a backup or on a new phone. Keychain calls are
// safe from any thread; each runs on the caller's, one at a time (a store's add-then-update
// mustn't interleave with a delete).

import Foundation
import Security

final class TwinSecure: SecurePlatform, @unchecked Sendable {
    private static let shared = TwinSecure()
    private let service = (Bundle.main.bundleIdentifier ?? "app") + ".ferrotwin"
    private let lock = NSLock()

    static func install() {
        // Keychain items outlive an uninstall; UserDefaults don't. Without the flag this is the
        // first launch since an install: delete what an earlier install left, before any read.
        let installed = "ferrotwin.secure.installed"
        if !UserDefaults.standard.bool(forKey: installed) {
            _ = shared.deleteAll()
            UserDefaults.standard.set(true, forKey: installed)
        }
        installSecurePlatform(platform: shared)
    }

    private func item(_ key: String) -> [String: Any] {
        [kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: service, kSecAttrAccount as String: key]
    }

    private func error(_ status: OSStatus) -> SecureError {
        if status == errSecInteractionNotAllowed { return .locked }
        let message = (SecCopyErrorMessageString(status, nil) as String?) ?? "OSStatus \(status)"
        return .failed(message: message)
    }

    func store(key: String, value: Data, access: SecureAccess) -> SecureError? {
        lock.lock()
        defer { lock.unlock() }
        let accessible = access == .whenUnlocked ? kSecAttrAccessibleWhenUnlockedThisDeviceOnly : kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        let attributes: [String: Any] = [kSecValueData as String: value, kSecAttrAccessible as String: accessible]
        var status = SecItemAdd(item(key).merging(attributes) { $1 } as CFDictionary, nil)
        if status == errSecDuplicateItem {
            status = SecItemUpdate(item(key) as CFDictionary, attributes as CFDictionary)
        }
        return status == errSecSuccess ? nil : error(status)
    }

    func load(key: String) -> SecureRead {
        lock.lock()
        defer { lock.unlock() }
        var query = item(key)
        query[kSecReturnData as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne
        var found: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &found)
        switch status {
        case errSecSuccess: return SecureRead(value: found as? Data, error: nil)
        case errSecItemNotFound: return SecureRead(value: nil, error: nil)
        default: return SecureRead(value: nil, error: error(status))
        }
    }

    func delete(key: String) -> SecureError? {
        lock.lock()
        defer { lock.unlock() }
        let status = SecItemDelete(item(key) as CFDictionary)
        return status == errSecSuccess || status == errSecItemNotFound ? nil : error(status)
    }

    func deleteAll() -> SecureError? {
        lock.lock()
        defer { lock.unlock() }
        let all: [String: Any] = [kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: service]
        let status = SecItemDelete(all as CFDictionary)
        return status == errSecSuccess || status == errSecItemNotFound ? nil : error(status)
    }
}

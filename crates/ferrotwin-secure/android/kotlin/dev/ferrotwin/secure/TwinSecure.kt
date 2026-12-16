package dev.ferrotwin.secure

import android.app.Application
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import android.security.keystore.UserNotAuthenticatedException
import android.util.AtomicFile
import uniffi.ferrotwin_secure.SecureAccess
import uniffi.ferrotwin_secure.SecureError
import uniffi.ferrotwin_secure.SecurePlatform
import uniffi.ferrotwin_secure.SecureRead
import uniffi.ferrotwin_secure.installSecurePlatform
import java.io.File
import java.io.FileNotFoundException
import java.security.KeyStore
import java.security.MessageDigest
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * ferrotwin-secure on Android: one AES-256-GCM key in the Android Keystore per access level, and
 * each value a file in noBackupFilesDir/ferrotwin-secure (never backed up or moved to a new
 * phone, removed with the app). A file is: a version byte, the access byte, the 12-byte IV, then
 * the ciphertext with its tag; the key's name is the associated data, so a file renamed to
 * another key doesn't decrypt. Every call runs on the caller's thread, one at a time.
 */
object TwinSecure {
    private const val VERSION: Byte = 1
    private const val IV_BYTES = 12
    private const val KEYSTORE = "AndroidKeyStore"

    private lateinit var dir: File
    private val lock = Any()
    /** The keys found or made, by access level: a Keystore lookup costs a few binder calls. */
    private val keys = HashMap<SecureAccess, SecretKey>()

    fun install(application: Application) {
        dir = File(application.noBackupFilesDir, "ferrotwin-secure")
        installSecurePlatform(Adapter)
        // Creating a Keystore key can take tens of milliseconds: not on the main thread at launch.
        // A call that comes first waits on the lock and creates it itself.
        Thread({ synchronized(lock) { runCatching { SecureAccess.entries.forEach { key(it, create = true) } } } }, "ferrotwin-secure").start()
    }

    private fun alias(access: SecureAccess) = when (access) {
        SecureAccess.AFTER_FIRST_UNLOCK -> "ferrotwin.secure.v1"
        SecureAccess.WHEN_UNLOCKED -> "ferrotwin.secure.v1.unlocked"
    }

    /** The access level's key; null if it doesn't exist and [create] is false. Under [lock]. */
    private fun key(access: SecureAccess, create: Boolean): SecretKey? {
        keys[access]?.let { return it }
        val store = KeyStore.getInstance(KEYSTORE).apply { load(null) }
        (store.getKey(alias(access), null) as? SecretKey)?.let { return it.also { keys[access] = it } }
        if (!create) return null
        val spec = KeyGenParameterSpec.Builder(alias(access), KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
        if (access == SecureAccess.WHEN_UNLOCKED && Build.VERSION.SDK_INT >= 28) spec.setUnlockedDeviceRequired(true)
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE).run {
            init(spec.build())
            generateKey()
        }.also { keys[access] = it }
    }

    /** The key's file: its name hashed, so any key is a safe file name. */
    private fun file(key: String): AtomicFile {
        val hash = MessageDigest.getInstance("SHA-256").digest(key.toByteArray()).joinToString("") { "%02x".format(it) }
        return AtomicFile(File(dir, hash))
    }

    private fun failed(e: Throwable) = SecureError.Failed(e.toString())

    private object Adapter : SecurePlatform {
        override fun store(key: String, value: ByteArray, access: SecureAccess): SecureError? = synchronized(lock) {
            try {
                val cipher = Cipher.getInstance("AES/GCM/NoPadding")
                cipher.init(Cipher.ENCRYPT_MODE, key(access, create = true))
                cipher.updateAAD(key.toByteArray())
                val sealed = cipher.doFinal(value)
                val iv = cipher.iv
                check(iv.size == IV_BYTES) { "IV of ${iv.size} bytes" }
                dir.mkdirs()
                val out = file(key)
                val stream = out.startWrite()
                try {
                    stream.write(byteArrayOf(VERSION, access.ordinal.toByte()))
                    stream.write(iv)
                    stream.write(sealed)
                    out.finishWrite(stream)
                } catch (e: Throwable) {
                    out.failWrite(stream)
                    throw e
                }
                null
            } catch (e: UserNotAuthenticatedException) {
                SecureError.Locked
            } catch (e: Exception) {
                failed(e)
            }
        }

        override fun load(key: String): SecureRead = synchronized(lock) {
            val file = file(key)
            val bytes = try {
                file.readFully()
            } catch (e: FileNotFoundException) {
                return SecureRead(null, null)
            } catch (e: Exception) {
                return SecureRead(null, failed(e))
            }
            /** Unreadable for good: delete it, so the next read is None. */
            fun lost(): SecureRead {
                file.delete()
                return SecureRead(null, SecureError.Lost)
            }
            if (bytes.size < 2 + IV_BYTES + 16 || bytes[0] != VERSION) return lost()
            val access = SecureAccess.entries.getOrNull(bytes[1].toInt()) ?: return lost()
            try {
                val secret = key(access, create = false) ?: return lost()
                val cipher = Cipher.getInstance("AES/GCM/NoPadding")
                cipher.init(Cipher.DECRYPT_MODE, secret, GCMParameterSpec(128, bytes, 2, IV_BYTES))
                cipher.updateAAD(key.toByteArray())
                SecureRead(cipher.doFinal(bytes, 2 + IV_BYTES, bytes.size - 2 - IV_BYTES), null)
            } catch (e: UserNotAuthenticatedException) {
                SecureRead(null, SecureError.Locked)
            } catch (e: KeyPermanentlyInvalidatedException) {
                keys.remove(access)
                lost()
            } catch (e: AEADBadTagException) {
                lost()
            } catch (e: Exception) {
                SecureRead(null, failed(e))
            }
        }

        override fun delete(key: String): SecureError? = synchronized(lock) {
            runCatching { file(key).delete() }.exceptionOrNull()?.let(::failed)
        }

        override fun deleteAll(): SecureError? = synchronized(lock) {
            runCatching { dir.listFiles()?.forEach { it.delete() } }.exceptionOrNull()?.let(::failed)
        }
    }
}

package com.matinphone.sender

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattServer
import android.bluetooth.BluetoothGattServerCallback
import android.bluetooth.BluetoothProfile
import android.bluetooth.BluetoothGattService
import android.bluetooth.BluetoothManager
import android.bluetooth.le.AdvertiseCallback
import android.bluetooth.le.AdvertiseData
import android.bluetooth.le.AdvertiseSettings
import android.bluetooth.le.BluetoothLeAdvertiser
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.IBinder
import android.os.ParcelUuid
import android.util.Log
import java.util.UUID

/**
 * BLE discovery scaffold only. It deliberately exposes no SMS, contacts, caller IDs,
 * commands or other private data. Secure pairing must be implemented before that.
 */
class BlePeripheralService : Service() {
    private var gattServer: BluetoothGattServer? = null
    private var advertiser: BluetoothLeAdvertiser? = null
    private var advertiseCallback: AdvertiseCallback? = null
    private var advertiseSettings: AdvertiseSettings? = null
    private var advertiseData: AdvertiseData? = null
    private val connectionLock = Any()
    private var connectedDeviceAddress: String? = null

    override fun onCreate() {
        super.onCreate()
        createNotificationChannel()
        startForeground(NOTIFICATION_ID, buildNotification())
        startPeripheral()
    }

    override fun onStartCommand(intent: android.content.Intent?, flags: Int, startId: Int): Int =
        START_STICKY

    private fun startPeripheral() {
        if (!hasBluetoothPermissions()) {
            Log.w(TAG, "Bluetooth permissions are not granted")
            stopSelf()
            return
        }

        val manager = getSystemService(Context.BLUETOOTH_SERVICE) as BluetoothManager
        val adapter: BluetoothAdapter = manager.adapter ?: run {
            Log.w(TAG, "Bluetooth adapter unavailable")
            stopSelf()
            return
        }

        if (!adapter.isEnabled) {
            Log.w(TAG, "Bluetooth is disabled")
            stopSelf()
            return
        }

        val leAdvertiser = adapter.bluetoothLeAdvertiser ?: run {
            Log.w(TAG, "BLE peripheral advertising is not supported on this device")
            stopSelf()
            return
        }

        val server = manager.openGattServer(this, gattCallback) ?: run {
            Log.w(TAG, "Could not open GATT server")
            stopSelf()
            return
        }
        gattServer = server

        advertiseSettings = AdvertiseSettings.Builder()
            .setAdvertiseMode(AdvertiseSettings.ADVERTISE_MODE_LOW_LATENCY)
            .setConnectable(true)
            .setTimeout(0)
            .setTxPowerLevel(AdvertiseSettings.ADVERTISE_TX_POWER_MEDIUM)
            .build()

        advertiseData = AdvertiseData.Builder()
            .addServiceUuid(ParcelUuid(SERVICE_UUID))
            .setIncludeDeviceName(false)
            .build()

        advertiseCallback = object : AdvertiseCallback() {
            override fun onStartSuccess(settingsInEffect: AdvertiseSettings?) {
                Log.i(TAG, "Matin Phone BLE advertising started")
            }

            override fun onStartFailure(errorCode: Int) {
                Log.e(TAG, "BLE advertising failed: $errorCode")
                stopSelf()
            }
        }
        advertiser = leAdvertiser

        val service = BluetoothGattService(SERVICE_UUID, BluetoothGattService.SERVICE_TYPE_PRIMARY)
        val versionCharacteristic = BluetoothGattCharacteristic(
            VERSION_UUID,
            BluetoothGattCharacteristic.PROPERTY_READ,
            BluetoothGattCharacteristic.PERMISSION_READ
        )
        service.addCharacteristic(versionCharacteristic)
        if (!server.addService(service)) {
            Log.w(TAG, "Could not register Matin Phone GATT service")
            stopSelf()
        }
        // Advertising starts only after onServiceAdded confirms that GATT is ready.
    }

    private fun startAdvertisingAfterGattRegistration() {
        val serviceAdvertiser = advertiser ?: return
        val settings = advertiseSettings ?: return
        val data = advertiseData ?: return
        val callback = advertiseCallback ?: return
        if (!hasBluetoothPermissions()) {
            Log.w(TAG, "Bluetooth permission missing before advertising")
            stopSelf()
            return
        }
        try {
            serviceAdvertiser.startAdvertising(settings, data, callback)
        } catch (security: SecurityException) {
            Log.e(TAG, "Bluetooth permission denied while starting advertising", security)
            stopSelf()
        }
    }

    private val gattCallback = object : BluetoothGattServerCallback() {
        override fun onConnectionStateChange(
            device: android.bluetooth.BluetoothDevice,
            status: Int,
            newState: Int
        ) {
            if (!hasBluetoothPermissions()) {
                Log.w(TAG, "Bluetooth permission missing during connection state change")
                stopSelf()
                return
            }

            val address = try {
                device.address
            } catch (security: SecurityException) {
                Log.w(TAG, "Could not identify connected BLE peer", security)
                try {
                    gattServer?.cancelConnection(device)
                } catch (cancelSecurity: SecurityException) {
                    Log.w(TAG, "Could not cancel unidentified BLE peer", cancelSecurity)
                }
                return
            }

            if (status != BluetoothGatt.GATT_SUCCESS) {
                synchronized(connectionLock) {
                    if (connectedDeviceAddress == address) connectedDeviceAddress = null
                }
                Log.w(TAG, "BLE connection state change failed: status=$status")
                try {
                    gattServer?.cancelConnection(device)
                } catch (security: SecurityException) {
                    Log.w(TAG, "Could not cancel failed BLE connection", security)
                }
                return
            }

            if (newState == BluetoothProfile.STATE_CONNECTED) {
                val accepted = synchronized(connectionLock) {
                    if (connectedDeviceAddress == null || connectedDeviceAddress == address) {
                        connectedDeviceAddress = address
                        true
                    } else {
                        false
                    }
                }
                if (!accepted) {
                    Log.w(TAG, "Rejecting additional BLE peer; one active client is supported")
                    try {
                        gattServer?.cancelConnection(device)
                    } catch (security: SecurityException) {
                        Log.w(TAG, "Could not reject additional BLE peer", security)
                    }
                } else {
                    Log.i(TAG, "BLE client connected")
                }
            } else if (newState == BluetoothProfile.STATE_DISCONNECTED) {
                synchronized(connectionLock) {
                    if (connectedDeviceAddress == address) connectedDeviceAddress = null
                }
                Log.i(TAG, "BLE client disconnected")
            }
        }

        override fun onServiceAdded(status: Int, service: BluetoothGattService) {
            if (service.uuid != SERVICE_UUID) return
            if (status == BluetoothGatt.GATT_SUCCESS) {
                startAdvertisingAfterGattRegistration()
            } else {
                Log.e(TAG, "GATT service registration failed: $status")
                stopSelf()
            }
        }

        override fun onCharacteristicReadRequest(
            device: android.bluetooth.BluetoothDevice,
            requestId: Int,
            offset: Int,
            characteristic: BluetoothGattCharacteristic
        ) {
            if (characteristic.service?.uuid != SERVICE_UUID ||
                characteristic.uuid != VERSION_UUID
            ) {
                sendReadResponse(
                    device, requestId, BluetoothGatt.GATT_REQUEST_NOT_SUPPORTED, offset, null
                )
                return
            }
            val value = byteArrayOf(PROTOCOL_VERSION.toByte())
            val validOffset = offset in 0..value.size
            val response = if (validOffset) value.copyOfRange(offset, value.size) else byteArrayOf()
            sendReadResponse(
                device,
                requestId,
                if (validOffset) BluetoothGatt.GATT_SUCCESS else BluetoothGatt.GATT_INVALID_OFFSET,
                offset,
                response
            )
        }
    }

    private fun sendReadResponse(
        device: android.bluetooth.BluetoothDevice,
        requestId: Int,
        status: Int,
        offset: Int,
        value: ByteArray?
    ) {
        try {
            gattServer?.sendResponse(device, requestId, status, offset, value)
        } catch (security: SecurityException) {
            // Android 12+ requires BLUETOOTH_CONNECT here; permissions can be revoked
            // while a GATT callback is already in flight.
            Log.w(TAG, "Bluetooth permission was revoked before GATT read response", security)
        }
    }

    private fun hasBluetoothPermissions(): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.S ||
            (checkSelfPermission(Manifest.permission.BLUETOOTH_ADVERTISE) == PackageManager.PERMISSION_GRANTED &&
                checkSelfPermission(Manifest.permission.BLUETOOTH_CONNECT) == PackageManager.PERMISSION_GRANTED)

    private fun createNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = NotificationChannel(
                CHANNEL_ID, "Matin Phone connection", NotificationManager.IMPORTANCE_LOW
            )
            getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
        }
    }

    private fun buildNotification(): Notification {
        val builder = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(this, CHANNEL_ID)
        } else {
            @Suppress("DEPRECATION")
            Notification.Builder(this)
        }
        return builder
            .setSmallIcon(android.R.drawable.stat_sys_data_bluetooth)
            .setContentTitle("Matin Phone")
            .setContentText("سرویس آزمایشی Bluetooth فعال است")
            .setOngoing(true)
            .build()
    }

    override fun onDestroy() {
        super.onDestroy()
        try {
            advertiseCallback?.let { advertiser?.stopAdvertising(it) }
        } catch (security: SecurityException) {
            Log.w(TAG, "Bluetooth permission was revoked before advertising shutdown", security)
        }
        try {
            gattServer?.close()
        } catch (security: SecurityException) {
            Log.w(TAG, "Bluetooth permission was revoked before GATT shutdown", security)
        }
        synchronized(connectionLock) { connectedDeviceAddress = null }
        advertiseCallback = null
        advertiseSettings = null
        advertiseData = null
        advertiser = null
        gattServer = null
    }

    override fun onBind(intent: android.content.Intent?): IBinder? = null

    companion object {
        private const val TAG = "MatinPhoneBLE"
        private const val CHANNEL_ID = "matin_phone_connection"
        private const val NOTIFICATION_ID = 4101
        private const val PROTOCOL_VERSION = 1
        val SERVICE_UUID: UUID = UUID.fromString("6d617469-6e70-686f-6e65-000000000001")
        val VERSION_UUID: UUID = UUID.fromString("6d617469-6e70-686f-6e65-000000000002")
    }
}

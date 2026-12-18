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

    override fun onCreate() {
        super.onCreate()
        createNotificationChannel()
        startForeground(NOTIFICATION_ID, buildNotification())
        startPeripheral()
    }

    override fun onStartCommand(intent: android.content.Intent?, flags: Int, startId: Int): Int {
        return START_STICKY
    }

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
            return
        }

        val settings = AdvertiseSettings.Builder()
            .setAdvertiseMode(AdvertiseSettings.ADVERTISE_MODE_LOW_LATENCY)
            .setConnectable(true)
            .setTimeout(0)
            .setTxPowerLevel(AdvertiseSettings.ADVERTISE_TX_POWER_MEDIUM)
            .build()

        val data = AdvertiseData.Builder()
            .addServiceUuid(ParcelUuid(SERVICE_UUID))
            .setIncludeDeviceName(false)
            .build()

        val callback = object : AdvertiseCallback() {
            override fun onStartSuccess(settingsInEffect: AdvertiseSettings?) {
                Log.i(TAG, "Matin Phone BLE advertising started")
            }

            override fun onStartFailure(errorCode: Int) {
                Log.e(TAG, "BLE advertising failed: $errorCode")
                stopSelf()
            }
        }
        advertiser = leAdvertiser
        advertiseCallback = callback
        leAdvertiser.startAdvertising(settings, data, callback)
    }

    private val gattCallback = object : BluetoothGattServerCallback() {
        override fun onCharacteristicReadRequest(
            device: android.bluetooth.BluetoothDevice,
            requestId: Int,
            offset: Int,
            characteristic: BluetoothGattCharacteristic
        ) {
            val value = byteArrayOf(PROTOCOL_VERSION.toByte())
            val response = if (offset <= value.size) {
                value.copyOfRange(offset, value.size)
            } else {
                byteArrayOf()
            }
            gattServer?.sendResponse(
                device,
                requestId,
                if (offset <= value.size) BluetoothGatt.GATT_SUCCESS else BluetoothGatt.GATT_INVALID_OFFSET,
                offset,
                response
            )
        }
    }

    private fun hasBluetoothPermissions(): Boolean {
        return Build.VERSION.SDK_INT < Build.VERSION_CODES.S ||
            (checkSelfPermission(Manifest.permission.BLUETOOTH_ADVERTISE) == PackageManager.PERMISSION_GRANTED &&
                checkSelfPermission(Manifest.permission.BLUETOOTH_CONNECT) == PackageManager.PERMISSION_GRANTED)
    }

    private fun createNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = NotificationChannel(
                CHANNEL_ID,
                "Matin Phone connection",
                NotificationManager.IMPORTANCE_LOW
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
        if (hasBluetoothPermissions()) {
            try {
                advertiseCallback?.let { advertiser?.stopAdvertising(it) }
                gattServer?.close()
            } catch (security: SecurityException) {
                Log.w(TAG, "Bluetooth permission was revoked during shutdown", security)
            }
        }
        advertiseCallback = null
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

package com.matinphone.sender

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

class MainActivity : Activity() {
    private lateinit var status: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setPadding(32, 32, 32, 32)
        }

        val title = TextView(this).apply {
            text = "Matin Phone Sender"
            textSize = 24f
            gravity = Gravity.CENTER
        }
        status = TextView(this).apply {
            text = "نسخه آزمایشی: فقط راه‌اندازی BLE؛ هنوز پیامک و تماس فعال نیست."
            textSize = 16f
            gravity = Gravity.CENTER
            setPadding(0, 24, 0, 24)
        }
        val start = Button(this).apply {
            text = "شروع سرویس Bluetooth"
            setOnClickListener { requestAndStart() }
        }

        layout.addView(title)
        layout.addView(status)
        layout.addView(start)
        setContentView(layout)
    }

    private fun requestAndStart() {
        val needed = buildList {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                add(Manifest.permission.BLUETOOTH_ADVERTISE)
                add(Manifest.permission.BLUETOOTH_CONNECT)
            }
            if (Build.VERSION.SDK_INT >= 33) {
                add(Manifest.permission.POST_NOTIFICATIONS)
            }
        }.filter { checkSelfPermission(it) != PackageManager.PERMISSION_GRANTED }

        if (needed.isNotEmpty()) {
            requestPermissions(needed.toTypedArray(), REQUEST_PERMISSIONS)
        } else {
            startBleService()
        }
    }

    private fun startBleService() {
        val intent = Intent(this, BlePeripheralService::class.java)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            startForegroundService(intent)
        } else {
            startService(intent)
        }
        status.text = "درخواست راه‌اندازی BLE ارسال شد. این نسخه هنوز داده شخصی منتقل نمی‌کند."
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == REQUEST_PERMISSIONS) {
            // Notification permission is optional for starting a connected-device
            // foreground service. Only denied Bluetooth permissions block startup.
            val requiredPermissionIndexes = permissions.indices.filter {
                permissions[it] != Manifest.permission.POST_NOTIFICATIONS
            }
            val bluetoothGranted = requiredPermissionIndexes.all { index ->
                grantResults.getOrNull(index) == PackageManager.PERMISSION_GRANTED
            }
            if (bluetoothGranted) {
                startBleService()
            } else {
                status.text = "برای اجرای سرویس، مجوز Bluetooth لازم است."
            }
        }
    }

    companion object {
        private const val REQUEST_PERMISSIONS = 410
    }
}

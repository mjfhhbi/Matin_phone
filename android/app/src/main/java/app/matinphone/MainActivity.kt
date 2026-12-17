package app.matinphone

import android.app.Activity
import android.os.Bundle
import android.widget.LinearLayout
import android.widget.TextView

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val title = TextView(this).apply {
            text = "Matin Phone 📱\n\nAndroid host scaffold\nBLE and telephony relay are not implemented yet."
            textSize = 20f
            setPadding(32, 48, 32, 32)
        }
        setContentView(LinearLayout(this).apply { addView(title) })
    }
}

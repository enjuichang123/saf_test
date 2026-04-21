package com.example.saf;

import android.app.NativeActivity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;

public class MainActivity extends NativeActivity {
    static {
        System.loadLibrary("saf_test");
    }

    private static final int REQ = 1001;
    private boolean safLaunched = false;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        android.util.Log.i("saf_test", "onCreate called");
    }

    @Override
    protected void onResume() {
        super.onResume();
        android.util.Log.i("saf_test", "onResume called, safLaunched=" + safLaunched);
        if (!safLaunched) {
            safLaunched = true;
            Intent intent = new Intent(Intent.ACTION_GET_CONTENT);
            intent.setType("*/*");
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            startActivityForResult(intent, REQ);
            android.util.Log.i("saf_test", "startActivityForResult called");
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        android.util.Log.i("saf_test", "onActivityResult: req=" + requestCode
            + " result=" + resultCode + " data=" + data);
        if (requestCode == REQ && resultCode == RESULT_OK && data != null) {
            Uri uri = data.getData();
            if (uri != null) {
                try {
                    nativeOnResult(uri.toString());
                    android.util.Log.i("saf_test", "nativeOnResult OK: " + uri);
                } catch (Throwable t) {
                    android.util.Log.e("saf_test", "nativeOnResult FAILED: " + t);
                }
            }
        }
        super.onActivityResult(requestCode, resultCode, data);
    }

    // Changed to static to match the JClass parameter in Rust
    private static native void nativeOnResult(String uri);
}
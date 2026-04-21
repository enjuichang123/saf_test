# saf_test
A minimal template bridging Android's Storage Access Framework (SAF) in Kotlin to a Rust egui (eframe) UI. It demonstrates how to securely pick folders without global permissions, bypass the onCreate race condition using JNI callbacks, and persist URI access. Ideal for learning cross-platform file handling in larger Rust-NDK projects.

Here is a definitive summary of the correct architectural steps we established, along with the common pitfalls we actively avoided. You can use this as a reference for your main project.
✅ The Valid Steps (The Winning Architecture)

1. Trigger Intents via User Interaction (Not Lifecycle Events)
   Instead of launching the Storage Access Framework (SAF) picker during the app's boot phase, we wait for the eframe UI to fully render and rely on a user action (a button click).

2. Route Rust Actions to the Android Main Thread
   When the Rust UI button is clicked, we use JNI to call a Kotlin method (triggerPickerFromRust). Crucially, we wrap the intent launch inside runOnUiThread { ... } in Kotlin to ensure it executes safely on Android's Main UI thread, rather than the background Rust thread.

3. Secure Persistent Permissions in Kotlin
   Inside onActivityResult, immediately after verifying RESULT_OK, we explicitly call contentResolver.takePersistableUriPermission(). This guarantees the app retains access to the folder across app restarts and device reboots.

4. Bridge the Result Back to Rust Safely
   We pass the extracted URI string back to Rust via a dedicated JNI callback (nativeOnResult). Because this callback arrives asynchronously (and potentially on a different thread), we park the string inside a thread-safe Mutex<Option<String>>.

5. Poll State in the Rust Render Loop
   During the eframe::App::ui render pass, we briefly lock the Mutex, take() the URI if it exists, and update the application state. This prevents thread blocking and keeps the UI responsive.

6. Manually Recompile the Native Library
   We recognized that Gradle does not automatically detect changes to .rs files. We must explicitly run cargo ndk -t arm64-v8a -o ./app/src/main/jniLibs build to generate a fresh libkotlin2rust.so before building the APK.
   ❌ The Misconceptions Avoided (The Traps)

1. The "Launch in onCreate" Trap

   The Misconception: Treating a NativeActivity like a standard Android Activity where you can immediately launch an Intent on boot.

   The Reality: In NativeActivity, onCreate spins up a concurrent C/Rust background thread to initialize the graphics context and event loop. Launching an Intent here throws the app into the background before Rust finishes booting, severely desynchronizing the JNI bridge and causing onActivityResult to be silently swallowed by the system.

2. The singleTask Launch Mode Trap

   The Misconception: Assuming the silent onActivityResult failure was caused by android:launchMode="singleTask" or singleInstance in the AndroidManifest.xml (which can cause results to be dropped or delivered as RESULT_CANCELED).

   The Reality: We verified the manifest was using the default standard launch mode. The issue was strictly the thread race condition mentioned above, not the activity backstack.

3. The Direct JNI Intent Trap

   The Misconception: Attempting to build and launch the Android Intent entirely in Rust using raw JNI calls on the attached JVM thread.

   The Reality: The thread attached via jvm.attach_current_thread() inside your eframe loop is not the Android Main thread. Attempting to manipulate UI components or launch activities directly from this thread often leads to hard crashes or ANRs (Application Not Responding). Bouncing the command back to Kotlin's runOnUiThread is much safer.

4. The Ephemeral URI Trap

   The Misconception: Thinking that receiving the URI in onActivityResult means you permanently "own" that folder.

   The Reality: SAF URIs are temporary by default. If we had passed the URI to Rust without calling takePersistableUriPermission, the Rust file reader would start throwing "Permission Denied" errors the next time the user opened the app.
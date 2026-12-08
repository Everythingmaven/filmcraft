# FilmCraft Android engineering audit

## Repository baseline

Source commit `3bcd485b0826d3ad878f35a62b498a95654b9feb` from `Everythingmaven/filmcraft`. Cargo workspace in Rust 2024 edition with Rust 1.95 declared. Code is MIT OR Apache-2.0. Keep the notices and attribution for bundled assets and dependencies with a distributed package. The launcher uses the app’s existing icon under `assets/app-icon`.

FilmcraftApp owns the desktop timeline, media bin, preview and editing panels and already implements eframe::App. The desktop host injects CPAL playback and scrub, clipboard and file dialogs.

Media, codec, edit, render, GPU and export crates support nonlinear video editing. The Android host hands the wgpu render state to the existing compositor setup method.

The existing desktop executable enters through `apps/filmcraft/src/main.rs`. The Android entry point is `apps/filmcraft-android/src/lib.rs`. The original desktop manifest and entry point are left intact. The pinned egui/eframe and winit forks include NativeActivity support and wgpu surface lifecycle handling. Android uses a single activity with egui viewports embedded. The initial package targets ARM64 and declares minimum API 28 and target API 36. Those SDK values are initial engineering choices pending device testing.

## Project compatibility and data safety

`.fcproj` is documented in `docs/project-files.md`, with schema migrations, autosave and recovery. Project tests must cover relinking and persistence with source media provided by Android storage. This change leaves the format schema intact. Verify provider copies and interrupted saves against temporary copies of desktop projects before handling originals.

## Build and installation

Use the shared `packaging/android/build-android.sh` in the Everythingmaven SoundCraft fork with the Rust ARM64 Android target, NDK r28c, Android platform 36 and build-tools 36. The installer is applicable when a signed APK has passed the script. Install with `adb -s SERIAL install -r filmcraft-arm64.apk` and launch FilmCraft from the launcher. This host has a separate application ID of `com.everythingmaven.filmcraft`.

The repository includes codec round-trips, export renderer reentrancy and GPU export tests. A device test must cut and scrub a clip with audio, add a transition, reopen, and render an export.

## Limitations and remaining work

Verify the existing CPAL playback and scrub adapters on Android. Integrate project storage and audio focus. Verify codec availability and whether Android MediaCodec is needed for hardware decode or encode. Measure preview frame pacing, memory, cache pressure and sustained export.

Landscape affords the most workspace room. Android follows the system orientation setting. Below the desktop minimum width, a horizontal scrollbar pans the existing workspace without taking drags from editing tools. On a device, rotate with a document open, check that menus and panels remain reachable, and verify that rotating back preserves the workspace. Touch sizing, gestures, external input and DeX still require verification or implementation. The app’s existing layout is the source of the Android workspace. Phone-sized menu and panel reachability require device tests. Startup, GPU, memory, battery and thermal measurements remain pending.

## Android project workspace

FilmCraft’s Android host supplies its existing asynchronous file-dialog hook with a private Projects browser. The File menu can request project open, Save As, media selection and relinking through that browser. The browser uses FilmCraft’s extension rules before checking for an existing destination and asks before replacement. Project serialization and writing still go through FilmCraft’s engine.

On a device, create a sequence, save it as a .fcproj, close it, and reopen it through File › Open. Check cancellation, extension handling, and replacement, and confirm media selection and relinking with a fixture already in Projects. In Quick Export, use File Name & Location to select a destination and verify that the exported file appears in Projects. The browser operates in app-private storage. System save and directory selection remain open work.

Six host filesystem tests passed. The rebuilt ARM64 APK passed signature, ABI, activity export and alignment checks. Logs are `filmcraft.project-path-test.log`, `filmcraft.project-apk-build.log` and `filmcraft.project-apk-verify.log`.

## Android Files access

Open and Import dialogs offer **Browse Android Files…**. The shared Android callback copies a selected document into the app's private workspace before the existing Rust loader reads it. The copy keeps the original name and uses a unique directory. For projects with relative media links, use **Import Android folder…**, select the folder that contains the project and its media, then open the project from the resulting list. The provider folder is copied as a tree. Links pointing outside that tree or using absolute desktop paths may need relinking. Save and export write to app-private destinations. **Copy a workspace file to Android Files** in the file dialogs publishes a completed file from the workspace root through the system picker.

Use **Save to Android Files…** in Project Save As or in the Location chooser for a single-file export. Confirm Export to run the encoder and show the Android destination picker. Image sequences and multi-file renders are published as a new subfolder in the chosen provider folder. Completed files are kept under the private workspace’s Android Exports folder and can be sent again from the copy control. Provider writes and cancellation require device verification.

For saved documents that retain a workspace path, regular Save updates the remembered provider document after writing the local recovery file. Providers that cannot grant persistent write access prompt for a destination again. Android application launch and provider behavior still require a device test.

## Verification evidence

- Baseline Cargo dependency resolution passed on the recorded commit.
- ARM64 Android compilation status is **linked**.
- APK build and signing status is **signed and verified (129.8 MiB)**.
- Manifest and launcher resource check status is **passed**.
- Existing Linux library test status is **90 passed, 0 failed**.
- Workspace formatting passed `cargo fmt --all --check`.
- Existing architecture check status is **passed**.
- Linux desktop compilation status is **pending**.
- Android device testing remains pending.
- Logs in the workspace root under `filmcraft.android-*.log`, `filmcraft.apk-build.log`, `filmcraft.format-test.log` and `packaging-test.log`. The Android dependency license inventory is in `filmcraft.android-licenses.log`.

<h1 align="center">Vidnoz AI Pro - AI Video Generation Suite for Windows 10/11</h1>

<p align="center"><i>Vidnoz AI Pro is a desktop application for generating talking avatar videos, cloning voices, and translating clips into dozens of languages. This page covers hardware requirements, configuration paths, keyboard shortcuts, CLI flags, and troubleshooting for creators producing training, promo, and social media content on Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-23a5d5?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Vidnoz AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sync-north.github.io/vidnoz-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#interface-comparison">Interface Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Vidnoz AI Pro runs avatar synthesis and voice cloning locally on Windows, pairing a GPU-accelerated rendering pipeline with cloud-assisted translation and lip-sync services. It is aimed at instructional designers, marketing teams, and social creators who need repeatable video output without a camera, studio, or voice talent.

### What It Does

Generates talking-head avatar videos from a script or audio track, clones a source voice for narration, and dubs existing footage into dozens of target languages with lip-sync adjustment. Export targets include MP4, MOV, and WebM at up to 4K.

### Who It Is For

L&D teams building onboarding modules, agencies producing multi-language promo cuts, and solo creators batch-rendering short-form social clips. Workflow is CPU/GPU-bound and works offline for avatar and voice jobs, with translation requiring a signed-in account.

### What Ships in the Build

The installer bundles the Vidnoz AI Pro desktop UI, the `vidnoz-cli` helper binary, a local voice model cache, FFmpeg for muxing, and a set of stock avatars. Model packs for additional voices, avatars, and languages download on first use and are stored in the app data directory.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 22H2 or later |
| CPU | Intel Core i5-8400 / Ryzen 5 2600 | Intel Core i7-12700 / Ryzen 7 5800X |
| RAM | 8 GB | 16 GB or more |
| GPU or display | DirectX 11 capable, 1280x720 | NVIDIA GTX 1660 / RTX 3060 or better, 1920x1080 |
| Storage | 12 GB free (SSD) | 40 GB free on NVMe |
| Microphone or voice sample | Any USB or analog mic for live voice capture | 24-bit/48 kHz interface, 30s+ clean sample for cloning |

## Key Features

* **Avatar Synthesis** , renders a talking avatar from a script or audio file using the selected stock or custom avatar model.
* **Voice Cloning** , builds a reusable voice profile from a 30-second sample and applies it to narration and dubbing jobs.
* **Multi-Language Translation** , translates and voice-dubs a clip into dozens of target languages with automatic lip-sync alignment.
* **Batch Rendering** , queues multiple projects and exports them sequentially with a shared preset.
* **Script to Speech** , generates narration from text with configurable rate, pitch, and pronunciation dictionaries.
* **Timeline Editor** , trims, splits, and layers avatar tracks against a background video or image with a timeline ruler.
* **Custom Avatar Import** , accepts a short source video to build a personalized avatar model stored locally.
* **Export Presets** , writes MP4, MOV, and WebM at configurable resolution, bitrate, and frame rate.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Vidnoz\Pro\cache` | Downloaded avatar, voice, and translation model packs. |
| `%LOCALAPPDATA%\Vidnoz\Pro\log` | Application and render logs, rotated per session. |
| `%APPDATA%\Vidnoz\Pro\settings.json` | User preferences: theme, language, keybinds, telemetry, update channel. |
| `%APPDATA%\Vidnoz\Pro\profiles` | Saved voice and avatar profiles. |
| `%PROGRAMDATA%\Vidnoz\Pro\presets` | Machine-wide export and render presets. |
| `%USERPROFILE%\Videos\Vidnoz` | Default export directory for rendered projects. |

| Setting | Default | Notes |
|---------|---------|-------|
| Render device | Auto (GPU) | Set to CPU to reduce VRAM pressure during concurrent jobs. |
| Concurrency | 1 | Number of simultaneous render jobs; raise only with 16 GB+ RAM. |
| Auto-start on login | Off | Toggle from Preferences, Startup. |
| Update channel | Stable | Options: Stable, Beta, Nightly. |
| Log level | Info | Debug adds per-frame render diagnostics. |
| Telemetry | On | Anonymous usage metrics; disable to stop outbound pings. |
| Translation provider | Cloud (default) | Falls back to on-device model when offline. |

## Interface Comparison

| Mode | Output resolution | Avg CPU % (i7-12700) | Avg GPU % (RTX 3060) | When to pick |
|------|-------------------|----------------------|----------------------|--------------|
| Quick Avatar | Up to 1080p | 20-30% | 55-70% | Single promo clip, fastest turnaround |
| Studio Timeline | Up to 4K | 40-55% | 80-95% | Layered backgrounds and precise lip-sync |
| Batch Queue | Follows source | 45-60% | 70-85% | Multiple projects, unattended weekend runs |
| Voice Only (TTS) | N/A | 15-25% | 5-10% | Narration-only deliverables, no rendering needed |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New project | `Ctrl+N` |
| Open project | `Ctrl+O` |
| Save project | `Ctrl+S` |
| Import audio or video | `Ctrl+I` |
| Start render | `F5` |
| Pause render | `F6` |
| Toggle play/pause in preview | `Space` |
| Split clip at playhead | `Ctrl+K` |
| Open Preferences | `Ctrl+,` |
| Minimize to tray | `Ctrl+Shift+M` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--project` | `<path>` | Load a saved `.vzproj` file and render without opening the UI. |
| `--mode` | `quick\|studio\|batch` | Selects the processing mode for the job. |
| `--voice` | `<profile-id>` | Applies a saved voice profile to the render. |
| `--translate` | `<lang-code>` | Target language for dubbing (for example `es-ES`, `ja-JP`). |
| `--preset` | `<name>` | Export preset from the presets directory. |
| `--output` | `<dir>` | Override the default export directory. |
| `--gpu` | `auto\|cuda\|cpu` | Force render device selection. |
| `--log-level` | `info\|debug\|warn` | Verbosity for the current invocation. |

```bash
vidnoz-cli --project "C:\Users\me\projects\onboarding.vzproj" --mode studio --voice profile-07 --output "D:\Exports" --log-level info
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Render completed successfully. |
| 2 | Project file missing or corrupt. |
| 3 | Requested model or voice profile not found. |
| 4 | GPU device unavailable; retry with `--gpu cpu`. |
| 5 | Translation service unreachable and no offline model cached. |

## Troubleshooting

### Render stalls at "Synthesizing voice"
Render progress freezes on the voice step and the status bar does not advance for several minutes.
1. Confirm the selected voice profile still exists under `%APPDATA%\Vidnoz\Pro\profiles`.
2. Check `%LOCALAPPDATA%\Vidnoz\Pro\cache` for a partially downloaded model and delete the incomplete folder.
3. Rerun the job with `--log-level debug` to see whether the voice engine loaded.
4. If using the CPU device, lower `Concurrency` to 1 in Preferences, then retry.

### "CUDA out of memory" during 4K export
Export fails with a CUDA allocation error before any frames are written.
1. Close other GPU-accelerated apps (browsers, games, OBS) that hold VRAM.
2. Set Render device to CPU in Preferences or pass `--gpu cpu` to the CLI.
3. Drop the export preset resolution from 4K to 1080p for the affected project.
4. Add `Concurrency = 1` if running batch renders.

### Translation job returns "service unreachable"
The `--translate` step fails while avatar and voice steps succeed.
1. Verify the machine can reach the translation endpoint through any corporate proxy.
2. Confirm a valid account is signed in from Preferences, Account.
3. Switch Translation provider to the on-device model for offline jobs.
4. As a fallback, render in English and run translation after network recovery.

### Lip-sync drifts after translation
Dubbed audio is offset from avatar mouth movement late in the clip.
1. Trim source audio to remove leading silence before translation.
2. Re-run the job with Studio Timeline mode instead of Quick Avatar.
3. Regenerate the voice profile from a cleaner sample if the source audio has noise.
4. Export at 30 fps rather than 24 fps to reduce alignment rounding.

## FAQ

### Does voice cloning require a cloud upload?
No. Voice profiles are trained and stored locally under `%APPDATA%\Vidnoz\Pro\profiles`, so narration and avatar jobs can run fully offline once models are cached. Only translation and dub sync use the cloud endpoint by default.

### Can I run multiple renders at the same time?
Yes, with limits. The `Concurrency` setting controls how many jobs process in parallel; on a single GPU, values above 1 typically cause VRAM pressure and trigger CUDA errors. Batch Queue mode processes jobs sequentially by design.

### How do I move my projects to another Windows machine?
Copy the `.vzproj` files, the `profiles` directory, and the `cache` directory to the same relative paths on the target machine. Presets used by the project must also be present in `%PROGRAMDATA%\Vidnoz\Pro\presets` before rendering resumes.

## Notes

Vidnoz AI Pro and its avatar, voice, and translation engines are products of Vidnoz. Windows is a trademark of Microsoft Corporation. Hardware measurements are illustrative and depend on driver version, project complexity, and concurrent workloads.
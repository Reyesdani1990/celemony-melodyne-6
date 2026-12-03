<h1 align="center">Celemony Melodyne 6 - Pitch and Time Editing Audio Workstation for Windows 10/11</h1>

<p align="center"><i>Melodyne 6 is a pitch and timing editor from Celemony that lets you reshape recorded audio note by note, including chords and polyphonic material. It is used by vocal producers, mix engineers, and composers who need surgical control over performance without re-recording.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0a65c2?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Celemony Melodyne 6 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://reyesdani1990.github.io/celemony-melodyne-6/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Celemony Melodyne 6

Celemony Melodyne 6 is a pitch and time editing audio workstation from Celemony Software GmbH, and the thing that sets it apart from conventional audio editors is direct note access, which lets you reach inside a recorded chord and move individual notes rather than treating the whole clip as one blob of sound. Where most DAWs give you a waveform and a pair of scissors, Melodyne gives you a note map you can drag, stretch, and retune.

It was built for the studio, so it handles the material people actually record: solo vocals, stacked harmonies, doubled guitars, piano, and full mixes that need a stray note corrected. On Windows it runs both as a standalone application and as a plug-in inside a host DAW through ARA or VST, which means it can sit alongside your existing recording and mixing tools rather than replacing them.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit), version 1809 or later | Windows 11 (64-bit), current release |
| CPU | Intel Core i3 or AMD equivalent, 2 GHz | Intel Core i5/i7 or AMD Ryzen 5/7, 3 GHz or faster |
| RAM | 4 GB | 16 GB or more for large multitrack sessions |
| GPU or network | Display at 1280x800; internet for activation | Discrete GPU, 1920x1080 or higher, always-on connection for license checks |
| Storage | 500 MB for program files | SSD with several GB free for audio caches and project data |
| Product-specific | ARA or VST3 compatible host DAW for plug-in use | Celemony-supported ARA host such as a current DAW release for full integration |

## What It Does

* Detects individual notes inside monophonic and polyphonic audio and displays them as editable blobs on a pitch grid.
* Retunes any note to a target pitch, either by dragging it or by snapping a selection to a scale or chord.
* Stretches and compresses note timing and duration without changing pitch, so a rushed phrase can be relaxed or tightened.
* Adjusts formants independently of pitch, letting a vocal keep its natural character when it is shifted up or down.
* Extracts tempo and timing information from recorded audio so it can follow a project grid or drive other material.
* Quantizes audio notes to a rhythmic grid, correcting performance timing while preserving the feel you choose.
* Runs inside a DAW as an ARA or VST3 plug-in, or standalone, and saves edits non-destructively alongside the source audio.

## Why It's Useful

A vocal take that is almost right is the most common problem in a session. One sharp note in the chorus, one phrase that drags behind the click, one harmony that sits a little flat. Re-recording costs time and the performer may never match the energy of the original. Melodyne lets you fix those spots directly on the note map and keep the performance you already have.

Polyphonic material is where it earns its keep. A piano chord with one sour note would normally mean re-cutting the whole part, because the notes are fused into a single waveform. Direct note access separates them, so you can nudge that one note and leave the rest untouched. Guitar doubles, string sections, and layered synth parts get the same treatment.

It also removes the guesswork from timing. Instead of slicing audio by hand and nudging clips, you see the detected note starts against the grid and move them where they belong. Because the edits are non-destructive, you can always go back to the raw recording, which makes it safe to experiment during a mix.

## Getting Started

1. Run the Melodyne 6 installer and complete activation with your Celemony account when prompted.
2. Open Melodyne standalone, or launch your DAW and insert Melodyne as an ARA or VST3 plug-in on the track you want to edit.
3. Go to File > Preferences (or the plug-in's settings) and set the audio device and buffer size so playback is stable before you begin.
4. Drag an audio file onto the Melodyne window, or let ARA transfer the track automatically, and wait for the note detection to finish.
5. Select the algorithm that matches your material (Melodic for a single voice, Polyphonic for chords, Percussive for drums) from the algorithm menu above the editor.
6. Click a note blob and drag it upward or downward to retune it, then press play to confirm the pitch and timing sound right.

## Common Tasks

**Fix a sharp note in a vocal take.** Load the vocal with the Melodic algorithm, find the note sitting above the pitch line, and drag it down until it centers. Double-click the blob to snap it to the nearest semitone.

**Correct the timing of a rushed phrase.** Switch to the timing view, look at where the note starts fall against the grid, and drag the early notes to the right. Use the quantize control to pull a whole selection toward the grid at once.

**Retune one note inside a piano chord.** Choose the Polyphonic algorithm so the chord separates into individual notes, then select only the offending note and move it. The other notes in the chord stay where they are.

**Match a vocal to a backing track's tempo.** Use the tempo detection to read the timing from the audio, then set the project grid to that value so subsequent edits align with the song rather than an arbitrary click.

## FAQ

### Does Melodyne 6 need a DAW to work?

No. It runs as a standalone application on Windows, so you can open files and edit them without a host. The plug-in mode is optional and adds ARA or VST3 integration when you want to work inside a session.

### What is DNA in Melodyne?

DNA stands for Direct Note Access, the technology that separates the individual notes inside a polyphonic recording. It is what allows you to edit one note of a chord without affecting the others.

### Can I undo edits after saving?

Yes. Melodyne stores its edits non-destructively, so the original audio file is never overwritten. You can reopen the project and revert or revise changes at any point.

### Which audio formats can I import?

Melodyne imports common PCM audio formats including WAV and AIFF, at the sample rates your audio device supports. The plug-in mode receives audio directly from the host DAW rather than from a file.

## Notes

Melodyne, DNA, and Celemony are trademarks of Celemony Software GmbH. Windows is a trademark of Microsoft Corporation. This page is an informational overview and is not affiliated with or endorsed by Celemony.
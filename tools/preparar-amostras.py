#!/usr/bin/env python3
"""Prepare Notker's isolated vowel samples from VocalSet (ui/audio/NOTICE.txt).

Input: m4_long_straight_o.wav from the cited source, no downloads.
Each crop is strictly inside one held tone, never a transition.
Requires ffmpeg. Prints the measured pitch relative to C4 for playbackSamples.ts.
"""
import argparse
import array
import math
from pathlib import Path
import statistics
import subprocess
import wave

RATE = 24000
LOOP_START = int(0.4 * RATE)
CROSSFADE = int(0.045 * RATE)
# One real singer, two isolated sustained vowels. Skip silence and the
# unstable initial onset; the player shapes attacks.
CROPS = [
    ("voice-c3.wav", 0.46, 1.78, 130.815),
    ("voice-c4.wav", 3.04, 4.49, 261.63),
]


def fundamental(samples, expected):
    """Autocorrelation near the known note; median across the sustained tone."""
    pitches = []
    for at in range(LOOP_START, len(samples) - RATE // 10, RATE // 10):
        x = samples[at:at + RATE // 10]
        period = RATE / expected
        lo, hi = int(period * 0.87), math.ceil(period * 1.13)
        def corr(lag):
            a, b = x[:-lag], x[lag:]
            norm = math.sqrt(sum(v*v for v in a) * sum(v*v for v in b))
            return sum(v*w for v, w in zip(a, b)) / max(norm, 1e-12)
        peak = max(range(lo, hi + 1), key=corr)
        a, b, c = corr(peak - 1), corr(peak), corr(peak + 1)
        correction = 0.5 * (a - c) / (a - 2*b + c) if a - 2*b + c != 0 else 0
        pitches.append(RATE / (peak + correction))
    return statistics.median(pitches)


def prepare(samples, destination, expected):
    lead = samples[LOOP_START - CROSSFADE:LOOP_START]

    # Choose a similar loop boundary near the end of the sustained crop.
    def mismatch(end):
        tail = samples[end - CROSSFADE:end]
        return sum((a - b) ** 2 for a, b in zip(lead, tail))

    end = min(range(len(samples) - int(0.12 * RATE), len(samples)), key=mismatch)
    clip = samples[:end]
    for i, prev in enumerate(lead):
        mix = 0.5 - 0.5 * math.cos(math.pi * (i + 1) / CROSSFADE)
        at = end - CROSSFADE + i
        clip[at] = clip[at] * (1 - mix) + prev * mix

    sustain = clip[LOOP_START:]
    rms = math.sqrt(sum(v * v for v in sustain) / len(sustain))
    peak = max(map(abs, clip))
    if rms < 0.001:
        raise ValueError(f"Silent sample: {destination}")
    gain = min(0.23 / rms, 0.92 / peak)
    pcm = array.array("h", (round(v * gain * 32767) for v in clip))
    with wave.open(str(destination), "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(RATE)
        wav.writeframes(pcm.tobytes())
    pitch = fundamental(clip, expected)
    root = 12 * math.log2(pitch / 261.63)
    print(f"{destination.name}: {end / RATE:.3f}s, RMS {rms * gain:.3f}, "
          f"peak {peak * gain:.3f}, fundamental {pitch:.3f} Hz, root {root:.3f}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="Directory with m4_long_straight_o.wav")
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    args.destination.mkdir(parents=True, exist_ok=True)
    samples = array.array("f", subprocess.check_output([
        "ffmpeg", "-v", "error", "-i", str(args.source / "m4_long_straight_o.wav"),
        "-f", "f32le", "-ac", "1", "-ar", str(RATE), "-"
    ]))
    for name, start, end, expected in CROPS:
        clip = samples[round(start * RATE):round(end * RATE)]
        if len(clip) < RATE:
            raise ValueError(f"Sample too short: {name}")
        prepare(clip, args.destination / name, expected)

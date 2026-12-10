"""Writes the game's sounds, so the repository holds only original audio.

Every sound is synthesized here from a few oscillators and a noise source, then
written as a mono 16-bit WAV at 22.05 kHz. Run `python scripts/gen-audio.py`
after changing a recipe; the results are committed under `assets/audio/`.
"""

import math
import random
import struct
import wave
from pathlib import Path

RATE = 22050
OUT = Path(__file__).resolve().parent.parent / "assets" / "audio"


def envelope(t, length, attack=0.008, release=0.09):
    """A quick attack and a soft tail, so no sound clicks at its edges."""
    if t < attack:
        return t / attack
    left = length - t
    if left < release:
        return max(0.0, left / release)
    return 1.0


def tone(freq_from, freq_to, length, kind="square", volume=0.5, bend=2.0):
    out = []
    phase = 0.0
    count = int(RATE * length)
    for i in range(count):
        t = i / RATE
        share = (t / length) ** bend
        freq = freq_from + (freq_to - freq_from) * share
        phase += freq / RATE
        cycle = phase % 1.0
        if kind == "square":
            value = 1.0 if cycle < 0.5 else -1.0
        elif kind == "saw":
            value = 2.0 * cycle - 1.0
        else:
            value = math.sin(cycle * math.tau)
        out.append(value * volume * envelope(t, length))
    return out


def noise(length, volume=0.35, decay=6.0):
    rng = random.Random(7)
    out = []
    count = int(RATE * length)
    for i in range(count):
        t = i / RATE
        out.append(rng.uniform(-1.0, 1.0) * volume * math.exp(-decay * t))
    return out


def mix(*layers):
    length = max(len(layer) for layer in layers)
    out = [0.0] * length
    for layer in layers:
        for i, value in enumerate(layer):
            out[i] += value
    peak = max(1e-6, max(abs(value) for value in out))
    if peak > 0.85:
        out = [value * 0.85 / peak for value in out]
    return out


def write(name, samples):
    OUT.mkdir(parents=True, exist_ok=True)
    path = OUT / name
    with wave.open(str(path), "wb") as handle:
        handle.setnchannels(1)
        handle.setsampwidth(2)
        handle.setframerate(RATE)
        handle.writeframes(b"".join(struct.pack("<h", int(max(-1.0, min(1.0, s)) * 32767)) for s in samples))
    print(f"{path.name}: {len(samples) / RATE:.2f}s")


def main():
    # A charge connecting: a bright blip and a thump.
    write("charge.wav", mix(tone(880, 420, 0.13, "square", 0.42), noise(0.1, 0.25, 22)))
    # An egg lost: a long fall.
    write("hurt.wav", mix(tone(420, 120, 0.34, "saw", 0.4, 1.4), noise(0.16, 0.2, 12)))
    # The roar: low, wide, and a little rude.
    write("roar.wav", mix(tone(210, 70, 0.52, "saw", 0.5, 0.7), noise(0.4, 0.28, 5)))
    # Starting a run: two notes up.
    write("start.wav", mix(tone(520, 520, 0.1, "square", 0.32), tone(780, 780, 0.16, "square", 0.32)))
    # A new wave: three quick notes.
    write("wave.wav", mix(
        tone(600, 660, 0.09, "square", 0.28),
        tone(760, 820, 0.09, "square", 0.26),
        tone(920, 980, 0.14, "square", 0.24),
    ))


if __name__ == "__main__":
    main()

"""Makes Cadence's sound effects from nothing but sums. Needs numpy and soundfile.

    python tools/sounds.py assets/sfx
"""

import sys

import numpy as np
import soundfile as sf

RATE = 32000
rng = np.random.default_rng(7)


def time(seconds):
    return np.arange(int(RATE * seconds)) / RATE


def noise(t, low, high):
    """Noise of the frequencies between low and high."""
    spectrum = np.fft.rfft(rng.standard_normal(len(t)))
    hz = np.fft.rfftfreq(len(t), 1 / RATE)
    spectrum *= 1 / (1 + (low / np.maximum(hz, 1)) ** 4) / (1 + (hz / high) ** 4)
    sound = np.fft.irfft(spectrum, len(t))
    return sound / np.abs(sound).max()


def glide(t, start, end, speed):
    """A sine that falls or rises from one pitch to another."""
    return np.sin(2 * np.pi * np.cumsum(end + (start - end) * np.exp(-t * speed)) / RATE)


def fade(t, speed):
    return np.exp(-t * speed)


def write(name, sound, peak=0.6, loop=False):
    if not loop:
        edge = RATE // 100
        sound[-edge:] *= np.linspace(1, 0, edge)
    sound = (sound / np.abs(sound).max() * peak).astype(np.float32)
    path = f"{sys.argv[1]}/{name}.ogg"
    with sf.SoundFile(path, "w", RATE, 1, format="OGG", subtype="VORBIS", compression_level=0.8) as f:
        for i in range(0, len(sound), 4096):
            f.write(sound[i : i + 4096])


for i, pitch in enumerate([150, 170, 135], 1):
    t = time(0.35)
    write(f"sfx_axe_{i}", noise(t, 900, 5000) * fade(t, 28) + glide(t, pitch * 2, pitch / 2, 25) * fade(t, 14))

for i, base in enumerate([1900, 2300], 1):
    t = time(0.6)
    rings = sum(np.sin(2 * np.pi * base * k * t) * fade(t, 7 * k) / k for k in (1, 1.48, 2.21, 3.1))
    write(f"sfx_ice_{i}", rings + noise(t, 4000, 12000) * fade(t, 30))

for i, rise in enumerate([14, 9], 1):
    t = time(0.8)
    write(f"sfx_fire_{i}", noise(t, 120, 1400) * (1 - fade(t, rise * 3)) * fade(t, 5) + glide(t, 180, 50, 8) * fade(t, 9) * 0.5)

for i, wobble in enumerate([61, 83], 1):
    t = time(0.4)
    buzz = np.sign(np.sin(2 * np.pi * wobble * t) + 0.6 * noise(t, 30, 300))
    write(f"sfx_zap_{i}", (glide(t, 3200, 300, 18) * 0.6 + noise(t, 1500, 9000)) * (0.6 + 0.4 * buzz) * fade(t, 11), 0.5)

t = time(1.2)
chime = np.zeros(len(t))
for k, hz in enumerate([659.3, 830.6, 987.8, 1318.5]):
    late = np.maximum(t - k * 0.09, 0)
    chime += np.sin(2 * np.pi * hz * late) * fade(late, 5) * (late > 0)
write("sfx_chest", chime, 0.5)

# A bed of low rumble with crackles. The rumble is made from whole waves, so its loop has no seam.
t = time(4.0)
fire = noise(t, 60, 500) * 0.25
for at in rng.integers(0, len(t) - 800, 60):
    c = np.arange(800) / RATE
    fire[at : at + 800] += rng.standard_normal(800) * fade(c, 500) * rng.uniform(0.1, 0.7)
write("amb_fire", fire, 0.5, loop=True)

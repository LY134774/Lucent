"""Restore the original SND samples from the three official archives, without changing other files."""
import hashlib
import io
import struct
import sys
import zipfile
from pathlib import Path

ARCHIVES = {
    "SND01_sine": "f662d9df0cf670b0d1a6f2d59d71494b7cc2f9631d100d60de1602ff72d937f2",
    "SND02_piano": "8a265b23a61e5c46e6cfde8e905f3ce6adf0aabc8cec79fcd7237d900331a71e",
    "SND03_industrial": "3b4a342ac16d1dbdf1f73e4f9e5a119033cae98d31f2f55a8a8de8942461e7d3"
}
NAMES = {"press": "button", "open": "transition_up", "close": "transition_down", "toggle-on": "toggle_on"}
for i in range(1, 6):
    suffix = "" if i == 1 else f"-{i:02d}"
    NAMES["hover" + suffix] = f"tap_{i:02d}"
    NAMES["snap" + suffix] = f"swipe_{i:02d}"


def restore(folder, dest):
    for key, expected in ARCHIVES.items():
        archive = (folder / (key + ".zip")).read_bytes()
        if hashlib.sha256(archive).hexdigest() != expected:
            raise ValueError(f"Unexpected SHA-256 for {key}.zip")
        out = dest / ("snd-" + key.split("_")[1])
        out.mkdir(parents=True, exist_ok=True)
        with zipfile.ZipFile(io.BytesIO(archive)) as z:
            entries = {Path(n).name: n for n in z.namelist() if not n.startswith("__MACOSX/")}
            for target, source in NAMES.items():
                wave = z.read(entries[source + ".wav"])
                # The playback engine expects a PCM header and audio only, without LIST metadata.
                end = 44 + struct.unpack_from("<I", wave, 40)[0]
                wave = wave[:4] + struct.pack("<I", end - 8) + wave[8:end]
                path = out / (target + ".wav")
                if path.exists() and path.read_bytes() == wave:
                    continue
                with path.open("xb") as f:
                    f.write(wave)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Usage: python prepare-snd.py DIRECTORY_WITH_THREE_ZIPS")
    restore(Path(sys.argv[1]), Path(__file__).resolve().parent / "crates/lucent-core/assets/interaction-sounds")
    print("Verified 42 SND sounds.")

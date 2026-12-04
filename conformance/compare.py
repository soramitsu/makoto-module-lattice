"""Compare polynomial packing and decoding across every supported width."""
import argparse
import hashlib
from pathlib import Path
import struct
import subprocess

HERE = Path(__file__).resolve().parent


def cases():
    for width in range(1, 17):
        mask = (1 << width) - 1
        for sample in range(8):
            raw = hashlib.shake_256(bytes([width, sample])).digest(512)
            values = [v & mask for v in struct.unpack("<256H", raw)]
            values[:5] = [0, mask, 3328 & mask, 3329 & mask, 4095 & mask]
            yield bytes([width]) + struct.pack("<256H", *values)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kamotsu", type=Path, required=True)
    args = parser.parse_args()
    subprocess.run([args.kamotsu.resolve(), "--package", HERE, "build"], check=True)
    data = list(cases())
    payload = b"".join(data)
    native = subprocess.check_output([HERE / "target/debug/packed_coefficients"], input=payload)
    rust = subprocess.check_output(["cargo", "run", "--locked", "--quiet"], cwd=HERE, input=payload)
    lines = native.splitlines()
    assert len(lines) == len(data)
    start = 0
    for case, line in zip(data, lines):
        end = start + 32 * case[0] + 512
        assert bytes(map(int, line.split())) == rust[start:end], f"mismatch at width {case[0]}"
        start = end
    assert start == len(rust)
    print(f"{len(data)} polynomial comparisons matched Rust, covering {len(data) * 256} coefficients.")


if __name__ == "__main__":
    main()

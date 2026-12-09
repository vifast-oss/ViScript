# SPDX-License-Identifier: MIT OR Apache-2.0
import hashlib
import sys
import time


def main():
    rounds = 2000
    t0 = time.perf_counter_ns()
    s = "viscript-bench-v0.1.0"
    i = 0
    while i < rounds:
        s = hashlib.sha256(f"{s}|{i}".encode()).hexdigest()
        i = i + 1
    us = (time.perf_counter_ns() - t0) // 1000
    print("sha256_hash")
    print(rounds)
    print(s)
    print(f"# time: {us} us", file=sys.stderr)


if __name__ == "__main__":
    main()

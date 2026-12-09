# SPDX-License-Identifier: MIT OR Apache-2.0
import sys
import time


def main():
    n = 1000
    lookups = 100000
    t0 = time.perf_counter_ns()
    m = {}
    j = 0
    while j < n:
        m[f"k{j}"] = j * 3
        j = j + 1
    x = 1
    total = 0
    i = 0
    while i < lookups:
        x = (x * 48271) % 2147483647
        key = f"k{x % n}"
        total = total + m.get(key, 0)
        i = i + 1
    us = (time.perf_counter_ns() - t0) // 1000
    print("map_lookup")
    print(n)
    print(lookups)
    print(total)
    print(f"# time: {us} us", file=sys.stderr)


if __name__ == "__main__":
    main()

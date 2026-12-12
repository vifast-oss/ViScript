# SPDX-License-Identifier: MIT OR Apache-2.0
import sys
import time

def main():
    n = 20000
    pairs = []
    i = 0
    while i < n:
        pairs.append((f"k{i}", i * 3))
        i += 1
    t0 = time.perf_counter_ns()
    m = dict(pairs)
    us = (time.perf_counter_ns() - t0) // 1000
    v = m.get("k19999", -1)
    print("map_build")
    print(n)
    print(len(m))
    print(v)
    print(f"# time: {us} us", file=sys.stderr)

if __name__ == "__main__":
    main()

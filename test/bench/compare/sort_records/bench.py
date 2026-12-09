# SPDX-License-Identifier: MIT OR Apache-2.0
import sys
import time
from dataclasses import dataclass


@dataclass
class Rec:
    key: int
    val: int


def main():
    n = 2000
    t0 = time.perf_counter_ns()
    xs = []
    x = 1
    i = 0
    while i < n:
        x = (x * 48271) % 2147483647
        key = x % 100000
        val = (x // 100000) % 1000
        xs.append(Rec(key=key, val=val))
        i = i + 1
    s = sorted(xs, key=lambda r: r.key)
    us = (time.perf_counter_ns() - t0) // 1000
    print("sort_records")
    print(n)
    j = 0
    while j < 5:
        r = s[j]
        print(f"{r.key}:{r.val}")
        j = j + 1
    j = n - 5
    while j < n:
        r = s[j]
        print(f"{r.key}:{r.val}")
        j = j + 1
    print(f"# time: {us} us", file=sys.stderr)


if __name__ == "__main__":
    main()

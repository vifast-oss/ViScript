# SPDX-License-Identifier: MIT OR Apache-2.0
import sys
import time


def main():
    n = 1000
    t0 = time.perf_counter_ns()
    a = set()
    i = 0
    while i < n:
        a.add(i)
        i = i + 1
    b = set()
    i = 500
    while i < 1500:
        b.add(i)
        i = i + 1
    has_count = 0
    i = 0
    while i < 2000:
        if i in a:
            has_count = has_count + 1
        i = i + 1
    u = a.union(b)
    inter = a.intersection(b)
    d = a.difference(b)
    checksum = has_count + len(u) * 1000000 + len(inter) * 1000 + len(d)
    us = (time.perf_counter_ns() - t0) // 1000
    print("set_ops")
    print(n)
    print(has_count)
    print(len(u))
    print(len(inter))
    print(len(d))
    print(checksum)
    print(f"# time: {us} us", file=sys.stderr)


if __name__ == "__main__":
    main()
